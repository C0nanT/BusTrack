import { router } from '@inertiajs/react';

import type { Network } from '../types';

// Kept in the visitor's browser so the page never writes what visitors choose. The server reads it to filter the list.
const COOKIE = 'hidden_lines';
const ONE_YEAR = 60 * 60 * 24 * 365;
/** Hides every line of the network at the stop. */
export const WHOLE_NETWORK = '*';

const entry = (stopId: number, network: Network, route: string) => `${stopId}:${network}:${route}`;

function read(): string[] {
    const cookie = document.cookie.split('; ').find((part) => part.startsWith(`${COOKIE}=`));

    return cookie
        ? decodeURIComponent(cookie.slice(COOKIE.length + 1))
              .split(',')
              .filter(Boolean)
        : [];
}

function write(entries: string[]) {
    document.cookie = `${COOKIE}=${encodeURIComponent(entries.join(','))}; path=/; max-age=${ONE_YEAR}; samesite=lax`;
    router.reload();
}

export function hideLine(stopId: number, network: Network, route: string) {
    const hidden = entry(stopId, network, route);
    write([...read().filter((current) => current !== hidden), hidden]);
}

export function showLine(stopId: number, network: Network, route: string) {
    const hidden = entry(stopId, network, route);
    write(read().filter((current) => current !== hidden));
}
