interface Band {
    fromMinutes: number;
    toMinutes: number;
    count: number;
    meanErrorMinutes: number | null;
    meanAbsoluteErrorMinutes: number | null;
}

export interface LiveReliabilityData {
    bands: Band[];
    manualTrips: number;
    gpsOnlyTrips: number;
}

const signedFormat = new Intl.NumberFormat('pt-BR', {
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
    signDisplay: 'exceptZero',
});

const absoluteFormat = new Intl.NumberFormat('pt-BR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });

function format(formatter: Intl.NumberFormat, value: number | null) {
    return value === null ? '-' : formatter.format(value);
}

export default function LiveReliability({ reliability }: { reliability: LiveReliabilityData }) {
    return (
        <section className="flex flex-col gap-2 rounded-lg bg-white p-3 shadow-sm">
            <h2 className="text-base font-semibold">Confiabilidade do ao vivo</h2>
            <p className="text-sm text-zinc-500">
                Erro da previsão: positivo quer dizer que o ônibus chegou antes do previsto.
            </p>
            <div className="overflow-x-auto">
                <table className="w-full min-w-max text-sm">
                    <caption className="sr-only">Erro da previsão ao vivo por antecedência, em minutos</caption>
                    <thead>
                        <tr className="border-b border-zinc-200 text-left text-zinc-500">
                            <th className="py-2 pr-3 font-medium">Antecedência</th>
                            <th className="px-3 py-2 text-right font-medium">Previsões</th>
                            <th className="px-3 py-2 text-right font-medium">Erro médio</th>
                            <th className="py-2 pl-3 text-right font-medium">Erro absoluto</th>
                        </tr>
                    </thead>
                    <tbody>
                        {reliability.bands.map((band) => (
                            <tr key={band.toMinutes} className="border-b border-zinc-100 last:border-0">
                                <th className="py-2 pr-3 text-left font-normal">
                                    {band.fromMinutes === 0
                                        ? `até ${band.toMinutes} min`
                                        : `${band.fromMinutes}–${band.toMinutes} min`}
                                </th>
                                <td className="px-3 py-2 text-right tabular-nums">{band.count}</td>
                                <td className="px-3 py-2 text-right tabular-nums">
                                    {format(signedFormat, band.meanErrorMinutes)}
                                </td>
                                <td className="py-2 pl-3 text-right tabular-nums">
                                    {format(absoluteFormat, band.meanAbsoluteErrorMinutes)}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
            <p className="text-sm text-zinc-500">
                Viagens com passagem manual: {reliability.manualTrips}. Só GPS: {reliability.gpsOnlyTrips}. A passagem
                por GPS usa a última previsão ao vivo como horário real, o que faz a previsão de curta antecedência
                parecer mais certa do que é.
            </p>
        </section>
    );
}
