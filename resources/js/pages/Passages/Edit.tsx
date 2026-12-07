import { Head, Link, useForm } from '@inertiajs/react';

interface Props {
    passage: {
        id: number;
        stopName: string;
        routeShortName: string;
        status: string;
        date: string;
        time: string | null;
    };
}

export default function Edit({ passage }: Props) {
    const form = useForm({
        date: passage.date,
        time: passage.time ?? '',
        status: passage.status,
    });

    return (
        <>
            <Head title="Editar passagem" />
            <main className="mx-auto flex min-h-screen max-w-md flex-col gap-4 bg-zinc-50 px-4 py-6 text-zinc-900">
                <h1 className="text-xl font-semibold">Editar passagem</h1>
                <div>
                    <h2 className="font-medium">Linha {passage.routeShortName}</h2>
                    <p className="text-sm text-zinc-500">{passage.stopName}</p>
                </div>

                <form
                    className="flex flex-col gap-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.put(`/passages/${passage.id}`);
                    }}
                >
                    <label className="flex flex-col gap-1 text-sm">
                        Data
                        <input
                            type="date"
                            value={form.data.date}
                            onChange={(event) => form.setData('date', event.target.value)}
                            className="rounded-lg border border-zinc-300 bg-white p-3"
                        />
                        {form.errors.date && <span className="text-red-600">{form.errors.date}</span>}
                    </label>

                    <label className="flex flex-col gap-1 text-sm">
                        Horário
                        <input
                            type="time"
                            value={form.data.time}
                            onChange={(event) => form.setData('time', event.target.value)}
                            className="rounded-lg border border-zinc-300 bg-white p-3"
                        />
                        {form.errors.time && <span className="text-red-600">{form.errors.time}</span>}
                    </label>

                    <label className="flex flex-col gap-1 text-sm">
                        Situação
                        <select
                            value={form.data.status}
                            onChange={(event) => form.setData('status', event.target.value)}
                            className="rounded-lg border border-zinc-300 bg-white p-3"
                        >
                            <option value="passed">Passou</option>
                            <option value="not_passed">Não passou</option>
                        </select>
                        {form.errors.status && <span className="text-red-600">{form.errors.status}</span>}
                    </label>

                    <button
                        type="submit"
                        disabled={form.processing}
                        className="rounded-lg bg-emerald-600 p-3 font-medium text-white"
                    >
                        Salvar
                    </button>
                    <Link href="/passages" className="text-center text-sm text-zinc-500">
                        Cancelar
                    </Link>
                </form>
            </main>
        </>
    );
}
