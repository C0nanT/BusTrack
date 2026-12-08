import { Link, router } from '@inertiajs/react';

import Page from '../../components/Page';
import RowMenu from '../../components/RowMenu';
import { empty, list, meta, primaryButton, row } from '../../components/styles';
import type { StopForm } from '../../types';

const clock = new Intl.DateTimeFormat('pt-BR', { timeZone: 'America/Sao_Paulo', hour: '2-digit', minute: '2-digit' });

/** Collection runs for a while after each visit to the arrivals page. */
function collection(collectingUntil: string | null) {
    return collectingUntil && Date.parse(collectingUntil) > Date.now()
        ? `Coletando atrasos até ${clock.format(new Date(collectingUntil))}`
        : 'Coleta parada · abra Chegadas para coletar por 30 min';
}

export default function Index({ stops }: { stops: StopForm[] }) {
    const destroy = (stop: StopForm) => {
        if (window.confirm(`Apagar o ponto ${stop.code}?`)) {
            router.delete(`/stops/${stop.id}`);
        }
    };

    return (
        <Page title="Pontos">
            {stops.length === 0 ? (
                <p className={empty}>Nenhum ponto cadastrado.</p>
            ) : (
                <ol className={list}>
                    {stops.map((stop) => (
                        <li key={stop.id} className={`flex items-center ${row}`}>
                            <div className="flex min-h-16 min-w-0 flex-1 flex-col justify-center gap-0.5 py-3 pl-4">
                                <div className="flex items-baseline justify-between gap-3">
                                    <h2 className="truncate font-medium">{stop.name}</h2>
                                    <span className={`shrink-0 ${meta}`}>#{stop.code}</span>
                                </div>
                                <p className="truncate text-sm text-zinc-600">
                                    sentido {stop.destination} · {stop.address}
                                </p>
                                <p className={meta} suppressHydrationWarning>
                                    {collection(stop.collectingUntil)}
                                </p>
                            </div>
                            <RowMenu
                                label={`Ações do ponto ${stop.code}`}
                                actions={[
                                    { label: 'Editar', href: `/stops/${stop.id}/edit` },
                                    { label: 'Apagar', onClick: () => destroy(stop), danger: true },
                                ]}
                            />
                        </li>
                    ))}
                </ol>
            )}

            <Link href="/stops/create" className={primaryButton}>
                Adicionar ponto
            </Link>
        </Page>
    );
}
