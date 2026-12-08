import { Link, usePage } from '@inertiajs/react';

// Icons are 24x24 stroke paths.
const TABS = [
    {
        href: '/',
        label: 'Chegadas',
        icon: 'M6 4h12a1 1 0 0 1 1 1v12H5V5a1 1 0 0 1 1-1ZM5 11h14M8 14h.01M16 14h.01M7 17v3M17 17v3',
    },
    { href: '/delays', label: 'Atrasos', icon: 'M5 20v-7M12 20V4M19 20v-11' },
    { href: '/passages', label: 'Passagens', icon: 'M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01' },
    {
        href: '/stops',
        label: 'Pontos',
        icon: 'M12 21s7-6 7-11a7 7 0 0 0-14 0c0 5 7 11 7 11ZM12 12.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z',
    },
    { href: '/source-requests', label: 'Consultas', icon: 'M3 12h4l3-8 4 16 3-8h4' },
];

export default function TabBar() {
    const path = usePage().url.split('?')[0];

    return (
        <nav aria-label="Menu principal" className="fixed inset-x-0 bottom-0 z-10">
            <ul className="mx-auto grid max-w-md grid-cols-5 border-t border-zinc-200 bg-white pb-[env(safe-area-inset-bottom)]">
                {TABS.map((tab) => {
                    const active = tab.href === '/' ? path === '/' : path.startsWith(tab.href);

                    return (
                        <li key={tab.href}>
                            <Link
                                href={tab.href}
                                aria-current={active ? 'page' : undefined}
                                className={`flex h-16 flex-col items-center justify-center gap-1 text-[11px] ${
                                    active ? 'font-semibold text-emerald-700' : 'text-zinc-500'
                                }`}
                            >
                                <svg
                                    aria-hidden
                                    viewBox="0 0 24 24"
                                    className="size-6 fill-none stroke-current"
                                    strokeWidth={active ? 2.25 : 1.75}
                                    strokeLinecap="round"
                                    strokeLinejoin="round"
                                >
                                    <path d={tab.icon} />
                                </svg>
                                {tab.label}
                            </Link>
                        </li>
                    );
                })}
            </ul>
        </nav>
    );
}
