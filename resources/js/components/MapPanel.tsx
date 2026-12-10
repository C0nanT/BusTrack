import { lazy, Suspense, useEffect, useState } from 'react';

import { statuses } from './StopBoard';
import { notice } from './styles';
import type { TripMap } from '../types';

const LiveMap = lazy(() => import('./TripMap'));

export default function MapPanel({ map }: { map: TripMap }) {
    const [mounted, setMounted] = useState(false);

    // Leaflet needs `window`, so the map renders on the client only.
    useEffect(() => setMounted(true), []);

    if (map.failed) {
        return (
            <p role="alert" className={notice}>
                Não foi possível carregar o mapa desta viagem.
            </p>
        );
    }

    return (
        <div className="flex flex-col gap-2">
            <div className="isolate aspect-square overflow-hidden rounded-xl bg-zinc-200 shadow-sm">
                {mounted && (
                    <Suspense fallback={null}>
                        <LiveMap map={map} />
                    </Suspense>
                )}
            </div>
            {map.bus === null && <p className="text-sm text-zinc-500">{statuses[map.status].notice}</p>}
        </div>
    );
}
