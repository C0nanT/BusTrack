use app::models::Network;

#[test]
fn each_network_is_one_project_of_the_source() {
    assert_eq!(Network::Sim.project_id(), 332);
    assert_eq!(Network::Metropolitan.project_id(), 625);
    assert_eq!(Network::of_project(625), Some(Network::Metropolitan));
    assert_eq!(Network::of_project(332), Some(Network::Sim));
    assert_eq!(Network::of_project(1), None);
}
