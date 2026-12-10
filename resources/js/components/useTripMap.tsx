import { router, usePoll } from '@inertiajs/react';
import { useState } from 'react';

import { busColors, tripKey, type Network, type TripMap } from '../types';

/**
 * Polling, the refresh button and the trip picked for the map, shared by the pages that list arrivals over a map.
 * `listProp` is the prop that holds the list, reloaded along with the map.
 */
export function useTripMap(map: TripMap | null, listProp: string) {
    const selected = map ? tripKey(map.network, map.tripFeedId) : undefined;
    const tripParams = map ? { trip: map.tripFeedId, network: map.network } : {};
    const colors = busColors(map?.buses ?? []);
    const [refreshing, setRefreshing] = useState(false);

    usePoll(30_000, { only: [listProp, 'map'], data: tripParams }, { keepAlive: true });

    const refresh = () =>
        router.reload({
            only: [listProp, 'map'],
            data: tripParams,
            headers: { 'X-Fresh': '1' },
            onStart: () => setRefreshing(true),
            onFinish: () => setRefreshing(false),
        });

    const select = (network: Network, tripFeedId: string) => {
        if (tripKey(network, tripFeedId) !== selected) {
            router.reload({ only: ['map'], data: { trip: tripFeedId, network } });
        }
    };

    return { selected, colors, select, refreshButton: <RefreshButton onClick={refresh} refreshing={refreshing} /> };
}

function RefreshButton({ onClick, refreshing }: { onClick: () => void; refreshing: boolean }) {
    return (
        <button
            type="button"
            onClick={onClick}
            disabled={refreshing}
            aria-label="Atualizar"
            className="flex size-11 items-center justify-center rounded-full border border-zinc-300 text-zinc-600 hover:bg-zinc-100 disabled:hover:bg-transparent"
        >
            <svg
                aria-hidden
                viewBox="0 0 24 24"
                className={`size-5 fill-none stroke-current ${refreshing ? 'animate-spin' : ''}`}
                strokeWidth={2}
                strokeLinecap="round"
                strokeLinejoin="round"
            >
                <path d="M20 12a8 8 0 1 1-2.34-5.66M20 4v5h-5" />
            </svg>
        </button>
    );
}
