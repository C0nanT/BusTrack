import { Head, router } from '@inertiajs/react';
import { lazy, Suspense, useEffect, useState } from 'react';

import type { WeekRoute } from '../../components/delays/WeeklyChart';
import LiveReliability, { type LiveReliabilityData } from '../../components/delays/LiveReliability';
import SlotsTable, { type Slot } from '../../components/delays/SlotsTable';
import NavLink from '../../components/NavLink';

const WeeklyChart = lazy(() => import('../../components/delays/WeeklyChart'));

interface RouteSummary {
    route: string;
    tripsWithDelay: number;
    meanMinutes: number | null;
    medianMinutes: number | null;
    earlyPercent: number | null;
    onTimePercent: number | null;
    latePercent: number | null;
    fewData: boolean;
    notPassed: number;
    noData: number;
    withoutTimetable: number;
}

interface Filters {
    stop: number | null;
    route: string | null;
    from: string;
    to: string;
}

interface Props {
    stops: { id: number; name: string }[];
    routes: string[];
    filters: Filters;
    summary: RouteSummary[];
    weekly: WeekRoute[];
    liveReliability: LiveReliabilityData;
    slots: Slot[];
}

const fieldClass = 'min-h-11 w-full min-w-0 rounded border border-zinc-300 bg-white px-3 text-base';

const minutesFormat = new Intl.NumberFormat('pt-BR', {
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
    signDisplay: 'exceptZero',
});

function minutes(value: number | null) {
    return value === null ? '-' : minutesFormat.format(value);
}

const percentFormat = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 0 });

function percent(value: number | null) {
    return value === null ? '-' : `${percentFormat.format(value)}%`;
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
                from: next.from || undefined,
                to: next.to || undefined,
            },
            { preserveState: true, replace: true },
        );
    }

    return (
        <>
            <Head title="Atrasos" />
            <main className="mx-auto flex min-h-screen w-full max-w-3xl flex-col gap-4 bg-zinc-50 px-4 py-6 text-zinc-900">
                <header className="flex items-baseline justify-between">
                    <h1 className="text-xl font-semibold">Atrasos</h1>
                    <NavLink href="/">Chegadas</NavLink>
                </header>

                <form
                    className="flex flex-col gap-3 rounded-lg bg-white p-3 shadow-sm"
                    onSubmit={(e) => e.preventDefault()}
                >
                    <label className="flex flex-col gap-1 text-sm">
                        Ponto
                        <select
                            value={filters.stop ?? ''}
                            onChange={(e) => filter({ stop: e.target.value ? Number(e.target.value) : null })}
                            className={fieldClass}
                        >
                            {stops.map((stop) => (
                                <option key={stop.id} value={stop.id}>
                                    {stop.name}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex flex-col gap-1 text-sm">
                        Linha
                        <select
                            value={filters.route ?? ''}
                            onChange={(e) => filter({ route: e.target.value || null })}
                            className={fieldClass}
                        >
                            <option value="">Todas</option>
                            {routes.map((route) => (
                                <option key={route} value={route}>
                                    {route}
                                </option>
                            ))}
                        </select>
                    </label>
                    <div className="grid grid-cols-2 gap-3">
                        <label className="flex min-w-0 flex-col gap-1 text-sm">
                            De
                            <input
                                type="date"
                                value={filters.from}
                                onChange={(e) => filter({ from: e.target.value })}
                                className={fieldClass}
                            />
                        </label>
                        <label className="flex min-w-0 flex-col gap-1 text-sm">
                            Até
                            <input
                                type="date"
                                value={filters.to}
                                onChange={(e) => filter({ to: e.target.value })}
                                className={fieldClass}
                            />
                        </label>
                    </div>
                </form>

                {summary.length === 0 ? (
                    <p className="rounded-lg bg-white p-4 text-sm text-zinc-500 shadow-sm">
                        Nenhuma passagem registrada neste período.
                    </p>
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
            </main>
        </>
    );
}

function SummaryTable({ summary }: { summary: RouteSummary[] }) {
    return (
        <div className="overflow-x-auto rounded-lg bg-white shadow-sm">
            <table className="w-full min-w-max text-sm">
                <caption className="sr-only">Atraso por linha, em minutos</caption>
                <thead>
                    <tr className="border-b border-zinc-200 text-left text-zinc-500">
                        <th className="px-3 py-2 font-medium">Linha</th>
                        <th className="px-3 py-2 text-right font-medium">Viagens</th>
                        <th className="px-3 py-2 text-right font-medium">Média</th>
                        <th className="px-3 py-2 text-right font-medium">Mediana</th>
                        <th className="px-3 py-2 text-right font-medium">Adiant.</th>
                        <th className="px-3 py-2 text-right font-medium">No horário</th>
                        <th className="px-3 py-2 text-right font-medium">Atras.</th>
                        <th className="px-3 py-2 text-right font-medium">Não passou</th>
                        <th className="px-3 py-2 text-right font-medium">Sem dados</th>
                        <th className="px-3 py-2 text-right font-medium">Sem tabela</th>
                    </tr>
                </thead>
                <tbody>
                    {summary.map((row) => (
                        <tr key={row.route} className="border-b border-zinc-100 last:border-0">
                            <th className="px-3 py-2 text-left font-semibold">{row.route}</th>
                            <td className="px-3 py-2 text-right tabular-nums">
                                {row.tripsWithDelay}
                                {row.fewData && (
                                    <span className="ml-1 rounded bg-amber-100 px-1 text-xs text-amber-800">
                                        poucos dados
                                    </span>
                                )}
                            </td>
                            <td className="px-3 py-2 text-right tabular-nums">{minutes(row.meanMinutes)}</td>
                            <td className="px-3 py-2 text-right tabular-nums">{minutes(row.medianMinutes)}</td>
                            <td className="px-3 py-2 text-right tabular-nums">{percent(row.earlyPercent)}</td>
                            <td className="px-3 py-2 text-right tabular-nums">{percent(row.onTimePercent)}</td>
                            <td className="px-3 py-2 text-right tabular-nums">{percent(row.latePercent)}</td>
                            <td className="px-3 py-2 text-right tabular-nums">{row.notPassed}</td>
                            <td className="px-3 py-2 text-right tabular-nums">{row.noData}</td>
                            <td className="px-3 py-2 text-right tabular-nums">{row.withoutTimetable}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
