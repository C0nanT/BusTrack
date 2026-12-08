import { Head, Link, router, usePoll } from '@inertiajs/react';
import { useEffect, useState } from 'react';

interface Arrival {
    tripFeedId: string;
    routeShortName: string;
    routeLongName: string;
    expectedAt: string;
    minutes: number;
    live: boolean;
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
}

export default function Index({ stops }: Props) {
    usePoll(30_000, { only: ['stops'] });

    return (
        <>
            <Head title="Chegadas" />
            <main className="mx-auto flex min-h-screen max-w-md flex-col gap-6 bg-zinc-50 px-4 py-6 text-zinc-900">
                <header>
                    <h1 className="text-xl font-semibold">Chegadas</h1>
                </header>

                {stops.map((stop) => (
                    <StopBoard key={stop.id} stop={stop} />
                ))}

                <nav className="flex flex-wrap gap-x-4 text-sm text-zinc-500 underline">
                    <Link href="/passages" className="inline-flex min-h-11 items-center">
                        Passagens manuais
                    </Link>
                    <Link href="/source-requests" className="inline-flex min-h-11 items-center">
                        Consultas à fonte
                    </Link>
                </nav>
            </main>
        </>
    );
}

function StopBoard({ stop }: { stop: StopArrivals }) {
    const [next, ...later] = stop.arrivals;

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

            {next === undefined ? (
                <p className="rounded-lg bg-white p-4 text-sm text-zinc-500 shadow-sm">Nenhum ônibus previsto.</p>
            ) : (
                <ol className="flex flex-col gap-2">
                    <li>
                        <ArrivalCard
                            arrival={next}
                            highlighted
                            onHide={() => hide(next.routeShortName)}
                            onPassed={() => passed(next.tripFeedId)}
                        />
                    </li>
                    {later.map((arrival) => (
                        <li key={arrival.tripFeedId}>
                            <ArrivalCard
                                arrival={arrival}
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

function ArrivalCard({
    arrival,
    highlighted = false,
    onHide,
    onPassed,
}: {
    arrival: Arrival;
    highlighted?: boolean;
    onHide: () => void;
    onPassed: () => void;
}) {
    return (
        <article
            className={`flex items-center justify-between gap-3 rounded-lg p-4 shadow-sm ${
                highlighted ? 'bg-emerald-600 text-white' : 'bg-white'
            }`}
        >
            <div className="min-w-0 flex-1">
                <p className={`break-words ${highlighted ? 'text-3xl font-bold' : 'text-lg font-semibold'}`}>
                    {arrival.routeShortName}
                </p>
                <p className={`break-words text-sm ${highlighted ? 'text-emerald-50' : 'text-zinc-500'}`}>
                    {arrival.routeLongName}
                </p>
            </div>
            <div className="flex shrink-0 flex-col items-end">
                <p className={highlighted ? 'text-4xl font-bold' : 'text-xl font-semibold'}>{arrival.minutes} min</p>
                <SourceBadge live={arrival.live} highlighted={highlighted} />
                <button
                    type="button"
                    onClick={onHide}
                    className={`min-h-11 px-2 text-sm underline ${highlighted ? 'text-emerald-50' : 'text-zinc-500'}`}
                >
                    Esconder linha
                </button>
                <button
                    type="button"
                    onClick={onPassed}
                    className={`min-h-11 px-2 text-sm underline ${highlighted ? 'text-emerald-50' : 'text-zinc-500'}`}
                >
                    Passou agora
                </button>
            </div>
        </article>
    );
}

function SourceBadge({ live, highlighted }: { live: boolean; highlighted: boolean }) {
    if (live) {
        return (
            <span
                className={`rounded-full px-2 py-0.5 text-xs font-medium ${
                    highlighted ? 'bg-white text-emerald-700' : 'bg-emerald-100 text-emerald-800'
                }`}
            >
                ao vivo
            </span>
        );
    }

    return (
        <span
            className={`rounded-full px-2 py-0.5 text-xs font-medium ${
                highlighted ? 'bg-emerald-700 text-white' : 'bg-zinc-100 text-zinc-600'
            }`}
        >
            horário de tabela
        </span>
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
