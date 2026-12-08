import { Head, router, usePoll } from '@inertiajs/react';
import { lazy, Suspense, useEffect, useState } from 'react';

import NavLink from '../../components/NavLink';
import type { DepartureStatus, TripMap } from '../../types';

const LiveMap = lazy(() => import('../../components/TripMap'));

interface Arrival {
    tripFeedId: string;
    routeShortName: string;
    routeLongName: string;
    expectedAt: string;
    minutes: number;
    status: DepartureStatus;
}

interface HiddenLine {
    id: number;
    routeShortName: string;
}

interface StopArrivals {
    id: number;
    code: string;
    name: string;
    destination: string;
    arrivals: Arrival[];
    hiddenRoutes: HiddenLine[];
    sourceFailure: { lastSuccessAt: string | null } | null;
    updatedAt: string | null;
}

interface Props {
    stops: StopArrivals[];
    map: TripMap | null;
}

export default function Index({ stops, map }: Props) {
    const selected = map?.tripFeedId;

    usePoll(30_000, { only: ['stops', 'map'], data: selected ? { trip: selected } : {} }, { keepAlive: true });

    const select = (tripFeedId: string) => {
        if (tripFeedId !== selected) {
            router.reload({ only: ['map'], data: { trip: tripFeedId } });
        }
    };

    return (
        <>
            <Head title="Chegadas" />
            <main className="mx-auto min-h-screen max-w-md bg-zinc-50 px-4 py-6 text-zinc-900 md:max-w-5xl">
                <div className="flex flex-col gap-6 md:grid md:grid-cols-[minmax(0,24rem)_minmax(0,1fr)] md:items-start">
                    <header className="md:col-span-2">
                        <h1 className="text-xl font-semibold">Chegadas</h1>
                    </header>

                    {map && (
                        <div className="sticky top-0 z-10 -mx-4 bg-zinc-50 px-4 py-2 md:top-4 md:order-2 md:mx-0 md:self-start md:p-0">
                            <MapPanel map={map} />
                        </div>
                    )}

                    <div className="flex flex-col gap-6 md:order-1">
                        {stops.map((stop) => (
                            <StopBoard key={stop.id} stop={stop} selected={selected} onSelect={select} />
                        ))}

                        <nav className="flex flex-wrap gap-x-2">
                            <NavLink href="/passages">Passagens manuais</NavLink>
                            <NavLink href="/source-requests">Consultas à fonte</NavLink>
                        </nav>
                    </div>
                </div>
            </main>
        </>
    );
}

const mapNotices: Record<DepartureStatus, string> = {
    live: 'posição do ônibus indisponível',
    assigned: 'ônibus ainda não iniciou esta viagem',
    scheduled: 'sem posição: horário de tabela',
};

const statusLabels: Record<DepartureStatus, string> = {
    live: 'ao vivo',
    assigned: 'ônibus definido',
    scheduled: 'horário de tabela',
};

function MapPanel({ map }: { map: TripMap }) {
    const [mounted, setMounted] = useState(false);

    // Leaflet needs `window`, so the map renders on the client only.
    useEffect(() => setMounted(true), []);

    if (map.failed) {
        return (
            <p role="alert" className="rounded-lg bg-amber-100 p-3 text-sm text-amber-900">
                Não foi possível carregar o mapa desta viagem.
            </p>
        );
    }

    return (
        <div className="flex flex-col gap-2">
            <div className="h-56 overflow-hidden rounded-lg bg-zinc-200 shadow-sm md:h-[28rem]">
                {mounted && (
                    <Suspense fallback={null}>
                        <LiveMap map={map} />
                    </Suspense>
                )}
            </div>
            {map.bus === null && <p className="text-sm text-zinc-500">{mapNotices[map.status]}</p>}
        </div>
    );
}

