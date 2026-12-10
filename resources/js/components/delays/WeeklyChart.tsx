import { Bar, BarChart, CartesianGrid, ReferenceLine, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts';

import type { Network } from '../../types';
import { tableScroll, usePages } from '../usePages';
import { minutes } from './format';
import { routeKey, routeLabel, type RouteOption } from './routes';

export interface WeekRoute {
    weekStart: string;
    route: string;
    network: Network;
    medianMinutes: number;
    trips: number;
}

// Categorical slots 1-8 in fixed order; a route keeps its colour whatever the filters hide.
const SERIES = ['#257de0', '#f47230', '#00b894', '#f2a600', '#ee7fac', '#008a17', '#6a4ce2', '#ec4647'];
const INK = '#191919';
const MUTED = '#666666';
const GRID = '#e4e4e7';

function weekLabel(weekStart: string) {
    const [, month, day] = weekStart.split('-');

    return `${day}/${month}`;
}

export default function WeeklyChart({ weekly, routes }: { weekly: WeekRoute[]; routes: RouteOption[] }) {
    const { shown: weeklyPage, pager: weeklyPager } = usePages(weekly);
    const shown = routes.filter((option) => weekly.some((entry) => routeKey(entry) === routeKey(option)));
    const colorOf = (option: RouteOption) =>
        SERIES[routes.findIndex((candidate) => routeKey(candidate) === routeKey(option)) % SERIES.length];
    const weeks = [...new Set(weekly.map((entry) => entry.weekStart))];
    const rows = weeks.map((weekStart) => {
        const row: Record<string, number | string> = { weekStart };
        for (const entry of weekly) {
            if (entry.weekStart === weekStart) {
                row[routeKey(entry)] = entry.medianMinutes;
            }
        }

        return row;
    });

    return (
        <section className="flex flex-col gap-3 rounded-xl bg-white p-3 shadow-sm">
            <h2 className="text-sm font-semibold">Atraso mediano por semana (min)</h2>

            {shown.length > 1 && (
                <ul className="flex flex-wrap gap-x-4 gap-y-1 text-sm" style={{ color: INK }}>
                    {shown.map((route) => (
                        <li key={routeKey(route)} className="flex items-center gap-1.5">
                            <span
                                aria-hidden
                                className="inline-block size-3 rounded-sm"
                                style={{ backgroundColor: colorOf(route) }}
                            />
                            {routeLabel(route)}
                        </li>
                    ))}
                </ul>
            )}

            <div className="h-64 w-full" role="img" aria-label="Gráfico de barras do atraso mediano por semana">
                <ResponsiveContainer width="100%" height="100%">
                    <BarChart data={rows} margin={{ top: 8, right: 8, bottom: 0, left: 0 }} barGap={2}>
                        <CartesianGrid vertical={false} stroke={GRID} />
                        <XAxis
                            dataKey="weekStart"
                            tickFormatter={weekLabel}
                            tick={{ fill: MUTED, fontSize: 12 }}
                            tickLine={false}
                            axisLine={{ stroke: GRID }}
                        />
                        <YAxis
                            width={36}
                            tick={{ fill: MUTED, fontSize: 12 }}
                            tickLine={false}
                            axisLine={false}
                            allowDecimals={false}
                        />
                        <ReferenceLine y={0} stroke={MUTED} />
                        <Tooltip
                            cursor={{ fill: '#f4f4f5' }}
                            labelFormatter={(weekStart) => `Semana de ${weekLabel(weekStart as string)}`}
                            formatter={(value, key) => {
                                const option = routes.find((candidate) => routeKey(candidate) === key);

                                return [`${minutes(Number(value))} min`, option ? routeLabel(option) : String(key)];
                            }}
                            contentStyle={{ fontSize: 14, color: INK }}
                        />
                        {shown.map((route) => (
                            <Bar
                                key={routeKey(route)}
                                dataKey={routeKey(route)}
                                fill={colorOf(route)}
                                maxBarSize={28}
                                radius={[4, 4, 0, 0]}
                                isAnimationActive={false}
                            />
                        ))}
                    </BarChart>
                </ResponsiveContainer>
            </div>

            <details className="text-sm">
                <summary className="min-h-11 rounded-lg px-2 py-2 text-zinc-600 hover:bg-zinc-100">
                    Ver como tabela
                </summary>
                <div className={tableScroll}>
                    <table className="w-full min-w-max">
                        <caption className="sr-only">Atraso mediano por semana e linha, em minutos</caption>
                        <thead>
                            <tr className="border-b border-zinc-200 text-left text-zinc-500">
                                <th className="px-3 py-2 font-medium">Semana de</th>
                                <th className="px-3 py-2 font-medium">Linha</th>
                                <th className="px-3 py-2 text-right font-medium">Mediana</th>
                                <th className="px-3 py-2 text-right font-medium">Viagens</th>
                            </tr>
                        </thead>
                        <tbody>
                            {weeklyPage.map((entry) => (
                                <tr
                                    key={entry.weekStart + routeKey(entry)}
                                    className="border-b border-zinc-100 last:border-0"
                                >
                                    <td className="px-3 py-2">{weekLabel(entry.weekStart)}</td>
                                    <td className="px-3 py-2">{routeLabel(entry)}</td>
                                    <td className="px-3 py-2 text-right tabular-nums">
                                        {minutes(entry.medianMinutes)}
                                    </td>
                                    <td className="px-3 py-2 text-right tabular-nums">{entry.trips}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
                {weeklyPager}
            </details>
        </section>
    );
}
