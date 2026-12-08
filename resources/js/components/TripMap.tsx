import 'leaflet/dist/leaflet.css';
import 'maplibre-gl/dist/maplibre-gl.css';

import { maplibreGL } from '@maplibre/maplibre-gl-leaflet';
import L from 'leaflet';
import { setWorkerUrl } from 'maplibre-gl';
import workerUrl from 'maplibre-gl/dist/maplibre-gl-worker.mjs?url';
import { useEffect } from 'react';
import { CircleMarker, MapContainer, Marker, Polyline, Tooltip, useMap } from 'react-leaflet';

import type { TripMap as TripMapData } from '../types';

const DEFAULT_COLOR = '#2563eb';
// Bundling breaks MapLibre's guess of where its worker file lives, so point it at the emitted asset.
setWorkerUrl(workerUrl);

const BASEMAP_STYLE = 'https://tiles.openfreemap.org/styles/positron';
const BASEMAP_ATTRIBUTION =
    '<a href="https://openfreemap.org" target="_blank">OpenFreeMap</a> © <a href="https://www.openmaptiles.org/" target="_blank">OpenMapTiles</a> Data from <a href="https://www.openstreetmap.org/copyright" target="_blank">OpenStreetMap</a>';

const busIcon = (color: string, heading: number) =>
    L.divIcon({
        className: '',
        iconSize: [28, 28],
        iconAnchor: [14, 14],
        html: `<svg width="28" height="28" viewBox="0 0 28 28" style="transform:rotate(${heading}deg)"><path d="M14 2 L24 25 L14 19 L4 25 Z" fill="${color}" stroke="#fff" stroke-width="2" stroke-linejoin="round"/></svg>`,
    });

function VectorBasemap() {
    const leaflet = useMap();

    useEffect(() => {
        // Layer lives in Leaflet's tile pane, below the route and marker overlays.
        const layer = maplibreGL({ style: BASEMAP_STYLE, attributionControl: false });

        leaflet.attributionControl.addAttribution(BASEMAP_ATTRIBUTION);
        // The MapLibre map only exists once the layer is on the Leaflet map.
        layer.addTo(leaflet);
        const gl = layer.getMaplibreMap();

        // Keep only the road/water drawing: drop labels, POI icons and shields.
        const hideSymbols = () => {
            for (const { id, type } of gl.getStyle().layers) {
                if (type === 'symbol') {
                    gl.setLayoutProperty(id, 'visibility', 'none');
                }
            }
        };

        if (gl.isStyleLoaded()) {
            hideSymbols();
        } else {
            gl.once('load', hideSymbols);
        }

        return () => {
            leaflet.attributionControl.removeAttribution(BASEMAP_ATTRIBUTION);
            layer.remove();
        };
    }, [leaflet]);

    return null;
}

function FitTrip({ map }: { map: TripMapData }) {
    const leaflet = useMap();

    // Re-fit only when the selected trip changes, not on each poll.
    useEffect(() => {
        const points: [number, number][] = [...map.path];

        if (map.stop) {
            points.push([map.stop.lat, map.stop.lng]);
        }

        if (map.bus) {
            points.push([map.bus.lat, map.bus.lng]);
        }

        if (points.length > 0) {
            leaflet.fitBounds(points, { padding: [24, 24] });
        }
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [map.tripFeedId]);

    return null;
}

export default function TripMap({ map }: { map: TripMapData }) {
    const color = map.color || DEFAULT_COLOR;

    return (
        <MapContainer center={[-27.59, -48.55]} zoom={13} className="h-full w-full">
            <VectorBasemap />
            {map.path.length > 0 && <Polyline positions={map.path} pathOptions={{ color, weight: 6 }} />}
            {map.stop && (
                <CircleMarker
                    center={[map.stop.lat, map.stop.lng]}
                    radius={9}
                    pathOptions={{ color: '#fff', weight: 3, fillColor: '#18181b', fillOpacity: 1 }}
                />
            )}
            {map.bus && (
                <Marker position={[map.bus.lat, map.bus.lng]} icon={busIcon(color, map.bus.heading)}>
                    <Tooltip direction="top" offset={[0, -12]} permanent>
                        há {map.bus.ageSeconds} s
                    </Tooltip>
                </Marker>
            )}
            <FitTrip map={map} />
        </MapContainer>
    );
}
