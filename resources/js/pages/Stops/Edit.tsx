import { Link, useForm } from '@inertiajs/react';

import MetropolitanLink from '../../components/MetropolitanLink';
import StopFields from '../../components/StopFields';
import Page from '../../components/Page';
import { card, meta, primaryButton, secondaryLink } from '../../components/styles';
import type { StopForm } from '../../types';

interface Props {
    stop: StopForm;
}

export default function Edit({ stop }: Props) {
    const form = useForm({
        destination: stop.destination,
        metropolitan_stop_id: stop.metropolitanStopId,
        metropolitan_destination: stop.metropolitanDestination ?? '',
    });
    const position = stop.lat !== null && stop.lng !== null ? { lat: stop.lat, lng: stop.lng } : null;

    return (
        <Page title="Editar ponto">
            <form
                className="flex flex-col gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put(`/stops/${stop.id}`);
                }}
            >
                <div className={`flex flex-col gap-4 p-4 ${card}`}>
                    <div>
                        <div className="flex items-baseline justify-between gap-3">
                            <h2 className="truncate font-medium">{stop.name}</h2>
                            <span className={`shrink-0 ${meta}`}>#{stop.code}</span>
                        </div>
                        <p className={meta}>{stop.address}</p>
                    </div>

                    <StopFields
                        data={form.data}
                        errors={form.errors}
                        onChange={(changes) => form.setData({ ...form.data, ...changes })}
                    />
                </div>

                <div className={`p-4 ${card}`}>
                    <MetropolitanLink
                        position={position}
                        data={form.data}
                        errors={form.errors}
                        linkedName={stop.metropolitanName}
                        onChange={(changes) => form.setData({ ...form.data, ...changes })}
                    />
                </div>

                <button type="submit" disabled={form.processing} className={primaryButton}>
                    Salvar
                </button>
                <Link href="/stops" className={secondaryLink}>
                    Cancelar
                </Link>
            </form>
        </Page>
    );
}
