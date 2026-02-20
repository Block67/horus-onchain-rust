pub mod sync;

use tracing::{info, error};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use horus_core::db;
use bitcoincore_rpc::{Auth, Client, RpcApi};
use std::env;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new("info"))
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Initializing HORUS Indexer...");

    // Database connection
    let pool = db::establish_connection().await;
    info!("Database connection established.");

    // Bitcoin RPC Client
    let rpc_url = env::var("BITCOIN_RPC_URL").expect("BITCOIN_RPC_URL must be set");
    let rpc_user = env::var("BITCOIN_RPC_USER").expect("BITCOIN_RPC_USER must be set");
    let rpc_pass = env::var("BITCOIN_RPC_PASS").expect("BITCOIN_RPC_PASS must be set");

    let rpc = Client::new(&rpc_url, Auth::UserPass(rpc_user, rpc_pass))
        .expect("Failed to create Bitcoin RPC client");

    // Indexing loop
    loop {
        match sync::sync_blocks(&rpc, &pool).await {
            Ok(_) => (),
            Err(e) => error!("Indexer Error: {}", e),
        }
        
        tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
    }
}
