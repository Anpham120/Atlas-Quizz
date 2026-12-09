import { Form, Head, Link } from '@inertiajs/react';
import { ArrowRight, BookOpen, Compass, Lock, Search } from 'lucide-react';
import { Button, buttonVariants } from '../components/ui/button';
import { type PublicExam } from '../features/exams/public-types';
import AtlasLayout from '../layouts/atlas-layout';

interface Props {
    listing: { entries: PublicExam[]; next: number | null };
    search: string;
}

export default function Home({ listing, search }: Props) {
    return (
        <AtlasLayout
            action={
                <Link href="/admin" className={buttonVariants({ variant: 'outline' })}>
                    Quản trị <ArrowRight size={16} aria-hidden="true" />
                </Link>
            }
        >
            <Head title="Atlas Quizz" />
            <section className="flex items-center justify-between gap-8 rounded-2xl border-2 bg-atlas-accent/75 p-4 shadow-atlas sm:p-8 lg:px-10">
                <div className="w-full max-w-2xl min-w-0">
                    <h1 className="text-3xl leading-tight font-bold tracking-tight sm:text-5xl">Hôm nay học gì?</h1>
                    <p className="mt-2 max-w-lg leading-relaxed sm:text-lg">
                        Chọn đề thi nội bộ và luyện tập ngay khi đề được mở.
                    </p>
                    <Form
                        key={search}
                        action="/"
                        method="get"
                        role="search"
                        className="mt-5 flex w-full max-w-lg items-center gap-2 rounded-xl border-2 bg-white p-1.5 focus-within:ring-2 focus-within:ring-atlas-ink/25 focus-within:ring-offset-2 focus-within:ring-offset-atlas-accent sm:mt-6"
                    >
                        <Search size={20} className="ml-1.5 shrink-0 text-atlas-ink/65 sm:ml-2" aria-hidden="true" />
                        <input
                            name="search"
                            type="search"
                            aria-label="Tìm đề thi"
                            defaultValue={search}
                            maxLength={120}
                            autoComplete="off"
                            className="min-h-11 min-w-0 flex-1 bg-transparent px-1.5 text-base focus:outline-none"
                            placeholder="Nhập tên đề thi"
                        />
                        <Button type="submit" className="shrink-0 border-0 px-3 shadow-none sm:px-5">
                            Tìm
                        </Button>
                    </Form>
                </div>
                <Compass
                    size={100}
                    strokeWidth={1.15}
                    className="mr-4 hidden shrink-0 text-atlas-ink/75 md:block lg:mr-8"
                    aria-hidden="true"
                />
            </section>
            <section className="mt-7 sm:mt-9" aria-labelledby="exams">
                <h2 id="exams" className="mb-3 text-2xl font-semibold sm:mb-4">
                    Đề thi
                </h2>
                {listing.entries.length > 0 ? (
                    <ul className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        {listing.entries.map((exam) => (
                            <li
                                key={exam.id}
                                className="flex min-w-0 flex-col gap-3 rounded-xl border-2 bg-white p-4 sm:p-5"
                            >
                                <h3 className="wrap-anywhere text-lg font-semibold">{exam.title}</h3>
                                <p className="text-sm">
                                    {exam.question_count} câu ·{' '}
                                    {exam.duration_minutes === 0 ? 'Không giới hạn' : `${exam.duration_minutes} phút`}
                                </p>
                                {exam.requires_password && (
                                    <p className="flex items-center gap-2 text-sm">
                                        <Lock size={16} aria-hidden="true" />
                                        Có mật khẩu
                                    </p>
                                )}
                                <Link
                                    href={`/q/${exam.code}`}
                                    className={`${buttonVariants()} mt-auto w-full sm:w-auto sm:self-start`}
                                >
                                    Làm bài <ArrowRight size={16} aria-hidden="true" />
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
