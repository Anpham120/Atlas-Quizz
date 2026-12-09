import { Clock } from 'lucide-react';

export interface ParticipantRank {
    rank: number;
    elapsed_seconds: number;
    score: string;
    is_viewer: boolean;
}

export function RankingRows({ entries }: { entries: ParticipantRank[] }) {
    return (
        <ul className="space-y-2">
            {entries.map((entry, index) => (
                <li
                    key={index}
                    className={`grid min-w-0 grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 rounded-lg border p-2.5 sm:px-4 ${entry.is_viewer ? 'bg-atlas-primary/20' : 'bg-atlas-bg/55'}`}
                >
                    <span
                        aria-label={`Hạng ${entry.rank}`}
                        className="min-w-9 rounded-md border bg-white px-1.5 py-1 text-center text-sm font-semibold tabular-nums"
                    >
                        #{entry.rank}
                    </span>
                    <div className="min-w-0">
                        <p className="font-semibold">{entry.is_viewer ? 'Bạn' : 'Thí sinh ẩn danh'}</p>
                        <p className="flex items-center gap-1.5 text-sm tabular-nums">
                            <Clock size={14} className="shrink-0" aria-hidden="true" />
                            {Math.floor(entry.elapsed_seconds / 60)}p {entry.elapsed_seconds % 60}s
                        </p>
                    </div>
                    <p className="text-right font-semibold tabular-nums">{entry.score} điểm</p>
                </li>
            ))}
        </ul>
    );
}
