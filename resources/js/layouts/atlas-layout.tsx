import { Link } from '@inertiajs/react';
import { Compass } from 'lucide-react';
import { type ReactNode } from 'react';

export default function AtlasLayout({ action, children }: { action?: ReactNode; children: ReactNode }) {
    return (
        <div className="min-h-screen">
            <a className="sr-only focus:not-sr-only focus:absolute focus:z-10 focus:bg-white focus:p-3" href="#main">
                Đến nội dung chính
            </a>
            <header className="border-b-2 border-atlas-ink bg-white">
                <div className="mx-auto flex min-h-18 max-w-6xl flex-wrap items-center justify-between gap-3 px-4 py-3 sm:px-8">
                    <Link
                        href="/"
                        className="inline-flex min-h-11 items-center gap-2.5 rounded-md text-lg font-semibold"
                    >
                        <span className="grid size-9 place-items-center rounded-[9px] border-2 bg-atlas-primary">
                            <Compass size={23} aria-hidden="true" />
                        </span>
                        Atlas Quizz
                    </Link>
                    {action}
                </div>
            </header>
            <main id="main" className="mx-auto max-w-6xl px-4 py-8 sm:px-8 sm:py-12">
                {children}
            </main>
        </div>
    );
}