function StopBoard({
    stop,
    selected,
    onSelect,
}: {
    stop: StopArrivals;
    selected: string | undefined;
    onSelect: (tripFeedId: string) => void;
}) {
    const hide = (routeShortName: string) =>
        router.post(`/stops/${stop.id}/hidden-routes`, { route_short_name: routeShortName }, { preserveScroll: true });

    const show = (hiddenRouteId: number) =>
        router.delete(`/stops/${stop.id}/hidden-routes/${hiddenRouteId}`, { preserveScroll: true });

    const passed = (tripFeedId: string) =>
        router.post(`/stops/${stop.id}/passages`, { trip_feed_id: tripFeedId }, { preserveScroll: true });

    return (
        <section className="flex flex-col gap-3">
            <div>
                <h2 className="break-words font-medium">{stop.name}</h2>
                <p className="break-words text-sm text-zinc-500">
                    Ponto {stop.code} · sentido {stop.destination}
                </p>
                {stop.updatedAt && <UpdatedAgo updatedAt={stop.updatedAt} />}
            </div>

            {stop.sourceFailure && (
                <p role="alert" className="rounded-lg bg-amber-100 p-3 text-sm text-amber-900">
                    SIM sem dados{stop.sourceFailure.lastSuccessAt && ` desde ${stop.sourceFailure.lastSuccessAt}`}
                </p>
            )}

            {stop.arrivals.length === 0 ? (
                <p className="rounded-lg bg-white p-4 text-sm text-zinc-500 shadow-sm">Nenhum ônibus previsto.</p>
            ) : (
                <ol className="flex flex-col gap-2">
                    {stop.arrivals.map((arrival, index) => (
                        <li key={arrival.tripFeedId}>
                            <ArrivalCard
                                arrival={arrival}
                                highlighted={index === 0}
                                selected={arrival.tripFeedId === selected}
                                onSelect={() => onSelect(arrival.tripFeedId)}
                                onHide={() => hide(arrival.routeShortName)}
                                onPassed={() => passed(arrival.tripFeedId)}
                            />
                        </li>
                    ))}
                </ol>
            )}

            {stop.hiddenRoutes.length > 0 && (
                <details className="rounded-lg bg-white p-4 text-sm shadow-sm">
                    <summary className="flex min-h-11 cursor-pointer items-center text-zinc-500">
                        Linhas escondidas ({stop.hiddenRoutes.length})
                    </summary>
                    <ul className="mt-3 flex flex-col gap-2">
                        {stop.hiddenRoutes.map((route) => (
                            <li key={route.id} className="flex items-center justify-between gap-4">
                                <span className="font-medium">{route.routeShortName}</span>
                                <button
                                    type="button"
                                    onClick={() => show(route.id)}
                                    className="min-h-11 rounded-md border border-zinc-300 px-3 text-zinc-700 hover:bg-zinc-100"
                                >
                                    Mostrar
                                </button>
                            </li>
                        ))}
                    </ul>
                </details>
            )}
        </section>
    );
}

const tones = {
    highlighted: {
        card: 'bg-emerald-600 text-white',
        route: 'text-3xl font-bold',
        routeName: 'text-emerald-50',
        minutes: 'text-4xl font-bold',
        action: 'text-emerald-50',
        live: 'bg-white text-emerald-700',
        assigned: 'bg-emerald-700 text-emerald-100 ring-1 ring-emerald-200',
        table: 'bg-emerald-700 text-white',
    },
    regular: {
        card: 'bg-white',
        route: 'text-lg font-semibold',
        routeName: 'text-zinc-500',
        minutes: 'text-xl font-semibold',
        action: 'text-zinc-500',
        live: 'bg-emerald-100 text-emerald-800',
        assigned: 'border border-zinc-300 bg-white text-zinc-500',
        table: 'bg-zinc-100 text-zinc-600',
    },
};

function ArrivalCard({
    arrival,
    highlighted = false,
    selected,
    onSelect,
    onHide,
    onPassed,
}: {
    arrival: Arrival;
    highlighted?: boolean;
    selected: boolean;
    onSelect: () => void;
    onHide: () => void;
    onPassed: () => void;
}) {
    const tone = tones[highlighted ? 'highlighted' : 'regular'];
    const statusTone: Record<DepartureStatus, string> = {
        live: tone.live,
        assigned: tone.assigned,
        scheduled: tone.table,
    };
    const actions = [
        { label: 'Esconder linha', onClick: onHide },
        { label: 'Passou agora', onClick: onPassed },
    ];

    return (
        <article
            role="button"
            tabIndex={0}
            aria-pressed={selected}
            onClick={onSelect}
            onKeyDown={(event) => {
                if (event.target === event.currentTarget && (event.key === 'Enter' || event.key === ' ')) {
                    event.preventDefault();
                    onSelect();
                }
            }}
            className={`flex cursor-pointer items-center justify-between gap-3 rounded-lg p-4 shadow-sm ${tone.card} ${selected ? 'ring-4 ring-sky-500' : ''}`}
        >
            <div className="min-w-0 flex-1">
                <p className={`break-words ${tone.route}`}>{arrival.routeShortName}</p>
                <p className={`break-words text-sm ${tone.routeName}`}>{arrival.routeLongName}</p>
            </div>
            <div className="flex shrink-0 flex-col items-end">
                <p className={tone.minutes}>{arrival.minutes} min</p>
                <span
                    className={`rounded-full px-2 py-0.5 text-sm ${arrival.status === 'live' ? 'font-medium' : 'font-normal'} ${statusTone[arrival.status]}`}
                >
                    {statusLabels[arrival.status]}
                </span>
                {actions.map(({ label, onClick }) => (
                    <button
                        key={label}
                        type="button"
                        onClick={(event) => {
                            event.stopPropagation();
                            onClick();
                        }}
                        className={`min-h-11 px-2 text-sm underline ${tone.action}`}
                    >
                        {label}
                    </button>
                ))}
            </div>
        </article>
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

    return <p className="text-sm text-zinc-500">atualizado há {seconds} s</p>;
}
