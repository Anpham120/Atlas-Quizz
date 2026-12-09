import { Head, Link } from '@inertiajs/react';
import { Trophy } from 'lucide-react';
import { useState } from 'react';
import { Button, buttonVariants } from '../../components/ui/button';
import { type Summary } from '../../features/exams/attempt-types';
import { RankingRows, type ParticipantRank } from '../../features/exams/ranking';
import { Content } from '../../features/questions/question-preview';
import { keys } from '../../features/questions/types';
import AtlasLayout from '../../layouts/atlas-layout';
import TeacherLayout from '../../layouts/teacher-layout';
import { atlasApi } from '../../lib/teacher-api';

type Status = 'correct' | 'incorrect' | 'unanswered';
type Filter = 'all' | Status;
interface ReviewItem {
    position: number;
    content: string;
    explanation: string | null;
    selected_option_id: number | null;
    correct_option_id: number;
    answer_status: Status;
    options: { id: number; position: number; content: string }[];
}
interface Details {
    entries: ReviewItem[];
    next: number | null;
}
interface Props {
    summary: Summary;
    details: Details;
    leaders?: ParticipantRank[];
    teacher: boolean;
}

const labels = { all: 'Tất cả', correct: 'Đúng', incorrect: 'Sai', unanswered: 'Chưa trả lời' } as const;

export default function Result({ summary, details, leaders, teacher }: Props) {
    const [page, setPage] = useState(details);
    const [filter, setFilter] = useState<Filter>('all');
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');

    async function load(wanted: Filter, after?: number) {
        setBusy(true);
        setError('');
        const query = new URLSearchParams({ filter: wanted });
        if (after !== undefined) query.set('after', String(after));
        const prefix = teacher ? '/api/v1/admin/attempts' : '/api/v1/attempts';
        try {
            setPage(await atlasApi<Details>(`${prefix}/${summary.attempt_id}/review?${query}`));
            setFilter(wanted);
        } catch (cause) {
            setError(cause instanceof Error ? cause.message : 'Không tải được chi tiết.');
        } finally {
            setBusy(false);
        }
    }

    const content = (
        <div className="mx-auto w-full max-w-4xl space-y-5 sm:space-y-7">
            <Head title="Kết quả · Atlas Quizz" />
            <section className="space-y-4 rounded-2xl border-2 bg-white p-4 sm:p-6">
                <h1 className="text-2xl font-bold sm:text-3xl">Kết quả</h1>
                <div className="grid items-center gap-4 sm:grid-cols-[minmax(0,1fr)_minmax(0,1.6fr)]">
                    <p className="rounded-xl border-2 bg-atlas-primary/25 px-3 py-4 text-center text-4xl font-bold tracking-tight tabular-nums">
                        {summary.score}/10
                    </p>
                    <div className="space-y-2">
                        <p className="font-semibold">
                            {summary.total_questions - summary.unanswered_count}/{summary.total_questions} câu đã trả
                            lời
                        </p>
                        <p className="flex flex-wrap gap-x-3 gap-y-1 text-sm">
                            <span>{summary.correct_count} đúng</span>
                            <span>{summary.incorrect_count} sai</span>
                            {summary.unanswered_count > 0 && <span>{summary.unanswered_count} bỏ trống</span>}
                        </p>
                        <p className="text-sm">
                            Thời gian làm bài {Math.floor(summary.elapsed_seconds / 60)} phút{' '}
                            {summary.elapsed_seconds % 60} giây
                        </p>
                        {summary.status === 'expired' && <p>Đã chấm các lựa chọn lưu trước hạn.</p>}
                    </div>
                </div>
                <Link
                    href={teacher ? '/admin/exams' : '/'}
                    className={`${buttonVariants({ variant: 'outline' })} w-full sm:w-auto`}
                >
                    {teacher ? 'Về danh sách đề' : 'Về trang chủ'}
                </Link>
            </section>
            {leaders && (
                <section aria-labelledby="ranking-title" className="space-y-4 rounded-2xl border-2 bg-white p-4 sm:p-6">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <h2 id="ranking-title" className="flex items-center gap-2 text-xl font-bold">
                            <Trophy size={22} className="shrink-0" aria-hidden="true" />
                            Bảng xếp hạng
                        </h2>
                        <Link
                            href={`/result/${summary.attempt_id}/leaderboard`}
                            className={buttonVariants({ variant: 'outline' })}
                        >
                            Xem toàn bộ bảng xếp hạng
                        </Link>
                    </div>
                    <RankingRows entries={leaders} />
                </section>
            )}
            <section className="space-y-4">
                <h2 className="text-2xl font-semibold">Xem lại câu hỏi</h2>
                <div className="grid grid-cols-2 gap-2 sm:flex sm:flex-wrap">
                    {(Object.keys(labels) as Filter[]).map((key) => (
                        <Button
                            variant={filter === key ? 'primary' : 'outline'}
                            key={key}
                            aria-pressed={filter === key}
                            disabled={busy}
                            onClick={() => void load(key)}
                        >
                            {labels[key]}
                        </Button>
                    ))}
                </div>
                {error && (
                    <p role="alert" className="text-atlas-error">
                        {error}
                    </p>
                )}
                {page.entries.length ? (
                    page.entries.map((item) => (
                        <article
                            key={item.position}
                            className="min-w-0 space-y-3 rounded-xl border-2 bg-white p-3 sm:p-5"
                        >
                            <h3 className="font-semibold">
                                Câu {item.position} · {labels[item.answer_status]}
                            </h3>
                            <Content text={item.content} />
                            <ul className="space-y-2">
                                {item.options.map((option) => {
                                    const correct = option.id === item.correct_option_id;
                                    const selected = option.id === item.selected_option_id;
                                    return (
                                        <li
                                            className={`rounded border p-2 ${correct ? 'bg-green-100' : selected ? 'bg-red-100' : ''}`}
                                            key={option.id}
                                        >
                                            <div className="font-semibold">
                                                {keys[option.position - 1]}
                                                {selected && ' · Đã chọn'}
                                                {correct && ' · Đáp án đúng'}
                                            </div>
                                            <Content text={option.content} />
                                        </li>
                                    );
                                })}
                            </ul>
                            {item.explanation && <Content text={item.explanation} />}
                        </article>
                    ))
                ) : (
                    <p>Không có câu hỏi phù hợp.</p>
                )}
                {page.next !== null && (
                    <Button variant="outline" disabled={busy} onClick={() => void load(filter, page.next ?? undefined)}>
                        Trang sau
                    </Button>
                )}
            </section>
        </div>
    );

    return teacher ? (
        <TeacherLayout active="/admin/exams">{content}</TeacherLayout>
    ) : (
        <AtlasLayout>{content}</AtlasLayout>
    );
}
