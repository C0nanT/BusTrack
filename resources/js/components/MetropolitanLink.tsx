import { useEffect, useState } from 'react';

import { FieldError } from './StopFields';
import { field, meta, notice } from './styles';

export interface MetropolitanData {
    metropolitan_stop_id: number | null;
    metropolitan_destination: string;
}

interface Nearby {
    stopId: number;
    code: string | null;
    name: string;
    address: string;
    distance: number;
}

interface Line {
    shortName: string;
    longName: string;
    headsign: string;
}

interface Props {
    position: { lat: number; lng: number } | null;
    data: MetropolitanData;
    errors: Partial<Record<keyof MetropolitanData, string>>;
    /** Name of the stop already linked, shown while the suggestions are not there to show it. */
    linkedName?: string | null;
    onChange: (changes: Partial<MetropolitanData>) => void;
}

type Loaded<T> = { status: 'loading' } | { status: 'failed' } | { status: 'ready'; items: T[] };

function useJson<T>(url: string | null): Loaded<T> {
    const [state, setState] = useState<{ url: string | null; loaded: Loaded<T> }>({
        url: null,
        loaded: { status: 'loading' },
    });

    useEffect(() => {
        if (url === null) return;
        let current = true;
        fetch(url, { headers: { Accept: 'application/json' } })
            .then((response) => (response.ok ? response.json() : Promise.reject(response.status)))
            .then((items: T[]) => current && setState({ url, loaded: { status: 'ready', items } }))
            .catch(() => current && setState({ url, loaded: { status: 'failed' } }));
        return () => {
            current = false;
        };
    }, [url]);

    return state.url === url ? state.loaded : { status: 'loading' };
}

export default function MetropolitanLink({ position, data, errors, linkedName, onChange }: Props) {
    const suggestions = useJson<Nearby>(
        position === null ? null : `/stops/metropolitan/suggestions?lat=${position.lat}&lng=${position.lng}`,
    );
    const lines = useJson<Line>(
        data.metropolitan_stop_id === null ? null : `/stops/metropolitan/${data.metropolitan_stop_id}/lines`,
    );
    const linked = data.metropolitan_stop_id !== null;

    return (
        <section className="flex flex-col gap-3">
            <h3 className="text-sm font-medium">Ponto metropolitano</h3>

            {position === null && (
                <p className={meta}>Não foi possível localizar este ponto para sugerir pontos metropolitanos.</p>
            )}
            {position !== null && suggestions.status === 'loading' && <p className={meta}>Procurando pontos…</p>}
            {suggestions.status === 'failed' && (
                <p role="alert" className={notice}>
                    A Mobilibus não respondeu. Recarregue a página para tentar de novo.
                </p>
            )}
            {suggestions.status === 'ready' && suggestions.items.length === 0 && (
                <p className={meta}>Nenhum ponto metropolitano a menos de 150 m.</p>
            )}
            {suggestions.status === 'ready' && (
                <ul className="flex flex-col gap-2">
                    {suggestions.items.map((stop) => (
                        <li key={stop.stopId}>
                            <button
                                type="button"
                                aria-pressed={data.metropolitan_stop_id === stop.stopId}
                                onClick={() => onChange({ metropolitan_stop_id: stop.stopId })}
                                className={`flex min-h-11 w-full items-baseline justify-between gap-3 rounded-lg border px-3 py-2 text-left text-sm ${
                                    data.metropolitan_stop_id === stop.stopId
                                        ? 'border-emerald-600 bg-emerald-50'
                                        : 'border-zinc-200 bg-white'
                                }`}
                            >
                                <span className="min-w-0 truncate">{stop.name}</span>
                                <span className={`shrink-0 ${meta}`}>
                                    {stop.code ? `#${stop.code} · ` : ''}
                                    {stop.distance} m
                                </span>
                            </button>
                        </li>
                    ))}
                </ul>
            )}
            <FieldError message={errors.metropolitan_stop_id} />

            {linked && (
                <>
                    {linkedName && suggestions.status !== 'ready' && <p className={meta}>Vinculado a {linkedName}</p>}
                    {lines.status === 'ready' && (
                        <ul className="flex max-h-48 flex-col gap-1 overflow-y-auto text-sm">
                            {lines.items.map((line) => (
                                <li key={`${line.shortName}-${line.headsign}`} className="flex gap-3">
                                    <span className="w-14 shrink-0 font-bold">{line.shortName}</span>
                                    <span className="min-w-0 text-zinc-600">{line.headsign}</span>
                                </li>
                            ))}
                        </ul>
                    )}
                    {lines.status === 'failed' && <p className={meta}>Não foi possível carregar as linhas.</p>}

                    <label className="flex flex-col gap-1 text-sm font-medium">
                        Destino metropolitano
                        <input
                            value={data.metropolitan_destination}
                            onChange={(event) => onChange({ metropolitan_destination: event.target.value })}
                            placeholder="Ex.: Florianópolis"
                            className={`font-normal ${field}`}
                        />
                        <FieldError message={errors.metropolitan_destination} />
                    </label>
                    <button
                        type="button"
                        onClick={() => onChange({ metropolitan_stop_id: null, metropolitan_destination: '' })}
                        className="min-h-11 text-sm text-zinc-500"
                    >
                        Desvincular
                    </button>
                </>
            )}
        </section>
    );
}
