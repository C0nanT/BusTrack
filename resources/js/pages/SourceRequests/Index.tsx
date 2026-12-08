import { Head, Link, router } from '@inertiajs/react';

import type { Paginated } from '../../types';

interface Row {
    id: number;
    startedAt: string;
    stopName: string | null;
    endpoint: string;
    outcome: 'success' | 'failure';
    failureReason: 'timeout' | 'http' | 'unexpected_format' | 'connection' | null;
    httpStatus: number | null;
    durationMs: number;
    trigger: 'adhoc' | 'automatic';
    tripsCount: number | null;
}

interface MissedCollection {
    date: string;
    stopId: number;
    stopName: string;
}

interface Props {
    requests: Paginated<Row>;
    stops: { id: number; name: string }[];
    missedCollections: MissedCollection[];
    filters: { day: string | null; stop: number | null; only_failures: boolean };
}

const reasons: Record<NonNullable<Row['failureReason']>, string> = {
    timeout: 'tempo esgotado',
    http: 'erro HTTP',
    unexpected_format: 'formato inesperado',
    connection: 'erro de conexão',
};

const timeFormat = new Intl.DateTimeFormat('pt-BR', {
    timeZone: 'America/Sao_Paulo',
    day: '2-digit',
    month: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
});

const dayFormat = new Intl.DateTimeFormat('pt-BR', {
    timeZone: 'America/Sao_Paulo',
    weekday: 'short',
    day: '2-digit',
    month: '2-digit',
});

export default function Index({ requests, stops, filters, missedCollections }: Props) {
    function filter(changes: Partial<Props['filters']>) {
        const next = { ...filters, ...changes };

        router.get(
            '/source-requests',
            {
                day: next.day || undefined,
                stop: next.stop || undefined,
                only_failures: next.only_failures ? 1 : undefined,
            },
            { preserveState: true, replace: true },
        );
    }

    return (
        <>
            <Head title="Consultas à fonte" />
            <main className="mx-auto flex min-h-screen w-full max-w-md flex-col gap-4 overflow-x-hidden bg-zinc-50 px-4 py-6 text-zinc-900">
                <header className="flex items-baseline justify-between">
                    <h1 className="text-xl font-semibold">Consultas à fonte</h1>
                    <Link
                        href="/"
                        className="-my-2 inline-flex min-h-11 items-center px-2 text-sm text-emerald-700 underline"
                    >
                        Chegadas
                    </Link>
                </header>

                <form
                    className="flex flex-col gap-3 rounded-lg bg-white p-3 shadow-sm"
                    onSubmit={(e) => e.preventDefault()}
                >
                    <label className="flex flex-col gap-1 text-sm">
                        Dia
                        <input
                            type="date"
                            value={filters.day ?? ''}
                            onChange={(e) => filter({ day: e.target.value || null })}
                            className="min-h-11 w-full min-w-0 rounded border border-zinc-300 bg-white px-3 text-base"
                        />
                    </label>
                    <label className="flex flex-col gap-1 text-sm">
                        Ponto
                        <select
                            value={filters.stop ?? ''}
                            onChange={(e) => filter({ stop: e.target.value ? Number(e.target.value) : null })}
                            className="min-h-11 w-full min-w-0 rounded border border-zinc-300 bg-white px-3 text-base"
                        >
                            <option value="">Todos</option>
                            {stops.map((stop) => (
                                <option key={stop.id} value={stop.id}>
                                    {stop.name}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex min-h-11 items-center gap-3 text-sm">
                        <input
                            type="checkbox"
                            className="size-5"
                            checked={filters.only_failures}
                            onChange={(e) => filter({ only_failures: e.target.checked })}
                        />
                        Só falhas
                    </label>
                </form>

                {missedCollections.length > 0 && (
                    <ul className="flex flex-col gap-2">
                        {missedCollections.map((missed) => (
                            <li
                                key={`${missed.date}-${missed.stopId}`}
                                className="rounded-lg bg-zinc-200 p-3 text-sm shadow-sm"
                            >
                                <p className="font-semibold text-zinc-800">Coleta não rodou</p>
                                <p>
                                    {dayFormat.format(new Date(`${missed.date}T12:00:00-03:00`))} · {missed.stopName}
                                </p>
                            </li>
                        ))}
                    </ul>
                )}

                {requests.data.length === 0 ? (
                    <p className="rounded-lg bg-white p-4 text-sm text-zinc-500 shadow-sm">
                        Nenhuma consulta encontrada.
                    </p>
                ) : (
                    <ol className="flex flex-col gap-2">
                        {requests.data.map((request) => (
                            <li key={request.id}>
                                <RequestCard request={request} />
                            </li>
                        ))}
                    </ol>
                )}

                <nav className="flex items-center justify-between gap-2 text-sm">
                    {requests.prev_page_url ? (
                        <Link
                            href={requests.prev_page_url}
                            className="inline-flex min-h-11 items-center px-3 text-emerald-700 underline"
                        >
                            Anterior
                        </Link>
                    ) : (
                        <span />
                    )}
                    <span className="text-zinc-500">
                        {requests.current_page} / {requests.last_page}
                    </span>
                    {requests.next_page_url ? (
                        <Link
                            href={requests.next_page_url}
                            className="inline-flex min-h-11 items-center px-3 text-emerald-700 underline"
                        >
                            Próxima
                        </Link>
                    ) : (
                        <span />
                    )}
                </nav>
            </main>
        </>
    );
}

function RequestCard({ request }: { request: Row }) {
    const failed = request.outcome === 'failure';

    return (
        <article
            className={`flex flex-col gap-1 rounded-lg p-3 text-sm shadow-sm ${failed ? 'bg-amber-100' : 'bg-white'}`}
        >
            <div className="flex items-baseline justify-between gap-2">
                <p className="font-medium">{timeFormat.format(new Date(request.startedAt))}</p>
                <p className={failed ? 'font-semibold text-amber-900' : 'font-semibold text-emerald-700'}>
                    {failed ? 'falha' : 'sucesso'}
                </p>
            </div>
            <p className="break-words">{request.stopName ?? 'Busca de ponto (cadastro)'}</p>
            <p className="break-all text-zinc-500">{request.endpoint}</p>
            {failed && request.failureReason && (
                <p className="text-amber-900">
                    {reasons[request.failureReason]}
                    {request.httpStatus !== null && ` (${request.httpStatus})`}
                </p>
            )}
            <p className="text-zinc-500">
                {request.durationMs} ms · {request.trigger === 'automatic' ? 'automática' : 'avulsa'}
                {request.tripsCount !== null && ` · ${request.tripsCount} viagens`}
            </p>
        </article>
    );
}
