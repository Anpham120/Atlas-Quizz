import { Head, router } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';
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
    const [remaining, setRemaining] = useState<number | null>(
        attempt.expires_at === null ? null : attempt.expires_at - attempt.server_now,
    );
    const [error, setError] = useState('');
    const [loadError, setLoadError] = useState('');
    const [busy, setBusy] = useState(false);
    const [advanceFrom, setAdvanceFrom] = useState<number | null>(null);
    const confirmation = useRef<HTMLDialogElement>(null);
    const questionHeading = useRef<HTMLHeadingElement>(null);
    const previousIndex = useRef(index);
    const busyRef = useRef(false);
    const base = `/api/v1/attempts/${attempt.id}`;
    const item = items[index];
    const queued = item ? pending[item.id] : undefined;
    const selected = queued ? queued.selected_option_id : item?.selected_option_id;
    const instant = attempt.feedback_mode === 'instant';
    const mayAdvance = !instant || Boolean(item?.confirmed && item.feedback);
    const expired = remaining !== null && remaining <= 0;
    const completed = Math.min(chunk.total, Math.max(0, answered));
    const unanswered = chunk.total - completed;

    useEffect(() => {
        if (previousIndex.current === index) return;
        previousIndex.current = index;
        questionHeading.current?.focus({ preventScroll: true });
        questionHeading.current?.scrollIntoView({ block: 'nearest' });
    }, [index]);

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

    const advance = useCallback(async () => {
        setAdvanceFrom(null);
        setLoadError('');
        if (busyRef.current || expired) return;
        if (index + 1 < items.length) {
            setIndex(index + 1);
            return;
        }
        if (next === null) return;
        busyRef.current = true;
        setBusy(true);
        try {
            if (await loadMore()) setIndex(index + 1);
        } catch (cause) {
            setLoadError(cause instanceof Error ? cause.message : 'Chưa tải được câu tiếp theo.');
        } finally {
            busyRef.current = false;
            setBusy(false);
        }
    }, [expired, index, items.length, loadMore, next]);

    const questionId = item?.id;
    useEffect(() => {
        if (advanceFrom !== questionId || !mayAdvance || busy || expired || index + 1 >= chunk.total) return;
        const timer = setTimeout(() => void advance(), instant ? 1200 : 250);
        return () => clearTimeout(timer);
    }, [advance, advanceFrom, busy, chunk.total, expired, index, instant, mayAdvance, questionId]);

    const seconds = remaining === null ? 0 : Math.ceil(remaining / 1000);
    const timerText =
        remaining === null
            ? 'Không giới hạn thời gian'
            : `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
    const short = item?.options.every(({ content }) => content.length <= 100 && !/[\n`$]/.test(content));
    const disabled = !ready || busy || expired || item?.confirmed || queued?.confirm;

    function choose(optionId: number) {
        if (!item || disabled) return;
        if (enqueue(item, optionId, instant)) {
            setLoadError('');
            setAdvanceFrom(item.id);
        }
    }

    return (
        <AtlasLayout>
            <Head title={`${attempt.title} · Atlas Quizz`} />
            <header className="mb-4 flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                <h1 className="min-w-0 wrap-anywhere text-2xl leading-tight font-bold sm:text-3xl">{attempt.title}</h1>
                <p className="rounded-lg border-2 bg-atlas-accent px-2.5 py-1.5 text-sm font-semibold tabular-nums sm:text-base">
                    {timerText}
                </p>
            </header>
            <div className="mb-4 space-y-2">
                <div className="flex flex-wrap justify-between gap-x-3 gap-y-1 text-sm sm:text-base">
                    <p>
                        <span className="font-semibold tabular-nums">
                            {completed}/{chunk.total}
                        </span>{' '}
                        câu đã chọn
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
                <progress
                    value={completed}
                    max={chunk.total || 1}
                    className="block h-2.5 w-full appearance-none overflow-hidden rounded-full border bg-white [&::-moz-progress-bar]:bg-atlas-primary [&::-webkit-progress-bar]:bg-white [&::-webkit-progress-value]:bg-atlas-primary"
                    aria-label="Tiến độ làm bài"
                />
            </div>
            {(error || syncError || loadError) && (
                <p role="alert" className="mb-3 text-atlas-error">
                    {error || syncError || loadError}
                </p>
            )}
            {sync === 'offline' && (
                <Button variant="outline" className="mb-3" onClick={() => void flush()}>
                    Thử lưu lại
                </Button>
            )}
            <div className="grid grid-cols-1 items-start gap-4 pb-[calc(4.5rem+env(safe-area-inset-bottom,0px))] lg:grid-cols-[minmax(0,1fr)_18rem] lg:pb-0">
                {item && (
                    <section className="min-w-0 space-y-4 rounded-xl border-2 bg-white p-3 sm:p-6">
                        <h2
                            ref={questionHeading}
                            tabIndex={-1}
                            className="scroll-mt-4 text-xl font-bold focus:outline-none"
                        >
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
                                        className={`flex min-h-12 min-w-0 items-start gap-2.5 rounded-lg border-2 p-2.5 sm:gap-3 sm:p-3
                                ${correct ? 'bg-green-200' : wrong ? 'bg-red-200' : selected === option.id ? 'bg-atlas-accent' : ''}`}
                                    >
                                        <input
                                            type="radio"
                                            name={`answer-${item.id}`}
                                            className="mt-1 size-4 shrink-0 accent-atlas-ink"
                                            checked={selected === option.id}
                                            onChange={() => choose(option.id)}
                                            onClick={() => {
                                                if (instant && selected === option.id) choose(option.id);
                                            }}
                                        />
                                        <span className="shrink-0 font-semibold">{keys[option.position - 1]}</span>
                                        <div className="min-w-0">
                                            <Content text={option.content} />
                                            {correct && <span className="sr-only">Đáp án đúng</span>}
                                            {wrong && <span className="sr-only">Đáp án sai đã chọn</span>}
                                        </div>
                                    </label>
                                );
                            })}
                        </fieldset>
                        <p role="status" className="sr-only">
                            {item.feedback && (item.feedback.is_correct ? 'Trả lời đúng' : 'Trả lời sai')}
                        </p>
                        {item.feedback?.explanation && (
                            <div className="rounded-lg border-2 bg-orange-100 p-3">
                                <Content text={item.feedback.explanation} />
                            </div>
                        )}
                        {loadError && (
                            <Button variant="outline" disabled={busy || expired} onClick={() => void advance()}>
                                Thử tải lại
                            </Button>
                        )}
                    </section>
                )}
                <aside className="min-w-0 space-y-3 lg:sticky lg:top-4">
                    {item && (
                        <details className="min-w-0 rounded-xl border-2 bg-white p-3 sm:p-4" open>
                            <summary className="min-h-11 cursor-pointer rounded-md px-1.5 py-2.5 font-semibold">
                                Danh sách câu
                            </summary>
                            <div className="grid max-h-60 grid-cols-[repeat(auto-fill,minmax(2.75rem,1fr))] gap-2 overflow-y-auto p-1.5 sm:max-h-72">
                                {items.map((current, currentIndex) => {
                                    const active = currentIndex === index;
                                    const wrong = current.feedback?.is_correct === false;
                                    return (
                                        <button
                                            key={current.id}
                                            type="button"
                                            disabled={busy}
                                            aria-current={active ? 'step' : undefined}
                                            aria-label={`Câu ${currentIndex + 1}${wrong ? ', trả lời sai' : ''}`}
                                            className={`min-h-11 rounded border ${wrong ? 'border-red-700 bg-red-200' : active ? 'bg-atlas-primary' : ''} ${wrong && active ? 'outline-2 outline-offset-2 outline-atlas-ink' : ''}`}
                                            onClick={() => {
                                                setAdvanceFrom(null);
                                                setLoadError('');
                                                setIndex(currentIndex);
                                            }}
                                        >
                                            {currentIndex + 1}
                                        </button>
                                    );
                                })}
                            </div>
                        </details>
                    )}
                    <div className="fixed inset-x-0 bottom-0 z-10 border-t-2 bg-white px-3 pt-2 pb-[max(.5rem,env(safe-area-inset-bottom))] lg:static lg:z-auto lg:border-0 lg:bg-transparent lg:p-0">
                        <Button
                            className="mx-auto flex min-h-12 w-full max-w-md lg:max-w-none"
                            disabled={busy || !ready || expired}
                            onClick={() => {
                                setAdvanceFrom(null);
                                if (unanswered > 0) confirmation.current?.showModal();
                                else void finish();
                            }}
                        >
                            Nộp bài
                        </Button>
                    </div>
                </aside>
            </div>
            <dialog
                ref={confirmation}
                aria-labelledby="submit-confirmation-title"
                className="fixed inset-0 m-auto max-h-[calc(100dvh-2rem)] w-[min(28rem,calc(100%-2rem))] overflow-y-auto rounded-xl border-2 bg-white p-4 shadow-atlas backdrop:bg-black/35 sm:p-5"
            >
                <h2 id="submit-confirmation-title" className="text-lg font-semibold">
                    Bạn có chắc chắn muốn nộp bài?
                </h2>
                <p className="mt-2">Còn {unanswered} câu chưa chọn.</p>
                <div className="mt-4 grid gap-2 min-[420px]:grid-cols-2">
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
