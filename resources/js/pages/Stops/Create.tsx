import { Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

import MetropolitanLink from '../../components/MetropolitanLink';
import StopFields, { FieldError } from '../../components/StopFields';
import StopPicker, { tileOf } from '../../components/StopPicker';
import Page from '../../components/Page';
import { card, field, meta, notice, primaryButton, secondaryLink } from '../../components/styles';

interface Line {
    shortName: string;
    longName: string;
    headsign: string;
}

interface FoundStop {
    stopId: number;
    code: string;
    name: string;
    address: string;
    lat: number;
    lng: number;
}

interface Props {
    code: string;
    notFound: boolean;
    sourceUnavailable: boolean;
    stop?: FoundStop;
    lines?: Line[];
}

export default function Create({ code, notFound, sourceUnavailable, stop, lines = [] }: Props) {
    const [typed, setTyped] = useState(code);

    return (
        <Page title="Novo ponto">
            <form
                className="flex gap-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    router.get('/stops/create', { code: typed });
                }}
            >
                <input
                    value={typed}
                    onChange={(event) => setTyped(event.target.value)}
                    placeholder="Código do ponto (ex.: 11172)"
                    inputMode="numeric"
                    aria-label="Código do ponto"
                    className={`flex-1 ${field}`}
                />
                <button type="submit" className="min-h-11 rounded-lg bg-zinc-800 px-4 text-white">
                    Buscar
                </button>
            </form>
            {notFound && <p className="text-sm text-red-600">Ponto não encontrado. Confira o código.</p>}
            {sourceUnavailable && (
                <p role="alert" className={notice}>
                    A Mobilibus não respondeu. Tente de novo em instantes.
                </p>
            )}

            {stop === undefined ? (
                <StopPicker
                    onPick={(picked) =>
                        router.get('/stops/create', { code: picked.code, ...tileOf(picked.lat, picked.lng) })
                    }
                />
            ) : (
                <NewStop key={stop.stopId} stop={stop} lines={lines} />
            )}

            <Link href="/stops" className={secondaryLink}>
                Cancelar
            </Link>
        </Page>
    );
}

function NewStop({ stop, lines }: { stop: FoundStop; lines: Line[] }) {
    const form = useForm({
        code: stop.code,
        destination: '',
        metropolitan_stop_id: null as number | null,
        metropolitan_destination: '',
        ...tileOf(stop.lat, stop.lng),
    });

    const headsigns = [...new Set(lines.map((line) => line.headsign))];

    return (
        <form
            className="flex flex-col gap-4"
            onSubmit={(event) => {
                event.preventDefault();
                form.post('/stops');
            }}
        >
            <section className={`flex flex-col gap-2 p-4 ${card}`}>
                <div className="flex items-baseline justify-between gap-3">
                    <h2 className="truncate font-medium">{stop.name}</h2>
                    <span className={`shrink-0 ${meta}`}>#{stop.code}</span>
                </div>
                <p className={meta}>{stop.address}</p>
                <ul className="flex flex-col gap-1 text-sm">
                    {lines.map((line) => (
                        <li key={`${line.shortName}-${line.headsign}`} className="flex gap-3">
                            <span className="w-14 shrink-0 font-bold">{line.shortName}</span>
                            <span className="min-w-0 text-zinc-600">
                                {line.longName} → {line.headsign}
                            </span>
                        </li>
                    ))}
                </ul>
            </section>

            <div className={`flex flex-col gap-4 p-4 ${card}`}>
                <StopFields
                    data={form.data}
                    errors={form.errors}
                    suggestions={headsigns}
                    onChange={(changes) => form.setData({ ...form.data, ...changes })}
                />
                <FieldError message={form.errors.code} />
            </div>

            <div className={`p-4 ${card}`}>
                <MetropolitanLink
                    position={{ lat: stop.lat, lng: stop.lng }}
                    data={form.data}
                    errors={form.errors}
                    onChange={(changes) => form.setData({ ...form.data, ...changes })}
                />
            </div>

            <button type="submit" disabled={form.processing} className={primaryButton}>
                Salvar ponto
            </button>
        </form>
    );
}
