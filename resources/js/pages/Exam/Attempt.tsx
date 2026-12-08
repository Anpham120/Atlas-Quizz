import { Head, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { Button } from '../../components/ui/button';
import { type Chunk, type Summary } from '../../features/exams/attempt-types';
import { type AttemptStatus } from '../../features/exams/public-types';
import { useAnswers } from '../../features/exams/use-answers';
import { Content } from '../../features/questions/question-preview';
import { keys } from '../../features/questions/types';
import AtlasLayout from '../../layouts/atlas-layout';
import { atlasApi } from '../../lib/teacher-api';

export default function Attempt({ attempt, chunk }: { attempt: AttemptStatus; chunk: Chunk }) {
    const {
        items,
        pending,
        sync,
        error: syncError,
        ready,
        enqueue,
        flush,
        loadMore,
        next,
        answered,
    } = useAnswers(attempt, chunk);
    const [index, setIndex] = useState(0);
    const [flags, setFlags] = useState<number[]>(() => {
        try {
            return JSON.parse(localStorage.getItem(`atlas-review-${attempt.id}`) ?? '[]') as number[];
        } catch {
            return [];
        }
    });
    const [remaining, setRemaining] = useState<number | null>(
        attempt.expires_at === null ? null : attempt.expires_at - attempt.server_now,
    );
    const [error, setError] = useState('');
    const [busy, setBusy] = useState(false);
    const confirmation = useRef<HTMLDialogElement>(null);
    const busyRef = useRef(false);
    const base = `/api/v1/attempts/${attempt.id}`;
    const item = items[index];
    const queued = item ? pending[item.id] : undefined;
    const selected = queued ? queued.selected_option_id : item?.selected_option_id;
    const expired = remaining !== null && remaining <= 0;
    const completed = Math.min(chunk.total, Math.max(0, answered));

    useEffect(() => {
        const timer = setInterval(() => {
            if (navigator.onLine)
                void atlasApi(`${base}/heartbeat`, 'POST')
                    .then(() => flush())
                    .catch(() => undefined);
        }, 25_000);
        return () => clearInterval(timer);
    }, [base, flush]);

    useEffect(() => {
        if (attempt.expires_at === null) return;
        let until = attempt.expires_at - attempt.server_now + performance.now();
        let checking = false;
        let disposed = false;
        let retryAt = 0;
        const timer = setInterval(() => {
            const left = until - performance.now();
            setRemaining(Math.max(0, left));
            if (left > 0 || checking || performance.now() < retryAt) return;
            checking = true;
            void atlasApi<AttemptStatus>(base)
                .then((status) => {
                    if (disposed) return;
                    if (status.status !== 'in_progress') router.visit(`/result/${attempt.id}`, { replace: true });
                    if (status.expires_at !== null) until = status.expires_at - status.server_now + performance.now();
                })
                .catch(() => {
                    retryAt = performance.now() + 3_000;
                })
                .finally(() => {
                    checking = false;
                });
        }, 250);
        return () => {
            disposed = true;
            clearInterval(timer);
        };
    }, [attempt.expires_at, attempt.id, attempt.server_now, base]);

    async function finish() {
        if (busyRef.current) return;
        busyRef.current = true;
        setBusy(true);
        setError('');
        try {
            if (!expired && !(await flush())) throw new Error('Còn đáp án chưa đồng bộ. Kiểm tra kết nối rồi thử lại.');
            await atlasApi<Summary>(`${base}/submit`, 'POST');
            router.visit(`/result/${attempt.id}`, { replace: true });
        } catch (cause) {
            setError(cause instanceof Error ? cause.message : 'Chưa thể nộp bài.');
            busyRef.current = false;
            setBusy(false);
        }
    }

    async function advance() {
        if (index + 1 < items.length) {
            setIndex(index + 1);
            return;
        }
        if (busyRef.current) return;
        busyRef.current = true;
        setBusy(true);
        try {
            if (await loadMore()) setIndex(index + 1);
        } catch (cause) {
            setError(cause instanceof Error ? cause.message : 'Chưa tải được câu tiếp theo.');
        } finally {
            busyRef.current = false;
            setBusy(false);
        }
    }

    function toggleFlag(id: number) {
        const updated = flags.includes(id) ? flags.filter((flag) => flag !== id) : [...flags, id];
        setFlags(updated);
        try {
            localStorage.setItem(`atlas-review-${attempt.id}`, JSON.stringify(updated));
        } catch {
            setError('Trình duyệt không lưu được dấu xem lại.');
        }
    }

    const seconds = remaining === null ? 0 : Math.ceil(remaining / 1000);
    const timerText =
        remaining === null
            ? 'Không giới hạn thời gian'
            : `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
    const short = item?.options.every(({ content }) => content.length <= 100 && !/[\n`$]/.test(content));
    const disabled = !ready || busy || expired || item?.confirmed || queued?.confirm;

    return (
        <AtlasLayout>
            <Head title={`${attempt.title} · Atlas Quizz`} />
            <header className="mb-4 flex flex-wrap items-center justify-between gap-3">
                <h1 className="wrap-anywhere text-3xl font-bold">{attempt.title}</h1>
                <p className="rounded-lg border-2 bg-atlas-accent p-2 font-semibold tabular-nums">{timerText}</p>
            </header>
            <progress value={completed} max={chunk.total || 1} className="w-full" aria-label="Tiến độ làm bài" />
            <div className="mb-4 flex flex-wrap justify-between gap-2">
                <p>
                    {completed}/{chunk.total} câu đã chọn
                </p>
                <p role="status" aria-live="polite">
                    {expired
                        ? 'Đã hết giờ'
                        : sync === 'saving'
                          ? 'Đang lưu'
                          : sync === 'offline'
                            ? 'Chưa đồng bộ'
                            : 'Đã lưu'}
                </p>
            </div>
            {(error || syncError) && (
                <p role="alert" className="mb-3 text-atlas-error">
                    {error || syncError}
                </p>
            )}
            {sync === 'offline' && (
                <Button variant="outline" className="mb-3" onClick={() => void flush()}>
                    Thử lưu lại
                </Button>
            )}
            {item && (
                <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_16rem]">
                    <section className="min-w-0 space-y-4 rounded-xl border-2 bg-white p-4 sm:p-6">
                        <h2 className="text-xl font-bold">
                            Câu {index + 1}/{chunk.total}
                        </h2>
                        <Content text={item.content} />
                        <fieldset disabled={disabled} className={`grid min-w-0 gap-3 ${short ? 'lg:grid-cols-2' : ''}`}>
                            <legend className="sr-only">Chọn đáp án</legend>
                            {item.options.map((option) => {
                                const correct = item.feedback?.correct_option_id === option.id;
                                const wrong = !!item.feedback && selected === option.id && !correct;
                                return (
                                    <label
                                        key={option.id}
                                        className={`flex min-h-11 min-w-0 items-start gap-3 rounded-lg border-2 p-3
                                ${correct ? 'bg-green-100' : wrong ? 'bg-red-100' : selected === option.id ? 'bg-atlas-accent' : ''}`}
                                    >
                                        <input
                                            type="radio"
                                            name={`answer-${item.id}`}
                                            className="mt-1"
                                            checked={selected === option.id}
                                            onChange={() => enqueue(item, option.id, false)}
                                        />
                                        <span className="font-semibold">{keys[option.position - 1]}</span>
                                        <div className="min-w-0">
                                            <Content text={option.content} />
                                            {correct && <p>Đáp án đúng</p>}
                                            {wrong && <p>Đã chọn sai</p>}
                                        </div>
                                    </label>
                                );
                            })}
                        </fieldset>
                        {attempt.feedback_mode === 'instant' && !item.confirmed && (
                            <Button
                                disabled={disabled || selected == null}
                                onClick={() => enqueue(item, selected ?? null, true)}
                            >
                                Kiểm tra đáp án
                            </Button>
                        )}
                        {item.feedback && (
                            <div role="status" className="rounded-lg border-2 bg-atlas-bg p-3">
                                <p className="font-semibold">
                                    {item.feedback.is_correct ? 'Bạn trả lời đúng' : 'Bạn trả lời sai'}
                                </p>
                                {item.feedback.explanation && <Content text={item.feedback.explanation} />}
                            </div>
                        )}
                        <div className="flex flex-wrap gap-2">
                            <Button variant="outline" onClick={() => setIndex(index - 1)} disabled={index === 0}>
                                Câu trước
                            </Button>
                            <Button
                                variant="outline"
                                onClick={() => void advance()}
                                disabled={busy || (index + 1 === items.length && next === null)}
                            >
                                Câu sau
                            </Button>
                            <Button
                                variant="outline"
                                aria-pressed={flags.includes(item.id)}
                                onClick={() => toggleFlag(item.id)}
                            >
                                Xem lại
                            </Button>
                        </div>
                    </section>
                    <details className="min-w-0 rounded-xl border-2 bg-white p-4" open>
                        <summary className="cursor-pointer font-semibold">Danh sách câu</summary>
                        <div className="mt-3 grid grid-cols-5 gap-2">
                            {items.map((current, currentIndex) => (
                                <button
                                    key={current.id}
                                    type="button"
                                    aria-current={currentIndex === index ? 'step' : undefined}
                                    aria-label={`Câu ${currentIndex + 1}${flags.includes(current.id) ? ', đánh dấu xem lại' : ''}`}
                                    className={`min-h-11 rounded border ${currentIndex === index ? 'bg-atlas-primary' : flags.includes(current.id) ? 'bg-atlas-accent' : ''}`}
                                    onClick={() => setIndex(currentIndex)}
                                >
                                    {currentIndex + 1}
                                </button>
                            ))}
                        </div>
                    </details>
                </div>
            )}
            <Button
                className="mt-5"
                disabled={busy || !ready || expired}
                onClick={() => confirmation.current?.showModal()}
            >
                Nộp bài
            </Button>
            <dialog
                ref={confirmation}
                aria-label="Xác nhận nộp bài"
                className="fixed inset-0 m-auto w-[min(28rem,calc(100%-2rem))] rounded-xl border-2 bg-white p-5 shadow-atlas backdrop:bg-black/35"
            >
                <p>{chunk.total - completed} câu chưa chọn. Bạn có muốn nộp bài?</p>
                <div className="mt-4 flex gap-2">
                    <Button
                        onClick={() => {
                            confirmation.current?.close();
                            void finish();
                        }}
                    >
                        Xác nhận nộp
                    </Button>
                    <Button variant="outline" onClick={() => confirmation.current?.close()}>
                        Tiếp tục làm
                    </Button>
                </div>
            </dialog>
        </AtlasLayout>
    );
}
