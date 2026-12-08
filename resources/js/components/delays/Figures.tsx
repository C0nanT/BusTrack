import { minutes, percent } from './format';

export interface Figures {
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

const cell = 'px-3 py-2 text-right tabular-nums';

export function FiguresHeaders() {
    return (
        <>
            <th className="px-3 py-2 text-right font-medium">Viagens</th>
            <th className="px-3 py-2 text-right font-medium">Média</th>
            <th className="px-3 py-2 text-right font-medium">Mediana</th>
            <th className="px-3 py-2 text-right font-medium">Adiant.</th>
            <th className="px-3 py-2 text-right font-medium">No horário</th>
            <th className="px-3 py-2 text-right font-medium">Atras.</th>
            <th className="px-3 py-2 text-right font-medium">Não passou</th>
            <th className="px-3 py-2 text-right font-medium">Sem dados</th>
        </>
    );
}

export function FiguresCells({ figures }: { figures: Figures }) {
    return (
        <>
            <td className={cell}>
                {figures.tripsWithDelay}
                {figures.fewData && (
                    <span className="ml-1 rounded bg-amber-100 px-1 text-xs text-amber-800">poucos dados</span>
                )}
            </td>
            <td className={cell}>{minutes(figures.meanMinutes)}</td>
            <td className={cell}>{minutes(figures.medianMinutes)}</td>
            <td className={cell}>{percent(figures.earlyPercent)}</td>
            <td className={cell}>{percent(figures.onTimePercent)}</td>
            <td className={cell}>{percent(figures.latePercent)}</td>
            <td className={cell}>{figures.notPassed}</td>
            <td className={cell}>{figures.noData}</td>
        </>
    );
}
