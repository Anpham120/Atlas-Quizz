import { Head, useForm } from '@inertiajs/react';
import { BookOpen, ClipboardCheck, Clock, LogOut, Users } from 'lucide-react';
import { Button } from '../../components/ui/button';
import TeacherLayout from '../../layouts/teacher-layout';

interface Props {
    username: string;
    overview: {
        questions: number;
        pending: number;
        published: number;
        active: number;
    };
}

export default function Overview({ username, overview }: Props) {
    const logout = useForm({});
    const metrics = [
        { label: 'Câu hỏi', value: overview.questions, icon: BookOpen, color: 'bg-atlas-secondary' },
        { label: 'Chờ duyệt', value: overview.pending, icon: Clock, color: 'bg-atlas-accent' },
        { label: 'Đề đã xuất bản', value: overview.published, icon: ClipboardCheck, color: 'bg-atlas-primary' },
        { label: 'Lượt đang làm', value: overview.active, icon: Users, color: 'bg-atlas-coral' },
    ];

    return (
        <TeacherLayout
            active="/admin"
            action={
                <Button variant="outline" disabled={logout.processing} onClick={() => logout.post('/admin/logout')}>
                    <LogOut size={17} aria-hidden="true" /> Đăng xuất
                </Button>
            }
        >
            <Head title="Tổng quan quản trị · Atlas Quizz" />
            <h1 className="text-3xl font-bold tracking-tight sm:text-4xl">Tổng quan quản trị</h1>
            <p className="mt-3 break-words">Xin chào, {username}.</p>
            <dl className="mt-7 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
                {metrics.map(({ label, value, icon: Icon, color }) => (
                    <div className="rounded-xl border-2 bg-white p-5" key={label}>
                        <span className={`mb-4 grid size-10 place-items-center rounded-lg border-2 ${color}`}>
                            <Icon size={20} aria-hidden="true" />
                        </span>
                        <dt className="text-sm font-semibold">{label}</dt>
                        <dd className="mt-1 text-3xl font-bold tabular-nums">{value.toLocaleString('vi-VN')}</dd>
                    </div>
                ))}
            </dl>
        </TeacherLayout>
    );
}
