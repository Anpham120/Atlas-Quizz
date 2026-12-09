import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '../../components/ui/button';
import TeacherLayout from '../../layouts/teacher-layout';
import { teacherApi } from '../../lib/teacher-api';

interface Connection {
    id: number;
    label: string;
    active: boolean;
    allow_write: boolean;
    allow_submit: boolean;
    oauth: boolean;
}

export default function Connect({
    entries,
    enabled,
    endpoint,
    oauth,
}: {
    entries: Connection[];
    enabled: boolean;
    endpoint: string;
    oauth: boolean;
}) {
    const [label, setLabel] = useState('');
    const [write, setWrite] = useState(true);
    const [submit, setSubmit] = useState(true);
    const [subject, setSubject] = useState('');
    const [clientId, setClientId] = useState('');
    const [token, setToken] = useState('');
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');

    async function run(action: () => Promise<void>) {
        setBusy(true);
        setError('');
        try {
            await action();
        } catch (cause) {
            setError(cause instanceof Error ? cause.message : 'Yêu cầu thất bại.');
        } finally {
            setBusy(false);
        }
    }

    async function issue() {
        const result = await teacherApi<{ token?: string }>('connections', 'POST', {
            label,
            allow_write: write,
            allow_submit: submit,
            ...(oauth ? { oauth_subject: subject, oauth_client_id: clientId } : {}),
        });
        setToken(result.token ?? '');
        setLabel('');
        setSubject('');
        setClientId('');
        router.reload();
    }

    return (
        <TeacherLayout active="/admin/connect">
            <Head title="Atlas Connect · Atlas Quizz" />
            <h1 className="mb-4 text-3xl font-bold">Atlas Connect</h1>
            {enabled ? (
                <>
                    <p className="mb-3">
                        {oauth
                            ? 'Streamable HTTP qua OAuth. Cấp quyền cho cặp người dùng và client đã đăng ký ở máy chủ xác thực.'
                            : 'Chế độ thử cục bộ · Streamable HTTP · Token có hiệu lực 7 ngày.'}
                    </p>
                    <p className="mb-4 wrap-anywhere">
                        <code>{endpoint}</code>
                    </p>
                    {error && (
                        <p className="text-atlas-error" role="alert">
                            {error}
                        </p>
                    )}
                    <form
                        className="mb-4 grid max-w-md gap-3 rounded-lg border-2 bg-white p-4"
                        onSubmit={(event) => {
                            event.preventDefault();
                            void run(issue);
                        }}
                    >
                        <label htmlFor="connection-label">Tên kết nối</label>
                        <input
                            id="connection-label"
                            value={label}
                            maxLength={120}
                            required
                            onChange={(event) => setLabel(event.target.value)}
                            className="min-h-11 rounded-lg border-2 px-3"
                        />
                        {oauth && (
                            <>
                                <label htmlFor="connection-subject">Định danh người dùng ở máy chủ OAuth (sub)</label>
                                <input
                                    id="connection-subject"
                                    value={subject}
                                    maxLength={255}
                                    required
                                    onChange={(event) => setSubject(event.target.value)}
                                    className="min-h-11 rounded-lg border-2 px-3"
                                />
                                <label htmlFor="connection-client">Client ID</label>
                                <input
                                    id="connection-client"
                                    value={clientId}
                                    maxLength={255}
                                    required
                                    onChange={(event) => setClientId(event.target.value)}
                                    className="min-h-11 rounded-lg border-2 px-3"
                                />
                            </>
                        )}
                        <label>
                            <input
                                type="checkbox"
                                checked={write}
                                onChange={(event) => setWrite(event.target.checked)}
                            />{' '}
                            Cho phép tạo và nhập nháp
                        </label>
                        <label>
                            <input
                                type="checkbox"
                                checked={submit}
                                onChange={(event) => setSubmit(event.target.checked)}
                            />{' '}
                            Cho phép gửi duyệt
                        </label>
                        <Button disabled={busy || !label.trim()} type="submit">
                            {oauth ? 'Cấp quyền kết nối' : 'Tạo token'}
                        </Button>
                    </form>
                    {token && (
                        <div className="mb-4 max-w-xl space-y-2 rounded-lg border-2 bg-atlas-accent p-4">
                            <label htmlFor="mcp-token">Token cho client. Giá trị chỉ hiện sau khi tạo.</label>
                            <input
                                className="min-h-11 w-full rounded-lg border-2 bg-white p-2"
                                id="mcp-token"
                                value={token}
                                readOnly
                                onFocus={(event) => event.target.select()}
                            />
                            <Button variant="outline" onClick={() => setToken('')}>
                                Ẩn token
                            </Button>
                        </div>
                    )}
                    {entries.length ? (
                        <ul className="space-y-3">
                            {entries.map((entry) => (
                                <li
                                    key={entry.id}
                                    className="flex flex-wrap items-center justify-between gap-3 rounded-lg border-2 bg-white p-4"
                                >
                                    <div>
                                        <p className="font-semibold">
                                            {entry.label} · {entry.oauth ? 'OAuth' : 'Cục bộ'} ·{' '}
                                            {entry.active ? 'Có hiệu lực' : 'Hết hiệu lực'}
                                        </p>
                                        <p>
                                            Đọc nháp{entry.allow_write && ' · Ghi nháp'}
                                            {entry.allow_submit && ' · Gửi duyệt'}
                                        </p>
                                    </div>
                                    {entry.active && (
                                        <Button
                                            variant="outline"
                                            disabled={busy}
                                            onClick={() =>
                                                void run(async () => {
                                                    await teacherApi(`connections/${entry.id}`, 'DELETE');
                                                    setToken('');
                                                    router.reload();
                                                })
                                            }
                                        >
                                            Thu hồi
                                        </Button>
                                    )}
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p>Chưa có kết nối.</p>
                    )}
                </>
            ) : (
                <p>Atlas Connect đang tắt trên máy chủ này.</p>
            )}
        </TeacherLayout>
    );
}
