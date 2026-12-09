import { Head, Link, router } from '@inertiajs/react';
import { ArrowRight, Clock, ListChecks, Lock, MessageSquare } from 'lucide-react';
import { useRef, useState } from 'react';
import { Button, buttonVariants } from '../../components/ui/button';
import { type AttemptStatus, type PublicExam } from '../../features/exams/public-types';
import AtlasLayout from '../../layouts/atlas-layout';
import { atlasApi } from '../../lib/teacher-api';

interface Props {
    exam: PublicExam;
    resume: { id: number; in_progress: boolean } | null;
}

export default function Details({ exam, resume }: Props) {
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
            <section
                aria-labelledby="exam-title"
                className="mx-auto w-full max-w-3xl overflow-hidden rounded-2xl border-2 bg-white shadow-atlas"
            >
                <div className="grid gap-4 p-4 sm:gap-5 sm:p-8">
                    <h1 id="exam-title" className="wrap-anywhere text-2xl leading-tight font-bold sm:text-4xl">
                        {exam.title}
                    </h1>
                    {exam.description && <p className="wrap-anywhere whitespace-pre-wrap">{exam.description}</p>}
                    <dl className="grid grid-cols-2 gap-2 sm:grid-cols-3 sm:gap-3">
                        <div className="min-w-0 rounded-lg border bg-atlas-bg p-3">
                            <dt className="flex items-center gap-2 text-sm">
                                <ListChecks size={16} className="shrink-0" aria-hidden="true" /> Số câu
                            </dt>
                            <dd className="mt-1 font-semibold">{exam.question_count} câu</dd>
                        </div>
                        <div className="min-w-0 rounded-lg border bg-atlas-bg p-3">
                            <dt className="flex items-center gap-2 text-sm">
                                <Clock size={16} className="shrink-0" aria-hidden="true" /> Thời gian
                            </dt>
                            <dd className="mt-1 font-semibold">
                                {exam.duration_minutes ? `${exam.duration_minutes} phút` : 'Không giới hạn'}
                            </dd>
                        </div>
                        <div className="col-span-2 flex min-w-0 flex-wrap items-center justify-between gap-1 rounded-lg border bg-atlas-bg p-3 sm:col-span-1 sm:block">
                            <dt className="flex items-center gap-2 text-sm">
                                <MessageSquare size={16} className="shrink-0" aria-hidden="true" /> Phản hồi
                            </dt>
                            <dd className="font-semibold sm:mt-1">
                                {exam.feedback_mode === 'instant' ? 'Tức thì' : 'Sau khi nộp'}
                            </dd>
                        </div>
                    </dl>
                    {exam.requires_password && !open && (
                        <p className="flex items-center gap-2 text-sm">
                            <Lock size={16} className="shrink-0" aria-hidden="true" /> Đề thi có mật khẩu.
                        </p>
                    )}
                </div>
                <div className="space-y-4 border-t-2 bg-atlas-bg/55 p-4 sm:px-8 sm:py-5">
                    {resume && (
                        <div className="flex flex-wrap gap-3">
                            <Link
                                href={`/${resume.in_progress ? 'exam' : 'result'}/${resume.id}`}
                                className={`${buttonVariants()} min-h-12 w-full sm:w-auto`}
                            >
                                {resume.in_progress ? 'Tiếp tục làm bài' : 'Xem kết quả gần nhất'}{' '}
                                <ArrowRight size={18} aria-hidden="true" />
                            </Link>
                            {exam.is_open && !open && (
                                <Button
                                    variant="outline"
                                    className="min-h-12 w-full sm:w-auto"
                                    onClick={() => setOpen(true)}
                                >
                                    Bắt đầu lượt mới
                                </Button>
                            )}
                        </div>
                    )}
                    {!exam.is_open ? (
                        <p role="status" className="rounded-lg bg-atlas-accent p-3">
                            Đề thi đã đóng.
                        </p>
                    ) : !open ? (
                        !resume && (
                            <Button className="min-h-12 w-full sm:w-auto" onClick={() => setOpen(true)}>
                                Bắt đầu làm bài <ArrowRight size={18} aria-hidden="true" />
                            </Button>
                        )
                    ) : (
                        <form
                            className="grid gap-4"
                            onSubmit={(event) => {
                                event.preventDefault();
                                void join();
                            }}
                        >
                            <div className={`grid gap-3 ${exam.requires_password ? 'sm:grid-cols-2' : 'sm:max-w-md'}`}>
                                <div className="grid min-w-0 gap-1.5">
                                    <label htmlFor="participant-name" className="text-sm font-semibold">
                                        Tên hiển thị
                                    </label>
                                    <input
                                        id="participant-name"
                                        required
                                        maxLength={120}
                                        autoComplete="name"
                                        className="min-h-12 w-full min-w-0 rounded-lg border-2 bg-white px-3 text-base"
                                        value={name}
                                        onChange={(event) => setName(event.target.value)}
                                        disabled={busy}
                                    />
                                </div>
                                {exam.requires_password && (
                                    <div className="grid min-w-0 gap-1.5">
                                        <label htmlFor="exam-password" className="text-sm font-semibold">
                                            Mật khẩu đề thi
                                        </label>
                                        <input
                                            id="exam-password"
                                            type="password"
                                            required
                                            autoComplete="off"
                                            className="min-h-12 w-full min-w-0 rounded-lg border-2 bg-white px-3 text-base"
                                            value={password}
                                            onChange={(event) => setPassword(event.target.value)}
                                            disabled={busy}
                                        />
                                    </div>
                                )}
                            </div>
                            {error && (
                                <p role="alert" className="text-atlas-error">
                                    {error}
                                </p>
                            )}
                            <Button
                                className="min-h-12 w-full sm:w-auto sm:justify-self-start"
                                type="submit"
                                disabled={busy || !name.trim()}
                            >
                                {busy ? 'Đang bắt đầu…' : 'Vào làm bài'}
                            </Button>
                        </form>
                    )}
                </div>
            </section>
        </AtlasLayout>
    );
}
