export interface Paginated<T> {
    data: T[];
    prev_page_url: string | null;
    next_page_url: string | null;
    current_page: number;
    last_page: number;
}

export type DepartureStatus = 'live' | 'assigned' | 'scheduled';

export interface TripMap {
    network: Network;
    tripFeedId: string;
    color: string;
    status: DepartureStatus;
    failed: boolean;
    path: [number, number][];
    stop: { lat: number; lng: number } | null;
    bus: Bus | null;
    /** Every live bus of the list, the selected one included. */
    buses: Bus[];
}

export interface Bus {
    network: Network;
    tripFeedId: string;
    routeShortName: string;
    vehicleId: string;
    lat: number;
    lng: number;
    heading: number;
    positionAt: string;
    ageSeconds: number;
    /** `[lat, lng]` points of the route ahead of the bus, up to the stop. */
    path: [number, number][];
}

/** By arrival order: soonest green, then blue, then red; purple for a selected bus due after those. */
const BUS_PALETTE = ['#16a34a', '#2563eb', '#dc2626', '#9333ea'];

export function busColors(buses: Bus[]): Record<string, string> {
    return Object.fromEntries(
        buses.map((bus, index) => [tripKey(bus.network, bus.tripFeedId), BUS_PALETTE[index % BUS_PALETTE.length]]),
    );
}

/** A feed id may repeat across networks, so the network is part of a trip's identity. */
export const tripKey = (network: Network, tripFeedId: string) => `${network}:${tripFeedId}`;

export type Network = 'sim' | 'metropolitan';

export type PassageStatus = 'passed' | 'not_passed' | 'no_data';

export interface StopForm {
    id: number;
    code: string;
    name: string;
    address: string;
    destination: string;
    /** Automatic collection runs until then; null before the first visit to the arrivals page. */
    collectingUntil: string | null;
    /** Null for stops registered before the position was kept, until their first edit. */
    lat: number | null;
    lng: number | null;
    metropolitanStopId: number | null;
    metropolitanCode: string | null;
    metropolitanName: string | null;
    metropolitanDestination: string | null;
}
