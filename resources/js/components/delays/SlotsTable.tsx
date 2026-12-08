import type { Network } from '../../types';
import { routeKey } from './routes';
import { FiguresCells, FiguresHeaders, type Figures } from './Figures';

export type Slot = Figures & {
    route: string;
    network: Network;
    startsAt: string;
};

export default function SlotsTable({ slots }: { slots: Slot[] }) {
    return (
        <section className="flex flex-col gap-2">
            <h2 className="text-base font-semibold">Por faixa de 15 minutos</h2>
            <div className="overflow-x-auto rounded-xl bg-white shadow-sm">
                <table className="w-full min-w-max text-sm">
                    <caption className="sr-only">Atraso por linha e faixa do horário de tabela</caption>
                    <thead>
                        <tr className="border-b border-zinc-200 text-left text-zinc-500">
                            <th className="px-3 py-2 font-medium">Linha</th>
                            <th className="px-3 py-2 font-medium">Faixa</th>
                            <FiguresHeaders />
                        </tr>
                    </thead>
                    <tbody>
                        {slots.map((slot) => (
                            <tr
                                key={`${routeKey(slot)}-${slot.startsAt}`}
                                className="border-b border-zinc-100 last:border-0"
                            >
                                <th className="px-3 py-2 text-left font-semibold">
                                    {slot.route}
                                    {slot.network === 'metropolitan' && (
                                        <span className="ml-1 rounded bg-zinc-100 px-1 text-xs font-normal text-zinc-500">
                                            metropolitana
                                        </span>
                                    )}
                                </th>
                                <td className="px-3 py-2 tabular-nums">{slot.startsAt}</td>
                                <FiguresCells figures={slot} />
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </section>
    );
}
