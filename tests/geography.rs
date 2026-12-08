use app::services::mobilibus::{distance_metres, tile_of, tiles_around};

#[test]
fn a_point_is_on_the_tile_the_source_listed_it_in() {
    assert_eq!(tile_of(-27.598409, -48.578141), (5981, 9499));
}

#[test]
fn two_stops_across_the_sidewalk_are_a_few_metres_apart() {
    let distance = distance_metres((-27.598409, -48.578141), (-27.59844374, -48.57813388));
    assert!((3.0..5.0).contains(&distance), "{distance}");
}

#[test]
fn a_point_in_the_middle_of_a_tile_needs_only_that_tile() {
    assert_eq!(tiles_around((-27.598409, -48.578141), 150.0), vec![(5981, 9499)]);
}

#[test]
fn a_point_by_the_edge_reaches_into_the_neighbouring_tile() {
    // Tile column 5981 starts at this longitude.
    let west_edge = 5981.0 / 16384.0 * 360.0 - 180.0;
    let tiles = tiles_around((-27.598409, west_edge + 0.0005), 150.0);
    assert_eq!(tiles, vec![(5980, 9499), (5981, 9499)]);
}
