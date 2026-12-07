import { Form, Head, Link } from '@inertiajs/react';

import type { PassageStatus } from '../../types';

interface Props {
    passage: {
        id: number;
        stopName: string;
        routeShortName: string;
        status: PassageStatus;
        date: string;
        time: string | null;
    };
}

export default function Edit({ passage }: Props) {
    return (
        <>
            <Head title="Editar passagem" />
            <main className="mx-auto flex min-h-screen max-w-md flex-col gap-4 bg-zinc-50 px-4 py-6 text-zinc-900">
                <h1 className="text-xl font-semibold">Editar passagem</h1>
                <div>
                    <h2 className="font-medium">Linha {passage.routeShortName}</h2>
                    <p className="text-sm text-zinc-500">{passage.stopName}</p>
                </div>

                <Form action={`/passages/${passage.id}`} method="put" className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-1 text-sm">
                                Data
                                <input
                                    type="date"
                                    name="date"
                                    defaultValue={passage.date}
                                    className="rounded-lg border border-zinc-300 bg-white p-3"
                                />
                                {errors.date && <span className="text-red-600">{errors.date}</span>}
                            </label>

                            <label className="flex flex-col gap-1 text-sm">
                                Horário
                                <input
                                    type="time"
                                    name="time"
                                    defaultValue={passage.time ?? ''}
                                    className="rounded-lg border border-zinc-300 bg-white p-3"
                                />
                                {errors.time && <span className="text-red-600">{errors.time}</span>}
                            </label>

                            <label className="flex flex-col gap-1 text-sm">
                                Situação
                                <select
                                    name="status"
                                    defaultValue={passage.status}
                                    className="rounded-lg border border-zinc-300 bg-white p-3"
                                >
                                    <option value="passed">Passou</option>
                                    <option value="not_passed">Não passou</option>
                                </select>
                                {errors.status && <span className="text-red-600">{errors.status}</span>}
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-emerald-600 p-3 font-medium text-white"
                            >
                                Salvar
                            </button>
                            <Link href="/passages" className="text-center text-sm text-zinc-500">
                                Cancelar
                            </Link>
                        </>
                    )}
                </Form>
            </main>
        </>
    );
}
