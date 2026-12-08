import 'leaflet/dist/leaflet.css';

import L from 'leaflet';
import { useEffect } from 'react';
import { CircleMarker, MapContainer, Marker, Polyline, TileLayer, Tooltip, useMap } from 'react-leaflet';

import type { TripMap as TripMapData } from '../types';

const DEFAULT_COLOR = '#2563eb';

const busIcon = (color: string, heading: number) =>
    L.divIcon({
        className: '',
        iconSize: [28, 28],
        iconAnchor: [14, 14],
        html: `<svg width="28" height="28" viewBox="0 0 28 28" style="transform:rotate(${heading}deg)"><path d="M14 2 L24 25 L14 19 L4 25 Z" fill="${color}" stroke="#fff" stroke-width="2" stroke-linejoin="round"/></svg>`,
    });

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
            <TileLayer
                attribution='&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors &copy; <a href="https://carto.com/attributions">CARTO</a>'
                url="https://{s}.basemaps.cartocdn.com/light_nolabels/{z}/{x}/{y}{r}.png"
                subdomains="abcd"
                maxZoom={20}
            />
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
