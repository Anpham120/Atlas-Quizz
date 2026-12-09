import { Head, Link } from '@inertiajs/react';
import { buttonVariants } from '../../components/ui/button';
import TeacherLayout from '../../layouts/teacher-layout';

interface Props {
    entries: { id: number; title: string; question_count: number }[];
    next: number | null;
}

export default function Review({ entries, next }: Props) {
    return (
        <TeacherLayout active="/admin/review">
            <Head title="Hàng chờ duyệt · Atlas Quizz" />
            <h1 className="mb-5 text-3xl font-bold">Hàng chờ duyệt</h1>
            {entries.length === 0 ? (
                <p>Chưa có đề thi chờ duyệt.</p>
            ) : (
                <ul className="grid gap-3">
                    {entries.map((entry) => (
                        <li key={entry.id} className="rounded-xl border-2 bg-white p-4">
                            <h2 className="font-semibold">
                                <Link href={`/admin/review/${entry.id}`} className="underline">
                                    {entry.title}
                                </Link>
                            </h2>
                            <p>{entry.question_count} câu hỏi</p>
                        </li>
                    ))}
                </ul>
            )}
            {next !== null && (
                <Link
                    href={`/admin/review?before=${next}`}
                    className={`${buttonVariants({ variant: 'outline' })} mt-4`}
                >
                    Trang sau
                </Link>
            )}
        </TeacherLayout>
    );
}
