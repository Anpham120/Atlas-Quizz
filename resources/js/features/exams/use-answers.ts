import { router } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { ApiError, atlasApi } from '../../lib/teacher-api';
import { type Answer, type Chunk, type ExamItem, type Feedback, type PendingAnswer } from './attempt-types';
import { deletePending, readPending, storePending } from './pending-answers';
import { type AttemptStatus } from './public-types';

interface SavedAnswer {
    answer: Answer;
    feedback?: Feedback;
}

export function useAnswers(attempt: AttemptStatus, initial: Chunk) {
    const [items, setItems] = useState(initial.entries);
    const [next, setNext] = useState(initial.next);
    const [pending, setPending] = useState<Record<number, PendingAnswer>>({});
    const [sync, setSync] = useState<'saved' | 'saving' | 'offline'>('saved');
    const [error, setError] = useState('');
    const [ready, setReady] = useState(false);
    const queue = useRef(new Map<number, PendingAnswer>());
    const baseline = useRef(new Map(initial.entries.map((item) => [item.id, item.selected_option_id !== null])));
    const request = useRef<Promise<boolean> | null>(null);
    const uploads = useRef<Promise<unknown>>(Promise.resolve());
    const base = `/api/v1/attempts/${attempt.id}`;

    const publishPending = useCallback(() => setPending(Object.fromEntries(queue.current)), []);

    useEffect(() => {
        let disposed = false;
        void readPending(attempt.id)
            .then((saved) => {
                if (disposed) return;
                for (const answer of saved) queue.current.set(answer.question, answer);
                publishPending();
            })
            .catch(() => {
                if (!disposed) setError('Trình duyệt không lưu được thay đổi để phục hồi ngoại tuyến.');
            })
            .finally(() => {
                if (!disposed) setReady(true);
            });
        return () => {
            disposed = true;
        };
    }, [attempt.id, publishPending]);

    const flush = useCallback(() => {
        if (request.current) return request.current;
        if (!queue.current.size) return Promise.resolve(true);
        setSync('saving');
        const run = async () => {
            await uploads.current;
            while (queue.current.size) {
                const entry = queue.current.values().next().value;
                if (!entry) break;
                let result: SavedAnswer;
                try {
                    result = await atlasApi<SavedAnswer>(
                        `${base}/answers/${entry.question}${entry.confirm ? '/confirm' : ''}`,
                        entry.confirm ? 'POST' : 'PUT',
                        { selected_option_id: entry.selected_option_id, revision: entry.revision },
                    );
                } catch (cause) {
                    setError(cause instanceof Error ? cause.message : 'Chưa thể lưu đáp án.');
                    setSync('offline');
                    if (cause instanceof ApiError && cause.status === 409) {
                        try {
                            const status = await atlasApi<AttemptStatus>(base);
                            if (status.status !== 'in_progress') {
                                router.visit(`/result/${attempt.id}`);
                            } else {
                                if (queue.current.get(entry.question)?.revision === entry.revision)
                                    queue.current.delete(entry.question);
                                await deletePending(entry).catch(() => undefined);
                                publishPending();
                                setError('Câu này đã được lưu ở phiên khác. Hãy tải lại để lấy đáp án mới nhất.');
                            }
                        } catch {
                            // Keep the pending entry when the request state cannot be verified...
                        }
                    }
                    return false;
                }
                setItems((existing) =>
                    existing.map((item) =>
                        item.id === entry.question
                            ? { ...item, ...result.answer, feedback: result.feedback ?? item.feedback }
                            : item,
                    ),
                );
                if (queue.current.get(entry.question)?.revision === entry.revision)
                    queue.current.delete(entry.question);
                publishPending();
                await deletePending(entry).catch(() => undefined);
            }
            setError('');
            setSync('saved');
            return true;
        };
        request.current = run().finally(() => {
            request.current = null;
        });
        return request.current;
    }, [attempt.id, base, publishPending]);

    useEffect(() => {
        if (!ready || !Object.keys(pending).length) return;
        const timer = setTimeout(() => {
            void flush();
        }, 350);
        return () => clearTimeout(timer);
    }, [ready, pending, flush]);

    useEffect(() => {
        const reconnect = () => {
            void flush();
        };
        window.addEventListener('online', reconnect);
        return () => window.removeEventListener('online', reconnect);
    }, [flush]);

    function enqueue(item: ExamItem, selected: number | null, confirm: boolean) {
        const prior = queue.current.get(item.id);
        if (item.confirmed || prior?.confirm) return false;
        const entry = {
            attempt: attempt.id,
            question: item.id,
            revision: Math.max(prior?.revision ?? 0, item.revision) + 1,
            selected_option_id: selected,
            confirm,
        };
        queue.current.set(item.id, entry);
        setSync('saving');
        publishPending();
        uploads.current = uploads.current
            .then(() => storePending(entry))
            .catch(() => {
                setError('Trình duyệt không lưu được thay đổi để phục hồi ngoại tuyến.');
            });
        if (confirm) void flush();
        return true;
    }

    const loadMore = useCallback(
        async (after: number | null = next) => {
            if (after === null) return null;
            const chunk = await atlasApi<Chunk>(`${base}/questions?after=${after}`);
            for (const item of chunk.entries) {
                if (!baseline.current.has(item.id)) baseline.current.set(item.id, item.selected_option_id !== null);
            }
            setItems((previous) => [
                ...previous,
                ...chunk.entries.filter((entry) => !previous.some((item) => entry.id === item.id)),
            ]);
            setNext(chunk.next);
            return chunk;
        },
        [base, next],
    );

    const answered = items.reduce((count, item) => {
        const queued = pending[item.id];
        const current = queued ? queued.selected_option_id : item.selected_option_id;
        return count + Number(current !== null) - Number(baseline.current.get(item.id));
    }, attempt.answered_count);
    return { items, pending, sync, error, ready, enqueue, flush, loadMore, next, answered };
}
