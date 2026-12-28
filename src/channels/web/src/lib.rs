use std::sync::Arc;

use axum::{Router, extract::Path, routing::get};
use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{RouterBuilderDiscoverExt, module_router, tower::TowerService},
};
use topcoat_asset::{Bundler, BundlerConfig};

use crate::{domain::service::Service, ledger::Ledger};

pub mod domain;
pub mod ledger;
pub mod routes;
pub mod store;
pub mod ui;

/// Builds the full application router: the Topcoat pages plus the legacy
/// ledger routes.
pub fn router(service: Arc<Service>) -> Router {
    let topcoat_router = module_router!()
        .discover()
        .with(service)
        .assets(bundle_assets())
        .build();

    Router::new()
        .route("/d/{acc_id}/{amount}", get(deposit))
        .route("/w/{acc_id}/{amount}", get(withdraw))
        .route("/t/{to_acc}/{from_acc}/{amount}", get(transfer))
        .fallback_service(TowerService::new(topcoat_router))
}

/// Scans the running executable for `asset!` calls and writes the bundle to
/// `assets/` next to it, replacing the need for the `topcoat` CLI.
fn bundle_assets() -> AssetBundle {
    let exe = std::env::current_exe().unwrap();
    let binary = std::fs::read(&exe).unwrap();
    let out_dir = exe.parent().unwrap().join("assets");
    Bundler::new(&BundlerConfig::new().cache_dir(exe.parent().unwrap().join("assets-cache")))
        .bundle(&binary, &out_dir)
        .unwrap();
    AssetBundle::load_dir(out_dir).unwrap()
}

async fn deposit(Path((acc_id, amount)): Path<(i32, f64)>) {
    let mut ledger = Ledger::new().unwrap();
    ledger.deposit(acc_id, amount).unwrap();
}

async fn withdraw(Path((acc_id, amount)): Path<(i32, f64)>) {
    let mut ledger = Ledger::new().unwrap();
    ledger.withdraw(acc_id, amount).unwrap();
}

async fn transfer(Path((from_acc, to_acc, amount)): Path<(i32, i32, f64)>) {
    let mut ledger = Ledger::new().unwrap();
    ledger.transfer((from_acc, to_acc), amount).unwrap();
}
