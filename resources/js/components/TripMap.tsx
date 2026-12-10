import L from 'leaflet';
import { useEffect } from 'react';
import { CircleMarker, MapContainer, Marker, Pane, Polyline, Tooltip, useMap } from 'react-leaflet';

import { busColors, tripKey, type Bus, type TripMap as TripMapData } from '../types';
import VectorBasemap from './VectorBasemap';

const DEFAULT_COLOR = '#2563eb';

const busIcon = (color: string, heading: number, size: number) =>
    L.divIcon({
        className: '',
        iconSize: [size, size],
        iconAnchor: [size / 2, size / 2],
        html: `<svg width="${size}" height="${size}" viewBox="0 0 28 28" style="transform:rotate(${heading}deg)"><path d="M14 2 L24 25 L14 19 L4 25 Z" fill="${color}" stroke="#fff" stroke-width="2" stroke-linejoin="round"/></svg>`,
    });

function FitTrip({ map }: { map: TripMapData }) {
    const leaflet = useMap();

    // Re-fit only when the selected trip changes, not on each poll.
    useEffect(() => {
        const points: [number, number][] = [...map.path];

        if (map.stop) {
            points.push([map.stop.lat, map.stop.lng]);
        }

        for (const stop of map.stops) {
            points.push([stop.lat, stop.lng]);
        }

        for (const bus of map.buses) {
            points.push([bus.lat, bus.lng]);
        }

        if (points.length > 0) {
            leaflet.fitBounds(points, { padding: [24, 24] });
        }
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [map.network, map.tripFeedId]);

    return null;
}

export default function TripMap({ map }: { map: TripMapData }) {
    const color = map.color || DEFAULT_COLOR;
    const colors = busColors(map.buses);
    const isSelected = (bus: Bus) => bus.network === map.network && bus.tripFeedId === map.tripFeedId;

    return (
        <MapContainer
            center={[-27.59, -48.55]}
            zoom={13}
            // Gentler wheel: fractional zoom steps, and more scrolling per level than Leaflet's 60 px.
            zoomSnap={0.25}
            zoomDelta={0.5}
            wheelPxPerZoomLevel={180}
            className="h-full w-full"
        >
            <VectorBasemap />
            {map.path.length > 0 && (
                <Polyline
                    positions={map.path}
                    pathOptions={{ color, weight: 6, opacity: map.buses.length > 0 ? 0.3 : 1 }}
                />
            )}
            {/* Longest first, so a nearer bus on the same route draws over the shared stretch. */}
            {[...map.buses]
                .filter((bus) => !isSelected(bus))
                .sort((a, b) => b.path.length - a.path.length)
                .map(
                    (bus) =>
                        bus.path.length > 1 && (
                            <Polyline
                                key={tripKey(bus.network, bus.tripFeedId)}
                                positions={bus.path}
                                pathOptions={{ color: colors[tripKey(bus.network, bus.tripFeedId)], weight: 4 }}
                            />
                        ),
                )}
            {/* Own panes above the overlay pane (400) and below markers (600): the selected bus's path stays over
                every other one whatever order they were drawn in, and the stop stays over it. */}
            <Pane name="selected-path" style={{ zIndex: 450 }}>
                {map.buses.map(
                    (bus) =>
                        isSelected(bus) &&
                        bus.path.length > 1 && (
                            <Polyline
                                key={tripKey(bus.network, bus.tripFeedId)}
                                positions={bus.path}
                                pathOptions={{ color: colors[tripKey(bus.network, bus.tripFeedId)], weight: 7 }}
                            />
                        ),
                )}
            </Pane>
            <Pane name="stop" style={{ zIndex: 460 }}>
                {map.stops.map((stop) => (
                    <CircleMarker
                        key={`${stop.lat},${stop.lng}`}
                        center={[stop.lat, stop.lng]}
                        radius={9}
                        pathOptions={{ color: '#fff', weight: 3, fillColor: '#18181b', fillOpacity: 1 }}
                    />
                ))}
                {map.stop && (
                    <CircleMarker
                        center={[map.stop.lat, map.stop.lng]}
                        radius={9}
                        pathOptions={{ color: '#fff', weight: 3, fillColor: '#18181b', fillOpacity: 1 }}
                    />
                )}
            </Pane>
            {map.buses.map((bus) => {
                const selected = isSelected(bus);

                return (
                    <Marker
                        key={tripKey(bus.network, bus.tripFeedId)}
                        position={[bus.lat, bus.lng]}
                        icon={busIcon(colors[tripKey(bus.network, bus.tripFeedId)], bus.heading, selected ? 34 : 26)}
                        zIndexOffset={selected ? 1000 : 0}
                    >
                        <Tooltip direction="top" offset={[0, -12]} permanent>
                            <span style={{ color: colors[tripKey(bus.network, bus.tripFeedId)] }} className="font-bold">
                                {bus.routeShortName}
                            </span>{' '}
                            · há {bus.ageSeconds} s
                        </Tooltip>
                    </Marker>
                );
            })}
            <FitTrip map={map} />
        </MapContainer>
    );
}
