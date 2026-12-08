const signedMinutes = new Intl.NumberFormat('pt-BR', {
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
    signDisplay: 'exceptZero',
});
const unsignedMinutes = new Intl.NumberFormat('pt-BR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const percentage = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 0 });

/** Minutes with a sign, so an early bus reads as negative. */
export const minutes = (value: number | null) => (value === null ? '-' : signedMinutes.format(value));

export const absoluteMinutes = (value: number | null) => (value === null ? '-' : unsignedMinutes.format(value));

export const percent = (value: number | null) => (value === null ? '-' : `${percentage.format(value)}%`);
