export interface Paginated<T> {
    data: T[];
    prev_page_url: string | null;
    next_page_url: string | null;
    current_page: number;
    last_page: number;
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
