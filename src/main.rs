mod app;
mod exercises;
mod highlight;
mod instruction;
mod outline;
mod playground;
mod sandbox;
mod terminal;

use std::env;

use tokio::net::TcpListener;
use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{Router, RouterBuilderDirectoryExt, RouterBuilderDiscoverExt},
    runtime::RuntimeLayer,
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_max_level(tracing::Level::INFO).init();

    let router = Router::builder()
        .discover()
        .assets(AssetBundle::load().expect("the asset bundle is missing"))
        .public_dir("./public")
        .layer(RuntimeLayer::new())
        .build();
    tokio::spawn(sandbox::sweep_sessions());

    // `IP` is the variable the Railway service already sets; `HOST` is Topcoat's.
    let host = env::var("HOST")
        .or_else(|_| env::var("IP"))
        .unwrap_or_else(|_| "127.0.0.1".into());
    let port = env::var("PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok())
        .unwrap_or(3000);
    let listener = TcpListener::bind((host.as_str(), port))
        .await
        .expect("failed to bind the listener");
    tracing::info!("listening on http://{host}:{port}");
    topcoat::serve(listener, router).await.expect("server failed");
}
