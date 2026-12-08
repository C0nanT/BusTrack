export interface Slot {
    route: string;
    startsAt: string;
    tripsWithDelay: number;
    meanMinutes: number | null;
    medianMinutes: number | null;
    earlyPercent: number | null;
    onTimePercent: number | null;
    latePercent: number | null;
    fewData: boolean;
    notPassed: number;
    noData: number;
}

const minutesFormat = new Intl.NumberFormat('pt-BR', {
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
    signDisplay: 'exceptZero',
});
const percentFormat = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 0 });

const minutes = (value: number | null) => (value === null ? '-' : minutesFormat.format(value));
const percent = (value: number | null) => (value === null ? '-' : `${percentFormat.format(value)}%`);

export default function SlotsTable({ slots }: { slots: Slot[] }) {
    return (
        <section className="flex flex-col gap-2">
            <h2 className="text-base font-semibold">Por faixa de 15 minutos</h2>
            <div className="overflow-x-auto rounded-lg bg-white shadow-sm">
                <table className="w-full min-w-max text-sm">
                    <caption className="sr-only">Atraso por linha e faixa do horário de tabela</caption>
                    <thead>
                        <tr className="border-b border-zinc-200 text-left text-zinc-500">
                            <th className="px-3 py-2 font-medium">Linha</th>
                            <th className="px-3 py-2 font-medium">Faixa</th>
                            <th className="px-3 py-2 text-right font-medium">Viagens</th>
                            <th className="px-3 py-2 text-right font-medium">Média</th>
                            <th className="px-3 py-2 text-right font-medium">Mediana</th>
                            <th className="px-3 py-2 text-right font-medium">Adiant.</th>
                            <th className="px-3 py-2 text-right font-medium">No horário</th>
                            <th className="px-3 py-2 text-right font-medium">Atras.</th>
                            <th className="px-3 py-2 text-right font-medium">Não passou</th>
                            <th className="px-3 py-2 text-right font-medium">Sem dados</th>
                        </tr>
                    </thead>
                    <tbody>
                        {slots.map((slot) => (
                            <tr
                                key={`${slot.route}-${slot.startsAt}`}
                                className="border-b border-zinc-100 last:border-0"
                            >
                                <th className="px-3 py-2 text-left font-semibold">{slot.route}</th>
                                <td className="px-3 py-2 tabular-nums">{slot.startsAt}</td>
                                <td className="px-3 py-2 text-right tabular-nums">
                                    {slot.tripsWithDelay}
                                    {slot.fewData && (
                                        <span className="ml-1 rounded bg-amber-100 px-1 text-xs text-amber-800">
                                            poucos dados
                                        </span>
                                    )}
                                </td>
                                <td className="px-3 py-2 text-right tabular-nums">{minutes(slot.meanMinutes)}</td>
                                <td className="px-3 py-2 text-right tabular-nums">{minutes(slot.medianMinutes)}</td>
                                <td className="px-3 py-2 text-right tabular-nums">{percent(slot.earlyPercent)}</td>
                                <td className="px-3 py-2 text-right tabular-nums">{percent(slot.onTimePercent)}</td>
                                <td className="px-3 py-2 text-right tabular-nums">{percent(slot.latePercent)}</td>
                                <td className="px-3 py-2 text-right tabular-nums">{slot.notPassed}</td>
                                <td className="px-3 py-2 text-right tabular-nums">{slot.noData}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </section>
    );
}
