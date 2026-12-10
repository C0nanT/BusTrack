import { router } from '@inertiajs/react';
import { lazy, Suspense, useEffect, useState } from 'react';

import type { WeekRoute } from '../../components/delays/WeeklyChart';
import { FiguresCells, FiguresHeaders, type Figures } from '../../components/delays/Figures';
import LiveReliability, { type LiveReliabilityData } from '../../components/delays/LiveReliability';
import SlotsTable, { type Slot } from '../../components/delays/SlotsTable';
import { tableScroll, usePages } from '../../components/usePages';
import { DateInput } from '../../components/fields';
import Page from '../../components/Page';
import type { Network } from '../../types';
import { card, empty, select, label } from '../../components/styles';
import { routeKey, type RouteOption } from '../../components/delays/routes';

const WeeklyChart = lazy(() => import('../../components/delays/WeeklyChart'));

type RouteSummary = Figures & {
    route: string;
    network: Network;
    withoutTimetable: number;
};

interface Filters {
    stop: number | null;
    route: string | null;
    network: Network;
    from: string;
    to: string;
}

interface Props {
    stops: { id: number; name: string }[];
    routes: RouteOption[];
    filters: Filters;
    summary: RouteSummary[];
    weekly: WeekRoute[];
    liveReliability: LiveReliabilityData;
    slots: Slot[];
}

export default function Index({ stops, routes, filters, summary, liveReliability, slots, weekly }: Props) {
    const [mounted, setMounted] = useState(false);
    useEffect(() => setMounted(true), []);

    function filter(changes: Partial<Filters>) {
        const next = { ...filters, ...changes };

        router.get(
            '/delays',
            {
                stop: next.stop || undefined,
                route: next.route || undefined,
                network: next.route ? next.network : undefined,
                from: next.from || undefined,
                to: next.to || undefined,
            },
            { preserveState: true, replace: true },
        );
    }

    return (
        <Page title="Atrasos">
            <div className={`flex flex-col gap-3 p-3 ${card}`}>
                <label className={label}>
                    Ponto
                    <select
                        value={filters.stop ?? ''}
                        onChange={(e) => filter({ stop: e.target.value ? Number(e.target.value) : null })}
                        className={select}
                    >
                        {stops.map((stop) => (
                            <option key={stop.id} value={stop.id}>
                                {stop.name}
                            </option>
                        ))}
                    </select>
                </label>
                <label className={label}>
                    Linha
                    <select
                        value={filters.route ? routeKey({ route: filters.route, network: filters.network }) : ''}
                        onChange={(e) => {
                            const chosen = routes.find((option) => routeKey(option) === e.target.value);
                            filter({ route: chosen?.route ?? null, network: chosen?.network ?? 'sim' });
                        }}
                        className={select}
                    >
                        <option value="">Todas</option>
                        {routes.map((option) => (
                            <option key={routeKey(option)} value={routeKey(option)}>
                                {option.route}
                                {option.network === 'metropolitan' && ' (metropolitana)'}
                            </option>
                        ))}
                    </select>
                </label>
                <div className="grid grid-cols-2 gap-3">
                    <label className={label}>
                        De
                        <DateInput value={filters.from} onChange={(from) => filter({ from })} />
                    </label>
                    <label className={label}>
                        Até
                        <DateInput value={filters.to} onChange={(to) => filter({ to })} />
                    </label>
                </div>
            </div>

            {summary.length === 0 ? (
                <p className={empty}>Nenhuma passagem registrada neste período.</p>
            ) : (
                <SummaryTable summary={summary} />
            )}
            {slots.length > 0 && <SlotsTable slots={slots} />}
            {mounted && weekly.length > 0 && (
                <Suspense fallback={null}>
                    <WeeklyChart weekly={weekly} routes={routes} />
                </Suspense>
            )}

            <LiveReliability reliability={liveReliability} />
        </Page>
    );
}

function SummaryTable({ summary }: { summary: RouteSummary[] }) {
    const { shown, pager } = usePages(summary);

    return (
        <div className="flex flex-col gap-2">
            <div className={`${tableScroll} ${card}`}>
                <table className="w-full min-w-max text-sm">
                    <caption className="sr-only">Atraso por linha, em minutos</caption>
                    <thead>
                        <tr className="border-b border-zinc-200 text-left text-zinc-500">
                            <th className="px-3 py-2 font-medium">Linha</th>
                            <FiguresHeaders />
                            <th className="px-3 py-2 text-right font-medium">Sem tabela</th>
                        </tr>
                    </thead>
                    <tbody>
                        {shown.map((row) => (
                            <tr key={routeKey(row)} className="border-b border-zinc-100 last:border-0">
                                <th className="px-3 py-2 text-left font-semibold">
                                    {row.route}
                                    {row.network === 'metropolitan' && (
                                        <span className="ml-1 rounded bg-zinc-100 px-1 text-xs font-normal text-zinc-500">
                                            metropolitana
                                        </span>
                                    )}
                                </th>
                                <FiguresCells figures={row} />
                                <td className="px-3 py-2 text-right tabular-nums">{row.withoutTimetable}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
            {pager}
        </div>
    );
}
