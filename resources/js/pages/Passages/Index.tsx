import { Link, router } from '@inertiajs/react';

import NavLink from '../../components/NavLink';
import Page from '../../components/Page';
import RowMenu from '../../components/RowMenu';
import { empty, list, meta, primaryButton, row } from '../../components/styles';
import type { Network, Paginated, PassageStatus } from '../../types';

interface Passage {
    id: number;
    network: Network;
    stopName: string;
    routeShortName: string;
    operatingOn: string;
    scheduledTime: string | null;
    status: PassageStatus;
    passedTime: string | null;
}

export default function Index({ passages }: { passages: Paginated<Passage> }) {
    const destroy = (passage: Passage) => {
        if (window.confirm(`Apagar o registro da linha ${passage.routeShortName}?`)) {
            router.delete(`/passages/${passage.id}`);
        }
    };

    return (
        <Page title="Passagens manuais">
            {passages.data.length === 0 ? (
                <p className={empty}>Nenhum registro manual.</p>
            ) : (
                <ol className={list}>
                    {passages.data.map((passage) => (
                        <li key={passage.id} className={`flex items-center ${row}`}>
                            <div className="flex min-h-16 min-w-0 flex-1 items-center gap-3 py-2 pl-4">
                                <span className="w-14 shrink-0 break-words text-lg font-bold">
                                    {passage.routeShortName}
                                </span>
                                <span className="min-w-0 flex-1">
                                    <span className="block truncate text-sm text-zinc-600">
                                        {passage.network === 'metropolitan' && (
                                            <span className="mr-1 rounded bg-zinc-100 px-1 text-xs text-zinc-500">
                                                metropolitana
                                            </span>
                                        )}
                                        {passage.stopName}
                                    </span>
                                    <span className={`block ${meta}`}>
                                        {passage.operatingOn}
                                        {passage.scheduledTime && ` · tabela ${passage.scheduledTime}`}
                                    </span>
                                </span>
                                <span className="flex shrink-0 items-center gap-1 text-sm">
                                    <i
                                        aria-hidden
                                        className={`size-2 rounded-full ${
                                            passage.status === 'passed' ? 'bg-emerald-500' : 'bg-red-400'
                                        }`}
                                    />
                                    {passage.status === 'passed'
                                        ? `Passou${passage.passedTime ? ` ${passage.passedTime}` : ''}`
                                        : 'Não passou'}
                                </span>
                            </div>
                            <RowMenu
                                label={`Ações da passagem da linha ${passage.routeShortName}`}
                                actions={[
                                    { label: 'Editar', href: `/passages/${passage.id}/edit` },
                                    { label: 'Apagar', onClick: () => destroy(passage), danger: true },
                                ]}
                            />
                        </li>
                    ))}
                </ol>
            )}

            {passages.last_page > 1 && (
                <nav className="flex items-center justify-between">
                    {passages.prev_page_url ? <NavLink href={passages.prev_page_url}>Anterior</NavLink> : <span />}
                    <span className="text-sm text-zinc-500">
                        {passages.current_page} de {passages.last_page}
                    </span>
                    {passages.next_page_url ? <NavLink href={passages.next_page_url}>Próxima</NavLink> : <span />}
                </nav>
            )}

            <Link href="/passages/create" className={primaryButton}>
                Lançar passagem
            </Link>
        </Page>
    );
}
