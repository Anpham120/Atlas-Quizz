import { Head, router } from '@inertiajs/react';
import { useRef, useState } from 'react';
import { Button } from '../../components/ui/button';
import { type AttemptStatus, type PublicExam } from '../../features/exams/public-types';
import AtlasLayout from '../../layouts/atlas-layout';
import { atlasApi } from '../../lib/teacher-api';

export default function Details({ exam }: { exam: PublicExam }) {
    const [open, setOpen] = useState(false);
    const [name, setName] = useState('');
    const [password, setPassword] = useState('');
    const [error, setError] = useState('');
    const [busy, setBusy] = useState(false);
    const retry = useRef<{ key: string; payload: string } | null>(null);
    const startLock = useRef(false);

    async function join() {
        if (startLock.current) return;
        startLock.current = true;
        const request = { participant_name: name.trim(), ...(exam.requires_password ? { password } : {}) };
        const payload = JSON.stringify(request);
        if (retry.current?.payload !== payload) {
            const random = crypto.getRandomValues(new Uint8Array(32));
            retry.current = { key: Array.from(random, (byte) => byte.toString(16).padStart(2, '0')).join(''), payload };
        }
        setBusy(true);
        setError('');
        try {
            const attempt = await atlasApi<AttemptStatus>(`/api/v1/public/exams/${exam.code}/join`, 'POST', request, {
                'Idempotency-Key': retry.current.key,
            });
            router.visit(`/exam/${attempt.id}`);
        } catch (cause) {
            setError(cause instanceof Error ? cause.message : 'Không thể bắt đầu. Hãy thử lại.');
            startLock.current = false;
            setBusy(false);
        }
    }

    return (
        <AtlasLayout>
            <Head title={`${exam.title} · Atlas Quizz`} />
            <section className="max-w-2xl space-y-5 rounded-xl border-2 bg-white p-6">
                <h1 className="wrap-anywhere text-3xl font-bold">{exam.title}</h1>
                {exam.description && <p className="wrap-anywhere whitespace-pre-wrap">{exam.description}</p>}
                <p>
                    {exam.question_count} câu ·{' '}
                    {exam.duration_minutes ? `${exam.duration_minutes} phút` : 'Không giới hạn'} ·
                    {exam.feedback_mode === 'instant' ? ' Phản hồi tức thì' : ' Phản hồi sau khi nộp'}
                </p>
                {exam.requires_password && <p>Đề thi có mật khẩu.</p>}
                {!exam.is_open ? (
                    <p role="status" className="rounded-lg bg-atlas-accent p-3">
                        Đề thi đã đóng.
                    </p>
                ) : !open ? (
                    <Button onClick={() => setOpen(true)}>Bắt đầu làm bài</Button>
                ) : (
                    <form
                        className="grid gap-4"
                        onSubmit={(event) => {
                            event.preventDefault();
                            void join();
                        }}
                    >
                        <label htmlFor="participant-name">Tên hiển thị</label>
                        <input
                            id="participant-name"
                            required
                            maxLength={120}
                            autoComplete="name"
                            className="min-h-11 rounded-lg border-2 px-3"
                            value={name}
                            onChange={(event) => setName(event.target.value)}
                            disabled={busy}
                        />
                        {exam.requires_password && (
                            <>
                                <label htmlFor="exam-password">Mật khẩu đề thi</label>
                                <input
                                    id="exam-password"
                                    type="password"
                                    required
                                    autoComplete="off"
                                    className="min-h-11 rounded-lg border-2 px-3"
                                    value={password}
                                    onChange={(event) => setPassword(event.target.value)}
                                    disabled={busy}
                                />
                            </>
                        )}
                        {error && (
                            <p role="alert" className="text-atlas-error">
                                {error}
                            </p>
                        )}
                        <Button type="submit" disabled={busy || !name.trim()}>
                            {busy ? 'Đang bắt đầu…' : 'Vào làm bài'}
                        </Button>
                    </form>
                )}
            </section>
        </AtlasLayout>
    );
}
