export interface CollectionData {
    destination: string;
    collection_weekdays: number[];
    collection_starts_at: string;
    collection_ends_at: string;
}

type Errors = Partial<Record<keyof CollectionData, string>>;

const WEEKDAYS = [
    [1, 'Seg'],
    [2, 'Ter'],
    [3, 'Qua'],
    [4, 'Qui'],
    [5, 'Sex'],
    [6, 'Sáb'],
    [7, 'Dom'],
] as const;

interface Props {
    data: CollectionData;
    errors: Errors;
    suggestions?: string[];
    onChange: (changes: Partial<CollectionData>) => void;
}

export default function CollectionFields({ data, errors, suggestions = [], onChange }: Props) {
    const toggle = (day: number) =>
        onChange({
            collection_weekdays: data.collection_weekdays.includes(day)
                ? data.collection_weekdays.filter((selected) => selected !== day)
                : [...data.collection_weekdays, day].sort((a, b) => a - b),
        });

    return (
        <>
            <label className="flex flex-col gap-1 text-sm font-medium">
                Destino
                <input
                    value={data.destination}
                    onChange={(event) => onChange({ destination: event.target.value })}
                    className="rounded-lg border border-zinc-300 bg-white p-2 font-normal"
                />
                <FieldError message={errors.destination} />
            </label>
            {suggestions.length > 0 && (
                <div className="flex flex-wrap gap-2">
                    {suggestions.map((suggestion) => (
                        <button
                            key={suggestion}
                            type="button"
                            onClick={() => onChange({ destination: suggestion })}
                            className="rounded-full bg-zinc-200 px-3 py-1 text-sm"
                        >
                            {suggestion}
                        </button>
                    ))}
                </div>
            )}

            <fieldset className="flex flex-col gap-2">
                <legend className="text-sm font-medium">Dias da coleta</legend>
                <div className="flex flex-wrap gap-2">
                    {WEEKDAYS.map(([day, label]) => (
                        <label
                            key={day}
                            className={`rounded-full px-3 py-1 text-sm ${
                                data.collection_weekdays.includes(day) ? 'bg-emerald-600 text-white' : 'bg-zinc-200'
                            }`}
                        >
                            <input
                                type="checkbox"
                                className="sr-only"
                                checked={data.collection_weekdays.includes(day)}
                                onChange={() => toggle(day)}
                            />
                            {label}
                        </label>
                    ))}
                </div>
                <FieldError message={errors.collection_weekdays} />
            </fieldset>

            <div className="grid grid-cols-2 gap-3">
                <label className="flex flex-col gap-1 text-sm font-medium">
                    Início
                    <input
                        type="time"
                        value={data.collection_starts_at}
                        onChange={(event) => onChange({ collection_starts_at: event.target.value })}
                        className="rounded-lg border border-zinc-300 bg-white p-2 font-normal"
                    />
                    <FieldError message={errors.collection_starts_at} />
                </label>
                <label className="flex flex-col gap-1 text-sm font-medium">
                    Fim
                    <input
                        type="time"
                        value={data.collection_ends_at}
                        onChange={(event) => onChange({ collection_ends_at: event.target.value })}
                        className="rounded-lg border border-zinc-300 bg-white p-2 font-normal"
                    />
                    <FieldError message={errors.collection_ends_at} />
                </label>
            </div>
        </>
    );
}

export function FieldError({ message }: { message?: string }) {
    return message ? <p className="text-sm font-normal text-red-600">{message}</p> : null;
}
