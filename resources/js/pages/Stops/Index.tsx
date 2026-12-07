import { Head, Link, router } from '@inertiajs/react';

interface Stop {
    id: number;
    code: string;
    name: string;
    address: string;
    destination: string;
    collectionWeekdays: number[];
    collectionStartsAt: string;
    collectionEndsAt: string;
}

const DAY_NAMES = ['', 'seg', 'ter', 'qua', 'qui', 'sex', 'sáb', 'dom'];

export default function Index({ stops }: { stops: Stop[] }) {
    const destroy = (stop: Stop) => {
        if (window.confirm(`Apagar o ponto ${stop.code}?`)) {
            router.delete(`/stops/${stop.id}`);
        }
    };

    return (
        <>
            <Head title="Pontos" />
            <main className="mx-auto flex min-h-screen max-w-md flex-col gap-4 bg-zinc-50 px-4 py-6 text-zinc-900">
                <header className="flex items-baseline justify-between">
                    <h1 className="text-xl font-semibold">Pontos</h1>
                    <Link href="/" className="text-sm text-emerald-700">
                        Chegadas
                    </Link>
                </header>

                {stops.map((stop) => (
                    <section key={stop.id} className="flex flex-col gap-2 rounded-lg bg-white p-4 shadow-sm">
                        <div>
                            <h2 className="font-medium">{stop.name}</h2>
                            <p className="text-sm text-zinc-500">
                                Ponto {stop.code} · sentido {stop.destination}
                            </p>
                            <p className="text-sm text-zinc-500">{stop.address}</p>
                            <p className="text-sm text-zinc-500">
                                Coleta {stop.collectionWeekdays.map((day) => DAY_NAMES[day]).join(', ')},{' '}
                                {stop.collectionStartsAt} às {stop.collectionEndsAt}
                            </p>
                        </div>
                        <div className="flex gap-4 text-sm">
                            <Link href={`/stops/${stop.id}/edit`} className="text-emerald-700">
                                Editar
                            </Link>
                            <button type="button" onClick={() => destroy(stop)} className="text-red-600">
                                Apagar
                            </button>
                        </div>
                    </section>
                ))}

                <Link href="/stops/create" className="rounded-lg bg-emerald-600 p-3 text-center font-medium text-white">
                    Adicionar ponto
                </Link>
            </main>
        </>
    );
}
