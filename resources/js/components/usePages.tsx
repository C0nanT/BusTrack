import { useEffect, useState } from 'react';

const PAGE_SIZE = 20;

/** Long tables scroll inside this box, under a header that stays in view. */
export const tableScroll = 'max-h-96 overflow-auto [&_thead_th]:sticky [&_thead_th]:top-0 [&_thead_th]:bg-white';

/** One page of `rows` and the controls to move between pages; no controls when everything fits on one. */
export function usePages<T>(rows: T[]) {
    const [page, setPage] = useState(0);
    const pages = Math.max(1, Math.ceil(rows.length / PAGE_SIZE));

    // New filters bring new rows: start again from their first page.
    useEffect(() => setPage(0), [rows]);

    const current = Math.min(page, pages - 1);
    const shown = rows.slice(current * PAGE_SIZE, (current + 1) * PAGE_SIZE);
    const pager = pages > 1 && <Pager page={current} pages={pages} onChange={setPage} />;

    return { shown, pager };
}

function Pager({ page, pages, onChange }: { page: number; pages: number; onChange: (page: number) => void }) {
    const button =
        'flex size-11 items-center justify-center rounded-full border border-zinc-300 text-zinc-600 hover:bg-zinc-100 disabled:opacity-40 disabled:hover:bg-transparent';

    return (
        <nav aria-label="Páginas" className="flex items-center justify-center gap-3 text-sm text-zinc-600">
            <button
                type="button"
                onClick={() => onChange(page - 1)}
                disabled={page === 0}
                aria-label="Página anterior"
                className={button}
            >
                ‹
            </button>
            <span className="tabular-nums">
                {page + 1} de {pages}
            </span>
            <button
                type="button"
                onClick={() => onChange(page + 1)}
                disabled={page === pages - 1}
                aria-label="Próxima página"
                className={button}
            >
                ›
            </button>
        </nav>
    );
}
