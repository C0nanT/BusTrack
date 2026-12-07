import { Head, Link, useForm } from '@inertiajs/react';

import CollectionFields from '../../components/CollectionFields';

interface Props {
    stop: {
        id: number;
        code: string;
        name: string;
        address: string;
        destination: string;
        collectionWeekdays: number[];
        collectionStartsAt: string;
        collectionEndsAt: string;
    };
}

export default function Edit({ stop }: Props) {
    const form = useForm({
        destination: stop.destination,
        collection_weekdays: stop.collectionWeekdays,
        collection_starts_at: stop.collectionStartsAt,
        collection_ends_at: stop.collectionEndsAt,
    });

    return (
        <>
            <Head title="Editar ponto" />
            <main className="mx-auto flex min-h-screen max-w-md flex-col gap-4 bg-zinc-50 px-4 py-6 text-zinc-900">
                <h1 className="text-xl font-semibold">Editar ponto</h1>
                <div>
                    <h2 className="font-medium">{stop.name}</h2>
                    <p className="text-sm text-zinc-500">
                        Ponto {stop.code} · {stop.address}
                    </p>
                </div>

                <form
                    className="flex flex-col gap-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.put(`/stops/${stop.id}`);
                    }}
                >
                    <CollectionFields
                        data={form.data}
                        errors={form.errors}
                        onChange={(changes) => form.setData({ ...form.data, ...changes })}
                    />
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="rounded-lg bg-emerald-600 p-3 font-medium text-white"
                    >
                        Salvar
                    </button>
                    <Link href="/stops" className="text-center text-sm text-zinc-500">
                        Cancelar
                    </Link>
                </form>
            </main>
        </>
    );
}
