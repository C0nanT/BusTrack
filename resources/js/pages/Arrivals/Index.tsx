import { router, usePoll } from '@inertiajs/react';
import { lazy, Suspense, useEffect, useState } from 'react';

import NetworkBadge from '../../components/NetworkBadge';
import Page from '../../components/Page';
import RowMenu from '../../components/RowMenu';
import { routeLabel } from '../../components/delays/routes';
import { empty, list, meta, notice, row } from '../../components/styles';
import { busColors, tripKey, type DepartureStatus, type Network, type TripMap } from '../../types';

const LiveMap = lazy(() => import('../../components/TripMap'));

interface Arrival {
    network: Network;
    tripFeedId: string;
    routeShortName: string;
    routeLongName: string;
    expectedAt: string;
    minutes: number;
    status: DepartureStatus;
}

interface HiddenLine {
    id: number;
    network: Network;
    routeShortName: string;
}

interface StopArrivals {
    id: number;
    code: string;
    name: string;
    destination: string;
    arrivals: Arrival[];
    hiddenRoutes: HiddenLine[];
    sourceFailures: { network: Network; lastSuccessAt: string | null }[];
    updatedAt: string | null;
}

interface Props {
    stops: StopArrivals[];
    map: TripMap | null;
}

const statuses: Record<DepartureStatus, { label: string; notice: string; dot: string }> = {
    live: { label: 'ao vivo', notice: 'posição do ônibus indisponível', dot: 'bg-emerald-500' },
    assigned: { label: 'ônibus definido', notice: 'ônibus ainda não iniciou esta viagem', dot: 'bg-sky-400' },
    scheduled: { label: 'horário de tabela', notice: 'sem posição: horário de tabela', dot: 'bg-zinc-300' },
};

const clock = new Intl.DateTimeFormat('pt-BR', { timeZone: 'America/Sao_Paulo', hour: '2-digit', minute: '2-digit' });

export default function Index({ stops, map }: Props) {
    const selected = map ? tripKey(map.network, map.tripFeedId) : undefined;
    const tripParams = map ? { trip: map.tripFeedId, network: map.network } : {};
    const colors = busColors(map?.buses ?? []);
    const [refreshing, setRefreshing] = useState(false);

    usePoll(30_000, { only: ['stops', 'map'], data: tripParams }, { keepAlive: true });

    const refresh = () =>
        router.reload({
            only: ['stops', 'map'],
            data: tripParams,
            headers: { 'X-Fresh': '1' },
            onStart: () => setRefreshing(true),
            onFinish: () => setRefreshing(false),
        });

    const select = (network: Network, tripFeedId: string) => {
        if (tripKey(network, tripFeedId) !== selected) {
            router.reload({ only: ['map'], data: { trip: tripFeedId, network } });
        }
    };

    return (
        <Page
            title="Chegadas"
            aside={
                <button
                    type="button"
                    onClick={refresh}
                    disabled={refreshing}
                    aria-label="Atualizar"
                    className="flex size-11 items-center justify-center rounded-full border border-zinc-300 text-zinc-600"
                >
                    <svg
                        aria-hidden
                        viewBox="0 0 24 24"
                        className={`size-5 fill-none stroke-current ${refreshing ? 'animate-spin' : ''}`}
                        strokeWidth={2}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                    >
                        <path d="M20 12a8 8 0 1 1-2.34-5.66M20 4v5h-5" />
                    </svg>
                </button>
            }
        >
            <div className="flex flex-col gap-6">
                {map && <MapPanel map={map} />}

                {stops.map((stop) => (
                    <StopBoard key={stop.id} stop={stop} selected={selected} colors={colors} onSelect={select} />
                ))}
            </div>
        </Page>
    );
}

function MapPanel({ map }: { map: TripMap }) {
    const [mounted, setMounted] = useState(false);

    // Leaflet needs `window`, so the map renders on the client only.
    useEffect(() => setMounted(true), []);

    if (map.failed) {
        return (
            <p role="alert" className={notice}>
                Não foi possível carregar o mapa desta viagem.
            </p>
        );
    }

    return (
        <div className="flex flex-col gap-2">
            <div className="isolate aspect-square overflow-hidden rounded-xl bg-zinc-200 shadow-sm">
                {mounted && (
                    <Suspense fallback={null}>
                        <LiveMap map={map} />
                    </Suspense>
                )}
            </div>
            {map.bus === null && <p className="text-sm text-zinc-500">{statuses[map.status].notice}</p>}
        </div>
    );
}

