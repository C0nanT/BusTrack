mod common;

use app::models::{Network, Stop};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_metropolitan_headsign_containing_the_destination_matches_regardless_of_accents_and_case(_app: Application) {
    let stop = create!(Stop::factory() { metropolitan_destination: " FLORIANOPOLIS " })
        .await
        .unwrap();

    assert!(stop.heads_to(Network::Metropolitan, "Aririu/Florianópolis via Ponte do Imaruim"));
    assert!(!stop.heads_to(Network::Metropolitan, "Aririu/Palhoça"));
}
