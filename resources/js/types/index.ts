export interface Paginated<T> {
    data: T[];
    prev_page_url: string | null;
    next_page_url: string | null;
    current_page: number;
    last_page: number;
}

export type DepartureStatus = 'live' | 'assigned' | 'scheduled';

export interface TripMap {
    tripFeedId: string;
    color: string;
    status: DepartureStatus;
    failed: boolean;
    path: [number, number][];
    stop: { lat: number; lng: number } | null;
    bus: {
        vehicleId: string;
        lat: number;
        lng: number;
        heading: number;
        positionAt: string;
        ageSeconds: number;
    } | null;
}

export type PassageStatus = 'passed' | 'not_passed' | 'no_data';

export interface StopForm {
    id: number;
    code: string;
    name: string;
    address: string;
    destination: string;
    collectionWeekdays: number[];
    collectionStartsAt: string;
    collectionEndsAt: string;
}