function StopBoard({
    stop,
    selected,
    colors,
    onSelect,
}: {
    stop: StopArrivals;
    selected: string | undefined;
    colors: Record<string, string>;
    onSelect: (network: Network, tripFeedId: string) => void;
}) {
    const hide = (network: Network, routeShortName: string) =>
        router.post(
            `/stops/${stop.id}/hidden-routes`,
            { network, route_short_name: routeShortName },
            { preserveScroll: true },
        );

    const show = (hiddenRouteId: number) =>
        router.delete(`/stops/${stop.id}/hidden-routes/${hiddenRouteId}`, { preserveScroll: true });

    const passed = (network: Network, tripFeedId: string) =>
        router.post(`/stops/${stop.id}/passages`, { trip_feed_id: tripFeedId, network }, { preserveScroll: true });

    return (
        <section className="flex flex-col gap-2">
            <div className="flex items-baseline justify-between gap-3">
                <h2 className="truncate font-medium">{stop.name}</h2>
                <span className={`shrink-0 ${meta}`}>
                    #{stop.code} · sentido {stop.destination}
                    {stop.updatedAt && <UpdatedAgo updatedAt={stop.updatedAt} />}
                </span>
            </div>

            {stop.sourceFailures.map((failure) => (
                <p key={failure.network} role="alert" className={notice}>
                    {failure.network === 'sim' ? 'SIM' : 'Metropolitanas'} sem dados
                    {failure.lastSuccessAt && ` desde ${failure.lastSuccessAt.replace(':', 'h')}`}
                </p>
            ))}

            {stop.arrivals.length === 0 ? (
                <p className={empty}>Nenhum ônibus previsto.</p>
            ) : (
                <ol className={list}>
                    {stop.arrivals.map((arrival, index) => (
                        <ArrivalRow
                            key={tripKey(arrival.network, arrival.tripFeedId)}
                            arrival={arrival}
                            next={index === 0}
                            selected={tripKey(arrival.network, arrival.tripFeedId) === selected}
                            busColor={colors[tripKey(arrival.network, arrival.tripFeedId)]}
                            onSelect={() => onSelect(arrival.network, arrival.tripFeedId)}
                            onHide={() => hide(arrival.network, arrival.routeShortName)}
                            onPassed={() => passed(arrival.network, arrival.tripFeedId)}
                        />
                    ))}
                </ol>
            )}

            {stop.hiddenRoutes.length > 0 && (
                <div className={`flex flex-wrap items-center gap-1 ${meta}`}>
                    Escondidas:
                    {stop.hiddenRoutes.map((route) => (
                        <button
                            key={route.id}
                            type="button"
                            onClick={() => show(route.id)}
                            aria-label={`Mostrar ${routeLabel({ route: route.routeShortName, network: route.network })}`}
                            className="min-h-9 rounded-full border border-zinc-200 bg-white px-3 text-sm text-zinc-600 hover:border-zinc-400"
                        >
                            {route.network === 'metropolitan' && <NetworkBadge className="mr-1" />}
                            {route.routeShortName} ↺
                        </button>
                    ))}
                </div>
            )}
        </section>
    );
}

function ArrivalRow({
    arrival,
    next,
    selected,
    busColor,
    onSelect,
    onHide,
    onPassed,
}: {
    arrival: Arrival;
    next: boolean;
    selected: boolean;
    /** Color of the arrival's bus on the map, when it is there. */
    busColor: string | undefined;
    onSelect: () => void;
    onHide: () => void;
    onPassed: () => void;
}) {
    const status = statuses[arrival.status];

    return (
        <li
            className={`flex items-center border-l-4 ${row} ${next ? 'border-l-emerald-500' : 'border-l-transparent'} ${
                selected ? 'bg-sky-50' : ''
            }`}
        >
            <button
                type="button"
                onClick={onSelect}
                aria-pressed={selected}
                className="flex min-h-16 min-w-0 flex-1 items-center gap-3 py-2 pl-3 text-left"
            >
                <span className={`w-14 shrink-0 break-words font-bold ${next ? 'text-2xl' : 'text-lg'}`}>
                    {arrival.routeShortName}
                </span>
                <span className="min-w-0 flex-1">
                    <span className="block truncate text-sm text-zinc-600">
                        {arrival.network === 'metropolitan' && <NetworkBadge className="mr-1" />}
                        {arrival.routeLongName}
                    </span>
                    <span className="flex items-center gap-1 text-xs text-zinc-500">
                        <i
                            aria-hidden
                            className={`shrink-0 rounded-full ${busColor ? 'size-3' : `size-2 ${status.dot}`}`}
                            style={busColor ? { backgroundColor: busColor } : undefined}
                        />
                        {status.label} · {clock.format(new Date(arrival.expectedAt))}
                    </span>
                </span>
                <span
                    className={`shrink-0 text-right font-bold tabular-nums ${next ? 'text-3xl text-emerald-700' : 'text-xl'}`}
                >
                    {arrival.minutes <= 0 ? (
                        'agora'
                    ) : (
                        <>
                            {arrival.minutes}
                            <span className="text-sm font-medium"> min</span>
                        </>
                    )}
                </span>
            </button>
            <RowMenu
                label={`Ações da linha ${arrival.routeShortName}`}
                actions={[
                    { label: 'Passou agora', onClick: onPassed },
                    { label: `Esconder linha ${arrival.routeShortName}`, onClick: onHide },
                ]}
            />
        </li>
    );
}

function UpdatedAgo({ updatedAt }: { updatedAt: string }) {
    const [now, setNow] = useState<number | null>(null);

    useEffect(() => {
        setNow(Date.now());
        const timer = setInterval(() => setNow(Date.now()), 1_000);

        return () => clearInterval(timer);
    }, []);

    if (now === null) {
        return null;
    }

    const seconds = Math.max(0, Math.round((now - Date.parse(updatedAt)) / 1_000));

    return <> · há {seconds} s</>;
}
