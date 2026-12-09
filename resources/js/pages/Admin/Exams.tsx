import { Head, Link } from '@inertiajs/react';
import { buttonVariants } from '../../components/ui/button';
import { statusLabels, type ExamVersion } from '../../features/exams/admin-types';
import TeacherLayout from '../../layouts/teacher-layout';

export default function Exams({ versions, next }: { versions: ExamVersion[]; next: number | null }) {
    return (
        <TeacherLayout active="/admin/exams">
            <Head title="Đề thi · Atlas Quizz" />
            <h1 className="mb-5 text-3xl font-bold">Đề thi</h1>
            {versions.length ? (
                <ul className="grid gap-3">
                    {versions.map((version) => (
                        <li
                            key={version.id}
                            className="flex flex-wrap items-center justify-between gap-2 rounded-xl border-2 bg-white p-4"
                        >
                            <div>
                                <h2 className="wrap-anywhere font-semibold">
                                    <Link className="underline" href={`/admin/review/${version.id}`}>
                                        {version.title}
                                    </Link>
                                </h2>
                                <p>
                                    Phiên bản {version.version_no} · {statusLabels[version.status]}
                                    {version.is_current ? (version.is_open ? ' · Đang mở' : ' · Đã đóng') : ''}
                                </p>
                            </div>
                            {version.status === 'published' && (
                                <Link
                                    href={`/admin/exams/${version.exam_id}/results?version=${version.id}`}
                                    className={buttonVariants({ variant: 'outline' })}
                                >
                                    Kết quả
                                </Link>
                            )}
                            {version.is_current && version.public_code && (
                                <Link
                                    href={`/q/${version.public_code}`}
                                    className={buttonVariants({ variant: 'outline' })}
                                >
                                    Mở trang đề
                                </Link>
                            )}
                        </li>
                    ))}
                </ul>
            ) : (
                <p>Chưa có đề thi.</p>
            )}
            {next !== null && (
                <Link href={`/admin/exams?before=${next}`} className={`${buttonVariants({ variant: 'outline' })} mt-4`}>
                    Trang sau
                </Link>
            )}
        </TeacherLayout>
    );
}
