import { Head, Link, usePoll } from '@inertiajs/react';
import { useEffect, useState } from 'react';

interface Arrival {
    tripFeedId: string;
    routeShortName: string;
    routeLongName: string;
    expectedAt: string;
    minutes: number;
    live: boolean;
}

interface StopArrivals {
    id: number;
    code: string;
    name: string;
    destination: string;
    arrivals: Arrival[];
    sourceFailure: { lastSuccessAt: string | null } | null;
}

interface Props {
    stops: StopArrivals[];
    fetchedAt: string;
}

export default function Index({ stops, fetchedAt }: Props) {
    usePoll(30_000, { only: ['stops', 'fetchedAt'] });

    return (
        <>
            <Head title="Chegadas" />
            <main className="mx-auto flex min-h-screen max-w-md flex-col gap-6 bg-zinc-50 px-4 py-6 text-zinc-900">
                <header className="flex items-baseline justify-between">
                    <h1 className="text-xl font-semibold">Chegadas</h1>
                    <UpdatedAgo fetchedAt={fetchedAt} />
                </header>

                {stops.map((stop) => (
                    <StopBoard key={stop.id} stop={stop} />
                ))}

                <Link href="/source-requests" className="text-sm text-zinc-500 underline">
                    Consultas à fonte
                </Link>
            </main>
        </>
    );
}

function StopBoard({ stop }: { stop: StopArrivals }) {
    const [next, ...later] = stop.arrivals;

    return (
        <section className="flex flex-col gap-3">
            <div>
                <h2 className="font-medium">{stop.name}</h2>
                <p className="text-sm text-zinc-500">
                    Ponto {stop.code} · sentido {stop.destination}
                </p>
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
                        <ArrivalCard arrival={next} highlighted />
                    </li>
                    {later.map((arrival) => (
                        <li key={arrival.tripFeedId}>
                            <ArrivalCard arrival={arrival} />
                        </li>
                    ))}
                </ol>
            )}
        </section>
    );
}

function ArrivalCard({ arrival, highlighted = false }: { arrival: Arrival; highlighted?: boolean }) {
    return (
        <article
            className={`flex items-center justify-between gap-4 rounded-lg p-4 shadow-sm ${
                highlighted ? 'bg-emerald-600 text-white' : 'bg-white'
            }`}
        >
            <div className="min-w-0">
                <p className={highlighted ? 'text-2xl font-bold' : 'text-lg font-semibold'}>{arrival.routeShortName}</p>
                <p className={`truncate text-sm ${highlighted ? 'text-emerald-50' : 'text-zinc-500'}`}>
                    {arrival.routeLongName}
                </p>
            </div>
            <div className="flex shrink-0 flex-col items-end gap-1">
                <p className={highlighted ? 'text-3xl font-bold' : 'text-xl font-semibold'}>{arrival.minutes} min</p>
                <SourceBadge live={arrival.live} highlighted={highlighted} />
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

function UpdatedAgo({ fetchedAt }: { fetchedAt: string }) {
    const [now, setNow] = useState(() => Date.now());

    useEffect(() => {
        const timer = setInterval(() => setNow(Date.now()), 1_000);

        return () => clearInterval(timer);
    }, []);

    const seconds = Math.max(0, Math.round((now - Date.parse(fetchedAt)) / 1_000));

    return <p className="text-sm text-zinc-500">atualizado há {seconds} s</p>;
}
