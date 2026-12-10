import type { Network } from '../../types';
import NetworkBadge from '../NetworkBadge';
import { tableScroll, usePages } from '../usePages';
import { routeKey } from './routes';
import { FiguresCells, FiguresHeaders, type Figures } from './Figures';

export type Slot = Figures & {
    route: string;
    network: Network;
    startsAt: string;
};

export default function SlotsTable({ slots }: { slots: Slot[] }) {
    const { shown, pager } = usePages(slots);

    return (
        <section className="flex flex-col gap-2">
            <h2 className="text-base font-semibold">Por faixa de 15 minutos</h2>
            <div className={`${tableScroll} rounded-xl bg-white shadow-sm`}>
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
                        {shown.map((slot) => (
                            <tr
                                key={`${routeKey(slot)}-${slot.startsAt}`}
                                className="border-b border-zinc-100 last:border-0"
                            >
                                <th className="px-3 py-2 text-left font-semibold">
                                    {slot.route}
                                    {slot.network === 'metropolitan' && <NetworkBadge className="ml-1 font-normal" />}
                                </th>
                                <td className="px-3 py-2 tabular-nums">{slot.startsAt}</td>
                                <FiguresCells figures={slot} />
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
            {pager}
        </section>
    );
}
