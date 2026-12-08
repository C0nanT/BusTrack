import { Form, Link } from '@inertiajs/react';

import { FieldError } from '../../components/StopFields';
import Page from '../../components/Page';
import { card, field, label, meta, primaryButton, secondaryLink } from '../../components/styles';
import type { Network, PassageStatus } from '../../types';

interface Props {
    passage: {
        id: number;
        network: Network;
        stopName: string;
        routeShortName: string;
        status: PassageStatus;
        date: string;
        time: string | null;
    };
}

export default function Edit({ passage }: Props) {
    return (
        <Page title="Editar passagem">
            <Form action={`/passages/${passage.id}`} method="put" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <div className={`flex flex-col gap-4 p-4 ${card}`}>
                            <div className="flex items-baseline gap-3">
                                <span className="text-2xl font-bold">{passage.routeShortName}</span>
                                <span className={`truncate ${meta}`}>
                                    {passage.network === 'metropolitan' && 'metropolitana · '}
                                    {passage.stopName}
                                </span>
                            </div>

                            <div className="grid grid-cols-2 gap-3">
                                <label className={label}>
                                    Data
                                    <input type="date" name="date" defaultValue={passage.date} className={field} />
                                    <FieldError message={errors.date} />
                                </label>

                                <label className={label}>
                                    Horário
                                    <input
                                        type="time"
                                        name="time"
                                        defaultValue={passage.time ?? ''}
                                        className={field}
                                    />
                                    <FieldError message={errors.time} />
                                </label>
                            </div>

                            <label className={label}>
                                Situação
                                <select name="status" defaultValue={passage.status} className={field}>
                                    <option value="passed">Passou</option>
                                    <option value="not_passed">Não passou</option>
                                </select>
                                <FieldError message={errors.status} />
                            </label>
                        </div>

                        <button type="submit" disabled={processing} className={primaryButton}>
                            Salvar
                        </button>
                        <Link href="/passages" className={secondaryLink}>
                            Cancelar
                        </Link>
                    </>
                )}
            </Form>
        </Page>
    );
}
