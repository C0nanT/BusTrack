import type { LatLngBounds } from 'leaflet';
import { useEffect, useRef, useState } from 'react';
import { CircleMarker, MapContainer, Popup, useMap, useMapEvents } from 'react-leaflet';

import VectorBasemap from './VectorBasemap';

export interface MapStop {
    stopId: number;
    code: string;
    name: string;
    address: string;
    lat: number;
    lng: number;
}

// The source serves stops in zoom 14 tiles; below this map zoom a view would span too many of them.
const TILE_ZOOM = 14;
const MIN_ZOOM = 15;

const tileX = (lng: number) => Math.floor(((lng + 180) / 360) * 2 ** TILE_ZOOM);
const tileY = (lat: number) => {
    const rad = (lat * Math.PI) / 180;
    return Math.floor(((1 - Math.log(Math.tan(rad) + 1 / Math.cos(rad)) / Math.PI) / 2) * 2 ** TILE_ZOOM);
};

/** The source's tile holding a point, which lets the server find a stop beyond the city centre. */
export const tileOf = (lat: number, lng: number) => ({ column: tileX(lng), row: tileY(lat) });

function tilesIn(bounds: LatLngBounds): string[] {
    const tiles = [];
    for (let x = tileX(bounds.getWest()); x <= tileX(bounds.getEast()); x++) {
        for (let y = tileY(bounds.getNorth()); y <= tileY(bounds.getSouth()); y++) {
            tiles.push(`${x}/${y}`);
        }
    }
    return tiles;
}

type Status = 'idle' | 'zoom' | 'loading' | 'failed';

function TileLoader({
    onStops,
    onStatus,
}: {
    onStops: (stops: MapStop[]) => void;
    onStatus: (status: Status) => void;
}) {
    const leaflet = useMap();
    const loaded = useRef(new Set<string>());

    const load = () => {
        if (leaflet.getZoom() < MIN_ZOOM) {
            onStatus('zoom');
            return;
        }

        const missing = tilesIn(leaflet.getBounds()).filter((tile) => !loaded.current.has(tile));
        if (missing.length === 0) {
            onStatus('idle');
            return;
        }

        onStatus('loading');
        missing.forEach((tile) => loaded.current.add(tile));
        Promise.all(
            missing.map(async (tile) => {
                const response = await fetch(`/stops/tiles/${tile}`, { headers: { Accept: 'application/json' } });
                if (!response.ok) {
                    // Outside the city the server answers 404: nothing to retry there.
                    if (response.status !== 404) {
                        loaded.current.delete(tile);
                        throw new Error(`tile ${tile}: ${response.status}`);
                    }
                    return;
                }
                onStops(await response.json());
            }),
        ).then(
            () => onStatus('idle'),
            () => onStatus('failed'),
        );
    };

    useMapEvents({ moveend: load });
    // eslint-disable-next-line react-hooks/exhaustive-deps
    useEffect(load, []);

    return null;
}

export default function StopPicker({ onPick }: { onPick: (stop: MapStop) => void }) {
    const [stops, setStops] = useState(new Map<number, MapStop>());
    const [status, setStatus] = useState<Status>('idle');

    const addStops = (found: MapStop[]) =>
        setStops((current) => {
            const next = new Map(current);
            found.forEach((stop) => next.set(stop.stopId, stop));
            return next;
        });

    return (
        <section className="flex flex-col gap-2">
            <p className="text-sm text-zinc-500">Ou arraste o mapa até o ponto e toque nele.</p>
            <div className="relative h-[60vh] overflow-hidden rounded-xl shadow-sm">
                <MapContainer
                    center={[-27.5954, -48.548]}
                    zoom={16}
                    zoomSnap={0.25}
                    zoomDelta={0.5}
                    wheelPxPerZoomLevel={180}
                    preferCanvas
                    className="h-full w-full"
                >
                    <VectorBasemap />
                    <TileLoader onStops={addStops} onStatus={setStatus} />
                    {[...stops.values()].map((stop) => (
                        <CircleMarker
                            key={stop.stopId}
                            center={[stop.lat, stop.lng]}
                            radius={8}
                            pathOptions={{ color: '#fff', weight: 2, fillColor: '#059669', fillOpacity: 1 }}
                        >
                            <Popup>
                                <div className="flex flex-col gap-2">
                                    <div>
                                        <strong>{stop.name}</strong> <span className="text-zinc-400">#{stop.code}</span>
                                        <div className="text-zinc-500">{stop.address}</div>
                                    </div>
                                    <button
                                        type="button"
                                        onClick={() => onPick(stop)}
                                        className="min-h-10 rounded-lg bg-emerald-600 px-3 font-semibold text-white"
                                    >
                                        Escolher este ponto
                                    </button>
                                </div>
                            </Popup>
                        </CircleMarker>
                    ))}
                </MapContainer>
                {status !== 'idle' && (
                    <p className="pointer-events-none absolute inset-x-0 top-2 z-[1000] mx-auto w-fit rounded-full bg-white/90 px-3 py-1 text-xs text-zinc-700 shadow">
                        {status === 'zoom' && 'Aproxime o mapa para ver os pontos'}
                        {status === 'loading' && 'Carregando pontos…'}
                        {status === 'failed' && 'A Mobilibus não respondeu. Mova o mapa para tentar de novo.'}
                    </p>
                )}
            </div>
        </section>
    );
}
