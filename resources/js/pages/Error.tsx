import { Head, Link } from '@inertiajs/react';
import { buttonVariants } from '../components/ui/button';
import AtlasLayout from '../layouts/atlas-layout';

const titles: Record<number, string> = {
    403: 'Bạn không có quyền truy cập',
    404: 'Không tìm thấy trang',
    419: 'Phiên làm việc đã hết hạn',
    429: 'Bạn đã gửi quá nhiều yêu cầu',
    503: 'Dịch vụ tạm thời chưa sẵn sàng',
};

export default function ErrorPage({ error }: { error: { status: number } }) {
    const title = titles[error.status] ?? 'Không thể tải trang';
    return (
        <AtlasLayout>
            <Head title={title} />
            <section className="max-w-xl rounded-xl border-2 bg-white p-6 sm:p-8">
                <h1 className="text-2xl font-bold">{title}</h1>
                <Link href="/" className={`${buttonVariants({ variant: 'outline' })} mt-5`}>
                    Về trang chủ
                </Link>
            </section>
        </AtlasLayout>
    );
}
