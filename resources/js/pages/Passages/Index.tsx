import { Head, Link, router } from '@inertiajs/react';

interface Passage {
    id: number;
    stopName: string;
    routeShortName: string;
    operatingOn: string;
    scheduledTime: string | null;
    status: 'passed' | 'not_passed' | 'no_data';
    passedTime: string | null;
}

export default function Index({ passages }: { passages: Passage[] }) {
    const destroy = (passage: Passage) => {
        if (window.confirm(`Apagar o registro da linha ${passage.routeShortName}?`)) {
            router.delete(`/passages/${passage.id}`);
        }
    };

    return (
        <>
            <Head title="Passagens manuais" />
            <main className="mx-auto flex min-h-screen max-w-md flex-col gap-4 bg-zinc-50 px-4 py-6 text-zinc-900">
                <header className="flex items-baseline justify-between">
                    <h1 className="text-xl font-semibold">Passagens manuais</h1>
                    <Link href="/" className="text-sm text-emerald-700">
                        Chegadas
                    </Link>
                </header>

                {passages.length === 0 && (
                    <p className="rounded-lg bg-white p-4 text-sm text-zinc-500 shadow-sm">Nenhum registro manual.</p>
                )}

                {passages.map((passage) => (
                    <section key={passage.id} className="flex flex-col gap-2 rounded-lg bg-white p-4 shadow-sm">
                        <div>
                            <h2 className="font-medium">Linha {passage.routeShortName}</h2>
                            <p className="text-sm text-zinc-500">{passage.stopName}</p>
                            <p className="text-sm text-zinc-500">
                                {passage.operatingOn}
                                {passage.scheduledTime && ` · tabela ${passage.scheduledTime}`}
                            </p>
                            <p className="text-sm">
                                {passage.status === 'passed'
                                    ? `Passou${passage.passedTime ? ` às ${passage.passedTime}` : ''}`
                                    : 'Não passou'}
                            </p>
                        </div>
                        <div className="flex gap-4 text-sm">
                            <Link href={`/passages/${passage.id}/edit`} className="text-emerald-700">
                                Editar
                            </Link>
                            <button type="button" onClick={() => destroy(passage)} className="text-red-600">
                                Apagar
                            </button>
                        </div>
                    </section>
                ))}

                <Link
                    href="/passages/create"
                    className="rounded-lg bg-emerald-600 p-3 text-center font-medium text-white"
                >
                    Lançar passagem
                </Link>
            </main>
        </>
    );
}
