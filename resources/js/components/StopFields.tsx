import { field } from './styles';

export interface StopData {
    destination: string;
}

type Errors = Partial<Record<keyof StopData, string>>;

interface Props {
    data: StopData;
    errors: Errors;
    suggestions?: string[];
    onChange: (changes: Partial<StopData>) => void;
}

export default function StopFields({ data, errors, suggestions = [], onChange }: Props) {
    return (
        <>
            <label className="flex flex-col gap-1 text-sm font-medium">
                Destino
                <input
                    value={data.destination}
                    onChange={(event) => onChange({ destination: event.target.value })}
                    className={`font-normal ${field}`}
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
                            className="min-h-9 rounded-full border border-zinc-200 bg-white px-3 text-sm text-zinc-600 hover:border-zinc-400"
                        >
                            {suggestion}
                        </button>
                    ))}
                </div>
            )}
        </>
    );
}

export function FieldError({ message }: { message?: string }) {
    return message ? <p className="text-sm font-normal text-red-600">{message}</p> : null;
}
