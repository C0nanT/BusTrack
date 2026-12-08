import { Head, Link, useForm } from '@inertiajs/react';

interface Props {
    stops: { id: number; name: string; code: string }[];
    today: string;
}

export default function Create({ stops, today }: Props) {
    const form = useForm({
        stop_id: stops[0]?.id ?? '',
        route_short_name: '',
        date: today,
        time: '',
        status: 'passed',
    });

    return (
        <>
            <Head title="Lançar passagem" />
            <main className="mx-auto flex min-h-screen max-w-md flex-col gap-4 bg-zinc-50 px-4 py-6 text-zinc-900">
                <h1 className="text-xl font-semibold">Lançar passagem</h1>

                <form
                    className="flex flex-col gap-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post('/passages');
                    }}
                >
                    <label className="flex flex-col gap-1 text-sm">
                        Ponto
                        <select
                            value={form.data.stop_id}
                            onChange={(event) => form.setData('stop_id', Number(event.target.value))}
                            className="rounded-lg border border-zinc-300 bg-white p-3"
                        >
                            {stops.map((stop) => (
                                <option key={stop.id} value={stop.id}>
                                    {stop.code} · {stop.name}
                                </option>
                            ))}
                        </select>
                        {form.errors.stop_id && <span className="text-red-600">{form.errors.stop_id}</span>}
                    </label>

                    <label className="flex flex-col gap-1 text-sm">
                        Linha
                        <input
                            value={form.data.route_short_name}
                            onChange={(event) => form.setData('route_short_name', event.target.value)}
                            className="rounded-lg border border-zinc-300 bg-white p-3"
                        />
                        {form.errors.route_short_name && (
                            <span className="text-red-600">{form.errors.route_short_name}</span>
                        )}
                    </label>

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
