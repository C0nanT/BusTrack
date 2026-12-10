import MapPanel from '../../components/MapPanel';
import Page from '../../components/Page';
import { ArrivalRow, type Arrival } from '../../components/StopBoard';
import { hideLine } from '../../components/hiddenLines';
import { empty, list, notice } from '../../components/styles';
import { useTripMap } from '../../components/useTripMap';
import { tripKey, type Network, type TripMap } from '../../types';

interface StopArrival extends Arrival {
    stopId: number;
    stopName: string;
}

interface Props {
    /** The soonest buses of every stop heading to TICEN, in one list. */
    arrivals: StopArrival[];
    failures: { stopName: string; network: Network; lastSuccessAt: string | null }[];
    map: TripMap | null;
}

export default function Index({ arrivals, failures, map }: Props) {
    const { selected, colors, select, refreshButton } = useTripMap(map, 'arrivals');

    return (
        <Page title="TICEN" aside={refreshButton}>
            <div className="flex flex-col gap-6">
                {map && <MapPanel map={map} />}

                {failures.map((failure) => (
                    <p key={`${failure.stopName}:${failure.network}`} role="alert" className={notice}>
                        {failure.stopName}: {failure.network === 'sim' ? 'SIM' : 'Metropolitanas'} sem dados
                        {failure.lastSuccessAt && ` desde ${failure.lastSuccessAt.replace(':', 'h')}`}
                    </p>
                ))}

                {arrivals.length === 0 ? (
                    <p className={empty}>Nenhum ônibus previsto para o TICEN.</p>
                ) : (
                    <ol className={list}>
                        {arrivals.map((arrival, index) => {
                            const key = tripKey(arrival.network, arrival.tripFeedId);

                            return (
                                <ArrivalRow
                                    key={`${arrival.stopId}:${key}`}
                                    arrival={arrival}
                                    place={arrival.stopName}
                                    next={index === 0}
                                    selected={key === selected}
                                    busColor={colors[key]}
                                    onSelect={() => select(arrival.network, arrival.tripFeedId)}
                                    onHide={() => hideLine(arrival.stopId, arrival.network, arrival.routeShortName)}
                                />
                            );
                        })}
                    </ol>
                )}
            </div>
        </Page>
    );
}
