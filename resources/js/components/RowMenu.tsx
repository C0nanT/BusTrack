import { Link } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

export interface RowAction {
    label: string;
    href?: string;
    onClick?: () => void;
    danger?: boolean;
}

/** The "⋯" button at the end of a list row, holding the row's less frequent actions. */
export default function RowMenu({ actions, label = 'Ações' }: { actions: RowAction[]; label?: string }) {
    const [open, setOpen] = useState(false);
    const ref = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!open) {
            return;
        }

        const onPointer = (event: PointerEvent) => {
            if (!ref.current?.contains(event.target as Node)) {
                setOpen(false);
            }
        };
        const onKey = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                setOpen(false);
            }
        };
        document.addEventListener('pointerdown', onPointer);
        document.addEventListener('keydown', onKey);

        return () => {
            document.removeEventListener('pointerdown', onPointer);
            document.removeEventListener('keydown', onKey);
        };
    }, [open]);

    return (
        <div ref={ref} className="relative flex shrink-0 self-stretch">
            <button
                type="button"
                aria-label={label}
                aria-haspopup="menu"
                aria-expanded={open}
                onClick={() => setOpen(!open)}
                className="min-h-11 w-11 rounded-lg text-xl text-zinc-400 hover:bg-zinc-100 hover:text-zinc-700"
            >
                ⋯
            </button>
            {open && (
                <div
                    role="menu"
                    className="absolute right-1 top-full z-20 -mt-2 flex min-w-48 flex-col rounded-lg bg-white p-1 text-sm shadow-xl ring-1 ring-zinc-200"
                >
                    {actions.map((action) => {
                        const className = `flex min-h-11 items-center rounded px-4 text-left ${
                            action.danger ? 'text-red-600 hover:bg-red-50' : 'hover:bg-zinc-100'
                        }`;

                        return action.href ? (
                            <Link key={action.label} role="menuitem" href={action.href} className={className}>
                                {action.label}
                            </Link>
                        ) : (
                            <button
                                key={action.label}
                                type="button"
                                role="menuitem"
                                onClick={() => {
                                    setOpen(false);
                                    action.onClick?.();
                                }}
                                className={className}
                            >
                                {action.label}
                            </button>
                        );
                    })}
                </div>
            )}
        </div>
    );
}
