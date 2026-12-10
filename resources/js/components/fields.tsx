import { useEffect, useState } from 'react';

import { field } from './styles';

export function FieldError({ message }: { message?: string }) {
    return message ? <p className="text-sm font-normal text-red-600">{message}</p> : null;
}

/** `2026-12-07` as `07/12/2026`. */
export function formatDate(iso: string) {
    const [year, month, day] = iso.split('-');

    return `${day}/${month}/${year}`;
}

function isoOf(text: string) {
    const match = /^(\d{2})\/(\d{2})\/(\d{4})$/.exec(text);
    if (!match) {
        return null;
    }
    const [, day, month, year] = match;
    const date = new Date(Date.UTC(Number(year), Number(month) - 1, Number(day)));

    return date.getUTCDate() === Number(day) && date.getUTCMonth() === Number(month) - 1
        ? `${year}-${month}-${day}`
        : null;
}

function mask(text: string, groups: number[], separator: string) {
    let digits = text.replace(/\D/g, '').slice(
        0,
        groups.reduce((total, size) => total + size, 0),
    );
    const parts = [];
    for (const size of groups) {
        if (digits === '') {
            break;
        }
        parts.push(digits.slice(0, size));
        digits = digits.slice(size);
    }

    return parts.join(separator);
}

interface Props {
    value: string;
    onChange?: (value: string) => void;
    /** Also submits the value under this name, for uncontrolled forms. */
    name?: string;
}

/**
 * Native date and time inputs follow the browser's language, so these always read the Brazilian way.
 * They report an empty value when cleared and nothing while half typed.
 */
function MaskedInput({
    value,
    onChange,
    name,
    display,
    parse,
    groups,
    separator,
    placeholder,
}: Props & {
    display: (value: string) => string;
    parse: (text: string) => string | null;
    groups: number[];
    separator: string;
    placeholder: string;
}) {
    const [text, setText] = useState(value ? display(value) : '');

    useEffect(() => {
        setText((current) => (parse(current) === value ? current : value ? display(value) : ''));
    }, [value, display, parse]);

    return (
        <>
            <input
                inputMode="numeric"
                placeholder={placeholder}
                value={text}
                onChange={(event) => {
                    const next = mask(event.target.value, groups, separator);
                    setText(next);
                    const parsed = next === '' ? '' : parse(next);
                    if (parsed !== null && parsed !== value) {
                        onChange?.(parsed);
                    }
                }}
                className={field}
            />
            {name && <input type="hidden" name={name} value={parse(text) ?? text} />}
        </>
    );
}

const timeOf = (text: string) => {
    const match = /^(\d{2}):(\d{2})$/.exec(text);

    return match && Number(match[1]) < 24 && Number(match[2]) < 60 ? text : null;
};
const asIs = (value: string) => value;

export function DateInput(props: Props) {
    return (
        <MaskedInput
            {...props}
            display={formatDate}
            parse={isoOf}
            groups={[2, 2, 4]}
            separator="/"
            placeholder="dd/mm/aaaa"
        />
    );
}

export function TimeInput(props: Props) {
    return <MaskedInput {...props} display={asIs} parse={timeOf} groups={[2, 2]} separator=":" placeholder="hh:mm" />;
}
