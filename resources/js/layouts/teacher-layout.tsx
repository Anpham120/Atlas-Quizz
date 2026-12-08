import { Link } from '@inertiajs/react';
import { type ReactNode } from 'react';
import AtlasLayout from './atlas-layout';

const links = [
    ['/admin', 'Tổng quan'],
    ['/admin/questions', 'Ngân hàng câu hỏi'],
    ['/admin/import', 'Nhập TXT'],
    ['/admin/review', 'Chờ duyệt'],
    ['/admin/exams', 'Đề thi'],
    ['/admin/connect', 'Atlas Connect'],
] as const;

export default function TeacherLayout({
    active,
    children,
    action,
}: {
    active: (typeof links)[number][0];
    children: ReactNode;
    action?: ReactNode;
}) {
    return (
        <AtlasLayout action={action}>
            <nav className="mb-7 flex flex-wrap gap-x-4 gap-y-1 border-b-2" aria-label="Quản trị">
                {links.map(([href, label]) => (
                    <Link
                        key={href}
                        href={href}
                        aria-current={href === active ? 'page' : undefined}
                        className="flex min-h-11 items-center px-2 font-semibold aria-[current=page]:bg-atlas-accent"
                    >
                        {label}
                    </Link>
                ))}
            </nav>
            {children}
        </AtlasLayout>
    );
}
