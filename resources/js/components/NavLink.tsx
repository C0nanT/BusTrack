import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function NavLink({ href, children }: { href: string; children: ReactNode }) {
    return (
        <Link
            href={href}
            className="inline-flex min-h-11 items-center rounded-lg px-2 text-sm text-emerald-700 underline hover:bg-emerald-50"
        >
            {children}
        </Link>
    );
}
