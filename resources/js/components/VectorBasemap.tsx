import 'leaflet/dist/leaflet.css';
import 'maplibre-gl/dist/maplibre-gl.css';

import { maplibreGL } from '@maplibre/maplibre-gl-leaflet';
import { setWorkerUrl } from 'maplibre-gl';
import workerUrl from 'maplibre-gl/dist/maplibre-gl-worker.mjs?url';
import { useEffect } from 'react';
import { useMap } from 'react-leaflet';

// Bundling breaks MapLibre's guess of where its worker file lives, so point it at the emitted asset.
setWorkerUrl(workerUrl);

const BASEMAP_STYLE = 'https://tiles.openfreemap.org/styles/positron';
const BASEMAP_ATTRIBUTION =
    '<a href="https://openfreemap.org" target="_blank">OpenFreeMap</a> © <a href="https://www.openmaptiles.org/" target="_blank">OpenMapTiles</a> Data from <a href="https://www.openstreetmap.org/copyright" target="_blank">OpenStreetMap</a>';

export default function VectorBasemap() {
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
