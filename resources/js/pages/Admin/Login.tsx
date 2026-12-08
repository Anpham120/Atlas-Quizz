import { Head, useForm } from '@inertiajs/react';
import { LogIn } from 'lucide-react';
import { type FormEvent } from 'react';
import { Button } from '../../components/ui/button';
import AtlasLayout from '../../layouts/atlas-layout';

const fieldClass = 'mt-2 min-h-11 w-full rounded-lg border-2 bg-white px-3 py-2.5 text-base';

export default function Login() {
    const form = useForm({ username: '', password: '' });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/admin/login', { onFinish: () => form.reset('password') });
    }

    return (
        <AtlasLayout>
            <Head title="Đăng nhập quản trị · Atlas Quizz" />
            <section className="mx-auto max-w-md rounded-xl border-2 bg-white p-6 shadow-atlas sm:p-8">
                <h1 className="text-3xl font-bold tracking-tight">Đăng nhập quản trị</h1>
                <form onSubmit={submit} className="mt-7 grid gap-5">
                    <div>
                        <label htmlFor="username" className="font-semibold">
                            Tên đăng nhập
                        </label>
                        <input
                            id="username"
                            name="username"
                            className={fieldClass}
                            autoComplete="username"
                            value={form.data.username}
                            onChange={(event) => form.setData('username', event.target.value)}
                            maxLength={120}
                            required
                            aria-invalid={Boolean(form.errors.username)}
                            aria-describedby={form.errors.username ? 'username-error' : undefined}
                        />
                        {form.errors.username && (
                            <p id="username-error" role="alert" className="mt-2 text-sm text-atlas-error">
                                {form.errors.username}
                            </p>
                        )}
                    </div>
                    <div>
                        <label htmlFor="password" className="font-semibold">
                            Mật khẩu
                        </label>
                        <input
                            id="password"
                            name="password"
                            type="password"
                            className={fieldClass}
                            autoComplete="current-password"
                            value={form.data.password}
                            onChange={(event) => form.setData('password', event.target.value)}
                            required
                            aria-invalid={Boolean(form.errors.password)}
                            aria-describedby={form.errors.password ? 'password-error' : undefined}
                        />
                        {form.errors.password && (
                            <p id="password-error" role="alert" className="mt-2 text-sm text-atlas-error">
                                {form.errors.password}
                            </p>
                        )}
                    </div>
                    <Button type="submit" disabled={form.processing} className="mt-1">
                        <LogIn size={18} aria-hidden="true" />
                        {form.processing ? 'Đang đăng nhập…' : 'Đăng nhập'}
                    </Button>
                </form>
            </section>
        </AtlasLayout>
    );
}
