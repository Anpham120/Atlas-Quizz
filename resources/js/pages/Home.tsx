import { Head, Link, router } from '@inertiajs/react';
import { ArrowRight, BookOpen, Compass, Lock } from 'lucide-react';
import { useState } from 'react';
import { Button, buttonVariants } from '../components/ui/button';
import { type PublicExam } from '../features/exams/public-types';
import AtlasLayout from '../layouts/atlas-layout';

interface Props {
    listing: { entries: PublicExam[]; next: number | null };
    search: string;
}

export default function Home({ listing, search }: Props) {
    const [query, setQuery] = useState(search);

    return (
        <AtlasLayout
            action={
                <Link href="/admin" className={buttonVariants({ variant: 'outline' })}>
                    Quản trị <ArrowRight size={16} aria-hidden="true" />
                </Link>
            }
        >
            <Head title="Atlas Quizz" />
            <section className="flex items-center justify-between gap-5 rounded-xl border-2 bg-atlas-accent p-4 shadow-atlas sm:p-8 lg:p-10">
                <div className="min-w-0">
                    <h1 className="text-3xl font-bold tracking-tight sm:text-5xl lg:text-6xl">Hôm nay học gì?</h1>
                    <p className="mt-3 max-w-md text-base leading-relaxed sm:text-lg">
                        Chọn đề thi nội bộ và luyện tập ngay khi đề được mở.
                    </p>
                </div>
                <Compass size={120} strokeWidth={1.15} className="hidden shrink-0 sm:block" aria-hidden="true" />
            </section>
            <section className="mt-6 sm:mt-10" aria-labelledby="exams">
                <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                    <h2 id="exams" className="text-2xl font-semibold">
                        Đề thi
                    </h2>
                    <div className="grid w-full grid-cols-[minmax(0,1fr)_auto] gap-2 sm:w-auto">
                        <input
                            aria-label="Tìm đề thi"
                            value={query}
                            maxLength={120}
                            onChange={(event) => setQuery(event.target.value)}
                            onKeyDown={(event) => {
                                if (event.key === 'Enter') router.get('/', { search: query });
                            }}
                            className="min-h-11 w-full min-w-0 rounded-lg border-2 bg-white px-3 text-base"
                            placeholder="Tìm đề thi"
                        />
                        <Button variant="outline" onClick={() => router.get('/', { search: query })}>
                            Tìm
                        </Button>
                    </div>
                </div>
                {listing.entries.length > 0 ? (
                    <ul className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                        {listing.entries.map((exam) => (
                            <li key={exam.id} className="flex min-w-0 flex-col gap-3 rounded-xl border-2 bg-white p-4">
                                <h3 className="wrap-anywhere text-lg font-semibold">{exam.title}</h3>
                                <p>
                                    {exam.question_count} câu ·{' '}
                                    {exam.duration_minutes === 0 ? 'Không giới hạn' : `${exam.duration_minutes} phút`}
                                </p>
                                {exam.requires_password && (
                                    <p className="flex items-center gap-2">
                                        <Lock size={16} aria-hidden="true" />
                                        Có mật khẩu
                                    </p>
                                )}
                                <Link
                                    href={`/q/${exam.code}`}
                                    className={`${buttonVariants()} mt-auto w-full sm:w-auto sm:self-start`}
                                >
                                    Làm bài
                                </Link>
                            </li>
                        ))}
                    </ul>
                ) : (
                    <div className="flex items-center gap-4 rounded-xl border-2 bg-white p-5">
                        <span className="grid size-11 shrink-0 place-items-center rounded-lg border-2 bg-atlas-secondary">
                            <BookOpen size={21} aria-hidden="true" />
                        </span>
                        <p>{search ? 'Không tìm thấy đề thi phù hợp.' : 'Chưa có đề thi đang mở.'}</p>
                    </div>
                )}
                {listing.next !== null && (
                    <Link
                        href={`/?${new URLSearchParams({ search, before: String(listing.next) })}`}
                        className={`${buttonVariants({ variant: 'outline' })} mt-4`}
                    >
                        Trang sau
                    </Link>
                )}
            </section>
        </AtlasLayout>
    );
}
