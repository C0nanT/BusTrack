// Class strings shared by every page, so they all read like the arrivals screen.
export const card = 'rounded-xl bg-white shadow-sm';
export const list = 'flex flex-col rounded-xl bg-white shadow-sm';
export const row = 'border-b border-zinc-100 first:rounded-t-xl last:rounded-b-xl last:border-b-0';
export const empty = 'rounded-xl bg-white p-4 text-sm text-zinc-500 shadow-sm';
export const notice = 'rounded-lg bg-amber-100 p-3 text-sm text-amber-900';
export const meta = 'text-xs text-zinc-400';
export const label = 'flex flex-col gap-1 text-sm';
export const field = 'min-h-11 w-full min-w-0 rounded-lg border border-zinc-300 bg-white px-3 text-base';
/** Selects are clickable, so unlike text fields they react to the pointer. */
export const select = `${field} hover:bg-zinc-50`;
export const primaryButton =
    'flex min-h-12 items-center justify-center rounded-xl bg-emerald-600 px-4 font-semibold text-white hover:bg-emerald-700 disabled:opacity-60 disabled:hover:bg-emerald-600';
export const secondaryLink =
    'flex min-h-11 items-center justify-center rounded-xl text-sm text-zinc-500 hover:bg-zinc-200/60 hover:text-zinc-700';
