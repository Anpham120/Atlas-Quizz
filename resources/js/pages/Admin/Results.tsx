import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { Button } from '../../components/ui/button';
import TeacherLayout from '../../layouts/teacher-layout';
import { teacherApi } from '../../lib/teacher-api';

interface Monitoring {
    attempt_id: number;
    participant_name: string;
    status: 'in_progress' | 'submitted' | 'expired';
    possibly_disconnected: boolean;
    answered: number;
    total: number;
    elapsed_seconds: number;
    score: string | null;
}

interface Ranked {
    attempt_id: number;
    participant_name: string;
    rank: number;
    correct_count: number;
    total_questions: number;
    elapsed_seconds: number;
    score: string;
}

interface Page<T> {
    entries: T[];
    next: number | null;
}

interface Props {
    exam: number;
    version: number;
    versions: { id: number; version_no: number; title: string }[];
    title: string;
    first: Page<Monitoring>;
}

const statuses = { in_progress: 'Đang làm', submitted: 'Đã nộp', expired: 'Hết giờ' };
const elapsed = (seconds: number) => `${Math.floor(seconds / 60)}p ${seconds % 60}s`;

export default function ResultsPage(props: Props) {
    return <Dashboard key={props.version} {...props} />;
}

function Dashboard({ exam, version, versions, title, first }: Props) {
    const [tab, setTab] = useState<'monitoring' | 'results' | 'rank'>('monitoring');
    const [rows, setRows] = useState(first);
    const [rank, setRank] = useState<Page<Ranked>>({ entries: [], next: null });
    const [cursor, setCursor] = useState<number | null>(null);
    const [error, setError] = useState('');
    const [busy, setBusy] = useState(false);
    const generation = useRef(0);
    const waiting = useRef(false);

    useEffect(() => {
        const request = ++generation.current;
        let active = true;
        const run = async (silent = false) => {
            if (waiting.current && silent) return;
            waiting.current = true;
            if (!silent) setBusy(true);
            try {
                if (tab === 'rank') {
                    const response = await teacherApi<Page<Ranked>>(
                        `exam-versions/${version}/leaderboard${cursor === null ? '' : `?after=${cursor}`}`,
                    );
                    if (active && generation.current === request) setRank(response);
                } else {
                    const query = new URLSearchParams({ finalized: String(tab === 'results') });
                    if (cursor !== null) query.set('before', String(cursor));
                    const response = await teacherApi<Page<Monitoring>>(`exam-versions/${version}/attempts?${query}`);
                    if (active && generation.current === request) setRows(response);
                }
                if (active && generation.current === request) setError('');
            } catch (cause) {
                if (active && generation.current === request) {
                    setError(cause instanceof Error ? cause.message : 'Không tải được lượt thi.');
                }
            } finally {
                if (generation.current === request) {
                    waiting.current = false;
                    if (active) setBusy(false);
                }
            }
        };
        void run();
        const poll = () => {
            if (tab === 'monitoring' && cursor === null && document.visibilityState === 'visible') void run(true);
        };
        const timer = setInterval(poll, 7000);
        document.addEventListener('visibilitychange', poll);
        return () => {
            active = false;
            clearInterval(timer);
            document.removeEventListener('visibilitychange', poll);
        };
    }, [version, tab, cursor]);

    const next = tab === 'rank' ? rank.next : rows.next;
    const empty = tab === 'rank' ? rank.entries.length === 0 : rows.entries.length === 0;
    return (
        <TeacherLayout active="/admin/exams">
            <Head title={`Kết quả · ${title}`} />
            <h1 className="wrap-anywhere text-3xl font-bold">{title}</h1>
            <label className="mt-4 block">
                Phiên bản đề
                <select
                    className="mt-1 block min-h-11 w-full min-w-0 max-w-full truncate rounded-lg border-2 bg-white px-3"
                    value={version}
                    onChange={(event) => router.get(`/admin/exams/${exam}/results`, { version: event.target.value })}
                >
                    {versions.map((item) => (
                        <option key={item.id} value={item.id}>
                            Phiên bản {item.version_no} · {item.title}
                        </option>
                    ))}
                </select>
            </label>
            <div className="my-4 flex flex-wrap gap-2">
                {(
                    [
                        ['monitoring', 'Giám sát'],
                        ['results', 'Kết quả'],
                        ['rank', 'Xếp hạng'],
                    ] as const
                ).map(([key, label]) => (
                    <Button
                        key={key}
                        aria-pressed={tab === key}
                        variant={tab === key ? 'primary' : 'outline'}
                        onClick={() => {
                            setTab(key);
                            setCursor(null);
                        }}
                    >
                        {label}
                    </Button>
                ))}
            </div>
            {error && (
                <p role="alert" className="mb-3 text-atlas-error">
                    {error}
                </p>
            )}
            {busy ? (
                <p role="status">Đang tải…</p>
            ) : empty ? (
                <p>Chưa có lượt thi phù hợp.</p>
            ) : (
                <div className="max-w-full overflow-x-auto rounded-lg border-2 bg-white">
                    <table className="w-full text-left [&_td]:px-3 [&_td]:py-2 [&_th]:p-3">
                        <thead className="bg-atlas-accent">
                            <tr>
                                {(tab === 'rank'
                                    ? ['Hạng', 'Thí sinh', 'Số đúng', 'Điểm', 'Thời gian']
                                    : ['Thí sinh', 'Trạng thái', 'Đã trả lời', 'Điểm', 'Thời gian', 'Chi tiết']
                                ).map((label) => (
                                    <th key={label} scope="col">
                                        {label}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {tab === 'rank'
                                ? rank.entries.map((entry) => (
                                      <tr key={entry.attempt_id} className="border-t">
                                          <td>{entry.rank}</td>
                                          <td>{entry.participant_name}</td>
                                          <td>
                                              {entry.correct_count}/{entry.total_questions}
                                          </td>
                                          <td>{entry.score}</td>
                                          <td>{elapsed(entry.elapsed_seconds)}</td>
                                      </tr>
                                  ))
                                : rows.entries.map((entry) => (
                                      <tr key={entry.attempt_id} className="border-t">
                                          <td>{entry.participant_name}</td>
                                          <td>
                                              {entry.possibly_disconnected
                                                  ? 'Có thể mất kết nối'
                                                  : statuses[entry.status]}
                                          </td>
                                          <td>
                                              {entry.answered}/{entry.total}
                                          </td>
                                          <td>{entry.score ?? '—'}</td>
                                          <td>{elapsed(entry.elapsed_seconds)}</td>
                                          <td>
                                              {entry.status !== 'in_progress' && (
                                                  <Link
                                                      className="underline"
                                                      href={`/admin/attempts/${entry.attempt_id}/review`}
                                                  >
                                                      Xem bài
                                                  </Link>
                                              )}
                                          </td>
                                      </tr>
                                  ))}
                        </tbody>
                    </table>
                </div>
            )}
            <div className="mt-4 flex gap-2">
                {cursor !== null && (
                    <Button variant="outline" onClick={() => setCursor(null)}>
                        Trang đầu
                    </Button>
                )}
                {next !== null && (
                    <Button variant="outline" disabled={busy} onClick={() => setCursor(next)}>
                        Trang sau
                    </Button>
                )}
            </div>
        </TeacherLayout>
    );
}
