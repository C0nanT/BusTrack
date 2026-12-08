import { Head, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

import CollectionFields, { FieldError } from '../../components/CollectionFields';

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
        <>
            <Head title="Novo ponto" />
            <main className="mx-auto flex min-h-screen max-w-md flex-col gap-4 bg-zinc-50 px-4 py-6 text-zinc-900">
                <h1 className="text-xl font-semibold">Novo ponto</h1>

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
                        className="min-w-0 flex-1 rounded-lg border border-zinc-300 bg-white p-2"
                    />
                    <button type="submit" className="rounded-lg bg-zinc-800 px-4 text-white">
                        Buscar
                    </button>
                </form>
                {notFound && <p className="text-sm text-red-600">Ponto não encontrado. Confira o código.</p>}
                {sourceUnavailable && (
                    <p role="alert" className="rounded-lg bg-amber-100 p-3 text-sm text-amber-900">
                        A Mobilibus não respondeu. Tente de novo em instantes.
                    </p>
                )}

                {stop !== undefined && <NewStop key={stop.stopId} stop={stop} lines={lines} />}

                <Link href="/stops" className="text-center text-sm text-zinc-500">
                    Cancelar
                </Link>
            </main>
        </>
    );
}

function NewStop({ stop, lines }: { stop: FoundStop; lines: Line[] }) {
    const form = useForm({
        code: stop.code,
        destination: '',
        collection_weekdays: [1, 2, 3, 4, 5],
        collection_starts_at: '11:00',
        collection_ends_at: '12:00',
    });

    const headsigns = [...new Set(lines.map((line) => line.headsign))];

    return (
        <>
            <section className="flex flex-col gap-2 rounded-lg bg-white p-4 shadow-sm">
                <h2 className="font-medium">{stop.name}</h2>
                <p className="text-sm text-zinc-500">
                    Ponto {stop.code} · {stop.address}
                </p>
                <ul className="flex flex-col gap-1 text-sm">
                    {lines.map((line) => (
                        <li key={`${line.shortName}-${line.headsign}`}>
                            <span className="font-semibold">{line.shortName}</span> {line.longName} → {line.headsign}
                        </li>
                    ))}
                </ul>
            </section>

            <form
                className="flex flex-col gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/stops');
                }}
            >
                <CollectionFields
                    data={form.data}
                    errors={form.errors}
                    suggestions={headsigns}
                    onChange={(changes) => form.setData({ ...form.data, ...changes })}
                />
                <FieldError message={form.errors.code} />
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-lg bg-emerald-600 p-3 font-medium text-white"
                >
                    Salvar ponto
                </button>
            </form>
        </>
    );
}
