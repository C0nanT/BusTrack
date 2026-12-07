use laravel::testing::prelude::*;

#[laravel::test]
async fn the_web_app_manifest_installs_bustrack_as_a_standalone_app(app: Application) {
    app.get("/manifest.webmanifest").await.assert_ok().assert_json(json!({
        "name": "BusTrack",
        "short_name": "BusTrack",
        "start_url": "/",
        "display": "standalone",
    }));
}

#[laravel::test]
async fn the_app_icons_referenced_by_the_manifest_are_served(app: Application) {
    app.get("/icons/icon-192.png").await.assert_ok();
    app.get("/icons/icon-512.png").await.assert_ok();
}
