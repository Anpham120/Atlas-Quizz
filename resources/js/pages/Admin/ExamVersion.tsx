import { Head, Link, router } from '@inertiajs/react';
import { QRCodeSVG } from 'qrcode.react';
import { lazy, Suspense, useEffect, useRef, useState } from 'react';
import { Button, buttonVariants } from '../../components/ui/button';
import { statusLabels, type ExamVersion } from '../../features/exams/admin-types';
import { keys, type QuestionInput } from '../../features/questions/types';
import TeacherLayout from '../../layouts/teacher-layout';
import { teacherApi } from '../../lib/teacher-api';

const QuestionPreview = lazy(() => import('../../features/questions/question-preview'));
const field = 'mt-1 block min-h-11 w-full rounded-lg border-2 bg-white p-2';

interface Item {
    id: number;
    version_id: number;
    position: number;
    content: string;
    explanation: string | null;
    bank_version_id: number | null;
}

interface Props {
    version: ExamVersion;
    questions: Item[];
    next: number | null;
    base_url: string;
}

export default function ExamVersionPage({ version, questions, next, base_url }: Props) {
    const [title, setTitle] = useState(version.title);
    const [description, setDescription] = useState(version.description ?? '');
    const [duration, setDuration] = useState(version.duration_minutes);
    const [mode, setMode] = useState(version.feedback_mode);
    const [advance, setAdvance] = useState(version.advance_seconds);
    const [password, setPassword] = useState('');
    const [passwordAction, setPasswordAction] = useState('keep');
    const [reason, setReason] = useState('');
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');
    const [notice, setNotice] = useState('');
    const [share, setShare] = useState('');
    const shareDialog = useRef<HTMLDialogElement>(null);
    useEffect(() => {
        const dialog = shareDialog.current;
        if (share && dialog && !dialog.open) dialog.showModal();
    }, [share]);
    const [preview, setPreview] = useState<QuestionInput | null>(null);
    const editable = version.status === 'draft' || version.status === 'pending_review';
    const path = `drafts/${version.id}`;

    async function run(action: () => Promise<void>) {
        setBusy(true);
        setError('');
        setNotice('');
        try {
            await action();
        } catch (cause) {
            setError(cause instanceof Error ? cause.message : 'Yêu cầu thất bại.');
        } finally {
            setBusy(false);
        }
    }

    async function save() {
        await teacherApi(path, 'PATCH', {
            title,
            description,
            duration_minutes: duration,
            feedback_mode: mode,
            advance_seconds: advance,
            password_action: passwordAction,
            password: passwordAction === 'set' ? password : undefined,
        });
        setPassword('');
        setPasswordAction('keep');
        setNotice('Đã lưu cài đặt.');
        router.reload();
    }

    async function view(item: Item) {
        const options = await teacherApi<{ position: number; content: string; is_correct: boolean }[]>(
            `question-versions/${item.version_id}/options`,
        );
        const correct = options.find((option) => option.is_correct);
        if (!correct) throw new Error('Câu hỏi chưa đủ lựa chọn.');
        setPreview({
            type: 'single_choice',
            content: item.content,
            explanation: item.explanation,
            correct_option: keys[correct.position - 1],
            options: options.map(({ position, content }) => ({ key: keys[position - 1], content })),
        });
    }

    async function editItem(item: Item, data?: { direction: number } | { use_current: true }) {
        await teacherApi(`${path}/questions/${item.id}`, data ? 'PATCH' : 'DELETE', data);
        router.reload();
    }

    async function copyLink() {
        await navigator.clipboard.writeText(share);
        setNotice('Đã sao chép liên kết.');
    }

    return (
        <TeacherLayout active={version.status === 'pending_review' ? '/admin/review' : '/admin/exams'}>
            <Head title={`${version.title} · Atlas Quizz`} />
            <h1 className="wrap-anywhere text-3xl font-bold">{version.title}</h1>
            <p className="mt-2">
                Phiên bản {version.version_no} · {statusLabels[version.status]}
            </p>
            {version.rejection_reason && (
                <p className="mt-2 text-atlas-error">Lý do từ chối: {version.rejection_reason}</p>
            )}
            {error && (
                <p role="alert" className="my-3 text-atlas-error">
                    {error}
                </p>
            )}
            {notice && (
                <p role="status" className="my-3">
                    {notice}
                </p>
            )}
            <div className="my-6 grid gap-4 lg:grid-cols-2">
                <section className="min-w-0 space-y-3 rounded-xl border-2 bg-white p-4">
                    <h2 className="text-xl font-semibold">Cài đặt đề</h2>
                    {editable ? (
                        <>
                            <label>
                                Tiêu đề
                                <input
                                    className={field}
                                    value={title}
                                    maxLength={160}
                                    onChange={(event) => setTitle(event.target.value)}
                                />
                            </label>
                            <label>
                                Mô tả
                                <textarea
                                    className={field}
                                    value={description}
                                    onChange={(event) => setDescription(event.target.value)}
                                />
                            </label>
                            <label>
                                Số phút làm bài
                                <input
                                    className={field}
                                    type="number"
                                    min={0}
                                    value={duration}
                                    onChange={(event) => setDuration(event.target.valueAsNumber || 0)}
                                />
                            </label>
                            <p>0 phút nghĩa là không giới hạn.</p>
                            <label>
                                Phản hồi
                                <select
                                    className={field}
                                    value={mode}
                                    onChange={(event) => setMode(event.target.value as ExamVersion['feedback_mode'])}
                                >
                                    <option value="instant">Tức thì</option>
                                    <option value="after_submit">Sau khi nộp</option>
                                </select>
                            </label>
                            <label>
                                Đếm ngược trước khi chuyển câu (giây)
                                <input
                                    className={field}
                                    type="number"
                                    min={0}
                                    max={30}
                                    value={advance}
                                    onChange={(event) =>
                                        setAdvance(
                                            Math.min(30, Math.max(0, Math.trunc(event.target.valueAsNumber || 0))),
                                        )
                                    }
                                />
                            </label>
                            <p>Từ 0 đến 30 giây. Người thi có thể tắt đếm ngược; 0 giây nghĩa là chuyển câu ngay.</p>
                            <label>
                                Mật khẩu đề
                                <select
                                    className={field}
                                    value={passwordAction}
                                    onChange={(event) => setPasswordAction(event.target.value)}
                                >
                                    <option value="keep">
                                        {version.has_password ? 'Giữ mật khẩu' : 'Không đặt mật khẩu'}
                                    </option>
                                    <option value="set">Đặt mật khẩu mới</option>
                                    <option value="clear">Xóa mật khẩu</option>
                                </select>
                            </label>
                            {passwordAction === 'set' && (
                                <label>
                                    Mật khẩu mới
                                    <input
                                        className={field}
                                        type="password"
                                        autoComplete="new-password"
                                        value={password}
                                        onChange={(event) => setPassword(event.target.value)}
                                    />
                                </label>
                            )}
                            <Button disabled={busy || !title.trim()} onClick={() => void run(save)}>
                                Lưu cài đặt
                            </Button>
                        </>
                    ) : (
                        <>
                            {version.description && (
                                <p className="whitespace-pre-wrap wrap-anywhere">{version.description}</p>
                            )}
                            <p>{version.duration_minutes ? `${version.duration_minutes} phút` : 'Không giới hạn'}</p>
                            <p>
                                {version.advance_seconds
                                    ? `Đếm ngược ${version.advance_seconds} giây trước khi chuyển câu`
                                    : 'Chuyển câu ngay sau khi chọn'}
                            </p>
                            <Button
                                disabled={busy}
                                onClick={() =>
                                    void run(async () => {
                                        const nextVersion = await teacherApi<{ id: number }>(
                                            `exam-versions/${version.id}/fork`,
                                            'POST',
                                        );
                                        router.visit(`/admin/review/${nextVersion.id}`);
                                    })
                                }
                            >
                                Tạo phiên bản mới
                            </Button>
                        </>
                    )}
                    {version.status === 'draft' && (
                        <Button
                            variant="outline"
                            disabled={busy}
                            onClick={() =>
                                void run(async () => {
                                    await teacherApi(`${path}/submit`, 'POST');
                                    router.reload();
                                })
                            }
                        >
                            Gửi duyệt
                        </Button>
                    )}
                    {version.status === 'pending_review' && (
                        <>
                            <Button
                                disabled={busy}
                                onClick={() =>
                                    void run(async () => {
                                        await save();
                                        const result = await teacherApi<{ url: string }>(`${path}/publish`, 'POST');
                                        setShare(result.url);
                                        router.reload();
                                    })
                                }
                            >
                                Duyệt và xuất bản
                            </Button>
                            <label>
                                Lý do từ chối
                                <textarea
                                    className={field}
                                    maxLength={2000}
                                    value={reason}
                                    onChange={(event) => setReason(event.target.value)}
                                />
                            </label>
                            <Button
                                variant="outline"
                                disabled={busy || !reason.trim()}
                                onClick={() =>
                                    void run(async () => {
                                        await teacherApi(`${path}/reject`, 'POST', { reason });
                                        router.reload();
                                    })
                                }
                            >
                                Từ chối đề
                            </Button>
                        </>
                    )}
                    {version.is_current && version.public_code && (
                        <div className="flex flex-wrap gap-2">
                            <Button
                                variant="outline"
                                disabled={busy}
                                onClick={() =>
                                    void run(async () => {
                                        await teacherApi(`exams/${version.exam_id}/availability`, 'PATCH', {
                                            is_open: !version.is_open,
                                        });
                                        router.reload();
                                    })
                                }
                            >
                                {version.is_open ? 'Đóng đề' : 'Mở đề'}
                            </Button>
                            <Button variant="outline" onClick={() => setShare(`${base_url}/q/${version.public_code}`)}>
                                Liên kết và QR
                            </Button>
                        </div>
                    )}
                </section>
                <section className="min-w-0 space-y-3">
                    <h2 className="text-xl font-semibold">Câu hỏi</h2>
                    {preview && (
                        <Suspense fallback={<p>Đang tải xem trước…</p>}>
                            <QuestionPreview question={preview} />
                            <Button variant="outline" onClick={() => setPreview(null)}>
                                Đóng xem trước
                            </Button>
                        </Suspense>
                    )}
                    <ul className="space-y-2">
                        {questions.map((item) => (
                            <li key={item.id} className="rounded-xl border-2 bg-white p-4">
                                <p className="wrap-anywhere font-semibold">
                                    {item.position}. {item.content}
                                </p>
                                <div className="mt-2 flex flex-wrap gap-2">
                                    <Button
                                        variant="outline"
                                        disabled={busy}
                                        onClick={() => void run(() => view(item))}
                                    >
                                        Xem trước
                                    </Button>
                                    {editable && (
                                        <>
                                            <Button
                                                variant="outline"
                                                disabled={busy || item.position <= 1}
                                                onClick={() => void run(() => editItem(item, { direction: -1 }))}
                                            >
                                                Lên
                                            </Button>
                                            <Button
                                                variant="outline"
                                                disabled={busy}
                                                onClick={() => void run(() => editItem(item, { direction: 1 }))}
                                            >
                                                Xuống
                                            </Button>
                                            {item.bank_version_id && item.bank_version_id !== item.version_id && (
                                                <Button
                                                    variant="outline"
                                                    disabled={busy}
                                                    onClick={() =>
                                                        void run(() => editItem(item, { use_current: true }))
                                                    }
                                                >
                                                    Dùng phiên bản mới
                                                </Button>
                                            )}
                                            <Button
                                                variant="outline"
                                                disabled={busy}
                                                onClick={() => void run(() => editItem(item))}
                                            >
                                                Bỏ khỏi đề
                                            </Button>
                                        </>
                                    )}
                                </div>
                            </li>
                        ))}
                    </ul>
                    {next !== null && (
                        <Link
                            preserveState
                            href={`/admin/review/${version.id}?after=${next}`}
                            className={buttonVariants({ variant: 'outline' })}
                        >
                            Trang sau
                        </Link>
                    )}
                </section>
            </div>
            {share && (
                <dialog
                    ref={shareDialog}
                    onClose={() => setShare('')}
                    aria-label="Chia sẻ đề thi"
                    className="fixed inset-0 z-10 m-auto w-[min(28rem,calc(100%-2rem))] rounded-xl border-2 bg-white p-5 shadow-atlas"
                >
                    <h2 className="mb-3 text-xl font-semibold">Chia sẻ đề thi</h2>
                    {notice && <p role="status">{notice}</p>}
                    {error && (
                        <p role="alert" className="text-atlas-error">
                            {error}
                        </p>
                    )}
                    <QRCodeSVG value={share} title="Mã QR của đề thi" marginSize={4} size={180} className="mx-auto" />
                    <input
                        aria-label="Liên kết đề thi"
                        readOnly
                        value={share}
                        className={field}
                        onFocus={(event) => event.target.select()}
                    />
                    <div className="mt-4 flex flex-wrap gap-2">
                        <Button
                            onClick={() =>
                                void copyLink().catch(() =>
                                    setError('Bạn có thể chọn và sao chép liên kết trong ô bên trên.'),
                                )
                            }
                        >
                            Sao chép
                        </Button>
                        <a
                            href={share}
                            target="_blank"
                            rel="noreferrer"
                            className={buttonVariants({ variant: 'outline' })}
                        >
                            Mở thử
                        </a>
                        <Button variant="outline" onClick={() => setShare('')}>
                            Đóng
                        </Button>
                    </div>
                </dialog>
            )}
        </TeacherLayout>
    );
}
