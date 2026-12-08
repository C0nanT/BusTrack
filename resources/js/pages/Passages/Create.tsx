import { Link, useForm } from '@inertiajs/react';

import { FieldError } from '../../components/StopFields';
import Page from '../../components/Page';
import { card, field, label, primaryButton, secondaryLink } from '../../components/styles';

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
        <Page title="Lançar passagem">
            <form
                className="flex flex-col gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/passages');
                }}
            >
                <div className={`flex flex-col gap-4 p-4 ${card}`}>
                    <label className={label}>
                        Ponto
                        <select
                            value={form.data.stop_id}
                            onChange={(event) => form.setData('stop_id', Number(event.target.value))}
                            className={field}
                        >
                            {stops.map((stop) => (
                                <option key={stop.id} value={stop.id}>
                                    {stop.code} · {stop.name}
                                </option>
                            ))}
                        </select>
                        <FieldError message={form.errors.stop_id} />
                    </label>

                    <label className={label}>
                        Linha
                        <input
                            value={form.data.route_short_name}
                            onChange={(event) => form.setData('route_short_name', event.target.value)}
                            className={field}
                        />
                        <FieldError message={form.errors.route_short_name} />
                    </label>

                    <div className="grid grid-cols-2 gap-3">
                        <label className={label}>
                            Data
                            <input
                                type="date"
                                value={form.data.date}
                                onChange={(event) => form.setData('date', event.target.value)}
                                className={field}
                            />
                            <FieldError message={form.errors.date} />
                        </label>

                        <label className={label}>
                            Horário
                            <input
                                type="time"
                                value={form.data.time}
                                onChange={(event) => form.setData('time', event.target.value)}
                                className={field}
                            />
                            <FieldError message={form.errors.time} />
                        </label>
                    </div>

                    <label className={label}>
                        Situação
                        <select
                            value={form.data.status}
                            onChange={(event) => form.setData('status', event.target.value)}
                            className={field}
                        >
                            <option value="passed">Passou</option>
                            <option value="not_passed">Não passou</option>
                        </select>
                        <FieldError message={form.errors.status} />
                    </label>
                </div>

                <button type="submit" disabled={form.processing} className={primaryButton}>
                    Salvar
                </button>
                <Link href="/passages" className={secondaryLink}>
                    Cancelar
                </Link>
            </form>
        </Page>
    );
}
