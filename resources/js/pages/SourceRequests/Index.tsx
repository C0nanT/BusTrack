import { router } from '@inertiajs/react';

import NavLink from '../../components/NavLink';
import Page from '../../components/Page';
import { card, empty, field, label, list, meta, row } from '../../components/styles';
import type { Paginated } from '../../types';

interface Row {
    id: number;
    startedAt: string;
    stopName: string | null;
    network: 'sim' | 'metropolitan';
    endpoint: string;
    outcome: 'success' | 'failure';
    failureReason: 'timeout' | 'http' | 'unexpected_format' | 'connection' | null;
    httpStatus: number | null;
    durationMs: number;
    trigger: 'adhoc' | 'automatic';
    tripsCount: number | null;
}

interface Props {
    requests: Paginated<Row>;
    stops: { id: number; name: string }[];
    filters: {
        day: string | null;
        stop: number | null;
        network: 'sim' | 'metropolitan' | null;
        only_failures: boolean;
    };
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

export default function Index({ requests, stops, filters }: Props) {
    function filter(changes: Partial<Props['filters']>) {
        const next = { ...filters, ...changes };

        router.get(
            '/source-requests',
            {
                day: next.day || undefined,
                stop: next.stop || undefined,
                network: next.network || undefined,
                only_failures: next.only_failures ? 1 : undefined,
            },
            { preserveState: true, replace: true },
        );
    }

    return (
        <Page title="Consultas à fonte">
            <form className={`flex flex-col gap-3 p-3 ${card}`} onSubmit={(e) => e.preventDefault()}>
                <div className="grid grid-cols-2 gap-3">
                    <label className={label}>
                        Dia
                        <input
                            type="date"
                            value={filters.day ?? ''}
                            onChange={(e) => filter({ day: e.target.value || null })}
                            className={field}
                        />
                    </label>
                    <label className={label}>
                        Ponto
                        <select
                            value={filters.stop ?? ''}
                            onChange={(e) => filter({ stop: e.target.value ? Number(e.target.value) : null })}
                            className={field}
                        >
                            <option value="">Todos</option>
                            {stops.map((stop) => (
                                <option key={stop.id} value={stop.id}>
                                    {stop.name}
                                </option>
                            ))}
                        </select>
                    </label>
                </div>
                <label className={label}>
                    Rede
                    <select
                        value={filters.network ?? ''}
                        onChange={(e) => filter({ network: (e.target.value || null) as Props['filters']['network'] })}
                        className={field}
                    >
                        <option value="">Todas</option>
                        <option value="sim">SIM</option>
                        <option value="metropolitan">Metropolitana</option>
                    </select>
                </label>
                <label className="flex min-h-11 items-center gap-3 text-sm">
                    <input
                        type="checkbox"
                        className="size-5 accent-emerald-600"
                        checked={filters.only_failures}
                        onChange={(e) => filter({ only_failures: e.target.checked })}
                    />
                    Só falhas
                </label>
            </form>

            {requests.data.length === 0 ? (
                <p className={empty}>Nenhuma consulta encontrada.</p>
            ) : (
                <ol className={list}>
                    {requests.data.map((request) => (
                        <RequestRow key={request.id} request={request} />
                    ))}
                </ol>
            )}

            <nav className="flex items-center justify-between gap-2">
                <PagerLink href={requests.prev_page_url}>Anterior</PagerLink>
                <span className="text-sm text-zinc-500">
                    {requests.current_page} / {requests.last_page}
                </span>
                <PagerLink href={requests.next_page_url}>Próxima</PagerLink>
            </nav>
        </Page>
    );
}

function PagerLink({ href, children }: { href: string | null; children: string }) {
    return href ? <NavLink href={href}>{children}</NavLink> : <span />;
}

function RequestRow({ request }: { request: Row }) {
    const failed = request.outcome === 'failure';

    return (
        <li
            className={`flex flex-col gap-0.5 border-l-4 px-4 py-3 text-sm ${row} ${failed ? 'border-l-amber-500' : 'border-l-transparent'}`}
        >
            <div className="flex items-baseline justify-between gap-3">
                <span className="truncate font-medium">{request.stopName ?? 'Busca de ponto (cadastro)'}</span>
                <span className="flex shrink-0 items-center gap-1 text-xs">
                    <i aria-hidden className={`size-2 rounded-full ${failed ? 'bg-amber-500' : 'bg-emerald-500'}`} />
                    <span className={failed ? 'font-semibold text-amber-900' : 'text-zinc-500'}>
                        {failed ? 'falha' : 'sucesso'}
                    </span>
                </span>
            </div>
            {failed && request.failureReason && (
                <p className="text-amber-900">
                    {reasons[request.failureReason]}
                    {request.httpStatus !== null && ` (${request.httpStatus})`}
                </p>
            )}
            <p className={meta}>
                {timeFormat.format(new Date(request.startedAt))} · {request.durationMs} ms ·{' '}
                {request.network === 'metropolitan' ? 'metropolitana' : 'SIM'} ·{' '}
                {request.trigger === 'automatic' ? 'automática' : 'avulsa'}
                {request.tripsCount !== null && ` · ${request.tripsCount} viagens`}
            </p>
            <p className={`break-all ${meta}`}>{request.endpoint}</p>
        </li>
    );
}
