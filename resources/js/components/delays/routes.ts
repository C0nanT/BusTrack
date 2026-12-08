import type { Network } from '../../types';

export interface RouteOption {
    route: string;
    network: Network;
}

/** A route number alone repeats across networks, so the network is part of its identity. */
export const routeKey = ({ route, network }: RouteOption) => `${network}:${route}`;

export const routeLabel = ({ route, network }: RouteOption) =>
    network === 'metropolitan' ? `Linha ${route} (metropolitana)` : `Linha ${route}`;
