import { router } from '@inertiajs/react';

import MapPanel from '../../components/MapPanel';
import Page from '../../components/Page';
import StopBoard, { type StopArrivals } from '../../components/StopBoard';
import { select as selectField } from '../../components/styles';
import { useTripMap } from '../../components/useTripMap';
import type { TripMap } from '../../types';

interface StopChoice {
    id: number;
    code: string;
    name: string;
    destination: string;
}

interface Props {
    /** Every registered stop, for the picker. */
    choices: StopChoice[];
    /** Only the picked stop. */
    stops: StopArrivals[];
    map: TripMap | null;
}

export default function Index({ choices, stops, map }: Props) {
    const { selected, colors, select, refreshButton } = useTripMap(map, 'stops');

    return (
        <Page title="Chegadas" aside={refreshButton}>
            <div className="flex flex-col gap-6">
                {choices.length > 1 && <StopPicker choices={choices} picked={stops[0]?.id} />}

                {map && <MapPanel map={map} />}

                {stops.map((stop) => (
                    <StopBoard key={stop.id} stop={stop} selected={selected} colors={colors} onSelect={select} />
                ))}
            </div>
        </Page>
    );
}

// Kept in the visitor's browser, like the hidden lines; the server reads it to list only that stop.
const SELECTED_STOP_COOKIE = 'selected_stop';
const ONE_YEAR = 60 * 60 * 24 * 365;

function StopPicker({ choices, picked }: { choices: StopChoice[]; picked: number | undefined }) {
    const pick = (id: string) => {
        document.cookie = `${SELECTED_STOP_COOKIE}=${id}; path=/; max-age=${ONE_YEAR}; samesite=lax`;
        // A fresh visit to `/` drops the trip of the previous stop from the URL.
        router.get('/');
    };

    return (
        <select
            aria-label="Ponto"
            value={picked}
            onChange={(event) => pick(event.target.value)}
            className={selectField}
        >
            {choices.map((choice) => (
                <option key={choice.id} value={choice.id}>
                    {choice.name} #{choice.code} · sentido {choice.destination}
                </option>
            ))}
        </select>
    );
}
