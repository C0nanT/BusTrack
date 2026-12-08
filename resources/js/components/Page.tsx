import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import TabBar from './TabBar';

export default function Page({ title, aside, children }: { title: string; aside?: ReactNode; children: ReactNode }) {
    return (
        <>
            <Head title={title} />
            <main className="mx-auto flex min-h-dvh w-full max-w-md flex-col gap-4 bg-zinc-50 px-4 pb-[calc(6rem+env(safe-area-inset-bottom))] pt-6 text-zinc-900">
                <header className="flex min-h-10 items-center justify-between gap-3">
                    <h1 className="text-xl font-semibold">{title}</h1>
                    {aside}
                </header>
                {children}
            </main>
            <TabBar />
        </>
    );
}
