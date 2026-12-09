import { Head, Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import { buttonVariants } from '../../components/ui/button';
import { RankingRows, type ParticipantRank } from '../../features/exams/ranking';
import AtlasLayout from '../../layouts/atlas-layout';

interface Props {
    attempt_id: number;
    ranking: { entries: ParticipantRank[]; next: number | null };
    after: number | null;
}

export default function Leaderboard({ attempt_id, ranking, after }: Props) {
    const result = `/result/${attempt_id}`;
    const url = `${result}/leaderboard`;
    const outline = buttonVariants({ variant: 'outline' });

    return (
        <AtlasLayout>
            <Head title="Bảng xếp hạng · Atlas Quizz" />
            <section
                aria-labelledby="ranking-heading"
                className="mx-auto max-w-3xl space-y-4 rounded-2xl border-2 bg-white p-4 sm:p-6"
            >
                <header className="flex flex-wrap items-center justify-between gap-3">
                    <h1 id="ranking-heading" className="text-2xl font-bold sm:text-3xl">
                        Bảng xếp hạng
                    </h1>
                    <Link className={outline} href={result}>
                        <ArrowLeft size={16} aria-hidden="true" /> Về kết quả
                    </Link>
                </header>
                {ranking.entries.length ? (
                    <RankingRows entries={ranking.entries} />
                ) : (
                    <p>Trang này chưa có lượt thi.</p>
                )}
                {(after !== null || ranking.next !== null) && (
                    <nav aria-label="Trang bảng xếp hạng" className="flex flex-wrap gap-2">
                        {after !== null && (
                            <Link href={url} className={outline}>
                                Trang đầu
                            </Link>
                        )}
                        {ranking.next !== null && (
                            <Link href={`${url}?after=${ranking.next}`} className={outline}>
                                Trang sau
                            </Link>
                        )}
                    </nav>
                )}
            </section>
        </AtlasLayout>
    );
}
