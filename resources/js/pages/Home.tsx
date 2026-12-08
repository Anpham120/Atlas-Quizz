import { Head, Link } from '@inertiajs/react';
import { ArrowRight, BookOpen, Compass } from 'lucide-react';
import { buttonVariants } from '../components/ui/button';
import AtlasLayout from '../layouts/atlas-layout';

export default function Home() {
    return (
        <AtlasLayout
            action={
                <Link href="/admin" className={buttonVariants({ variant: 'outline' })}>
                    Quản trị <ArrowRight size={16} aria-hidden="true" />
                </Link>
            }
        >
            <Head title="Atlas Quizz" />
            <section className="flex items-center justify-between gap-6 rounded-xl border-2 bg-atlas-accent p-6 shadow-atlas sm:p-10">
                <div>
                    <h1 className="text-4xl font-bold tracking-tight sm:text-6xl">Hôm nay học gì?</h1>
                    <p className="mt-4 max-w-md text-base leading-relaxed sm:text-lg">
                        Chọn đề thi nội bộ và luyện tập ngay khi đề được mở.
                    </p>
                </div>
                <Compass size={120} strokeWidth={1.15} className="hidden shrink-0 sm:block" aria-hidden="true" />
            </section>

            <section className="mt-10" aria-labelledby="exams">
                <h2 id="exams" className="mb-4 text-2xl font-semibold">
                    Đề thi
                </h2>
                <div className="flex items-center gap-4 rounded-xl border-2 bg-white p-5">
                    <span className="grid size-11 shrink-0 place-items-center rounded-lg border-2 bg-atlas-secondary">
                        <BookOpen size={21} aria-hidden="true" />
                    </span>
                    <p>Chưa có đề thi đang mở.</p>
                </div>
            </section>
        </AtlasLayout>
    );
}
