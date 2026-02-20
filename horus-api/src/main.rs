use axum::{
    routing::get,
    response::Json,
    Router,
    extract::{State, ws::{WebSocket, WebSocketUpgrade, Message}},
};
use serde::{Serialize, Deserialize};
use horus_core::{db, WhaleAlert};
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use sqlx::PgPool;
use tokio::sync::broadcast;
use redis::AsyncCommands;
use futures_util::{StreamExt, SinkExt};

#[derive(Clone)]
struct AppState {
    pool: PgPool,
    tx: broadcast::Sender<String>,
}

#[derive(Serialize)]
struct APIStatus {
    status: String,
    version: String,
    network: String,
    database: String,
    indexed_height: i32,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new("info"))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting HORUS API...");

    // Database connection
    let pool = db::establish_connection().await;

    // Broadcast channel for WebSockets
    let (tx, _rx) = broadcast::channel::<String>(100);

    let state = AppState {
        pool,
        tx: tx.clone(),
    };

    // Spawn Redis Subscriber Task
    let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1/".to_string());
    tokio::spawn(async move {
        let client = redis::Client::open(redis_url).unwrap();
        let mut con = client.get_async_connection().await.unwrap();
        let mut pubsub = con.into_pubsub();
        pubsub.subscribe("whale-alerts").await.unwrap();

        let mut stream = pubsub.on_message();
        while let Some(msg) = stream.next().await {
            let payload: String = msg.get_payload().unwrap_or_default();
            let _ = tx.send(payload);
        }
    });

    // Build our application with routes
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/v1/stats", get(get_stats))
        .route("/v1/whales", get(get_whales))
        .route("/ws/pulse", get(ws_handler))
        .with_state(state);

    // Run it with hyper
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check(State(state): State<AppState>) -> &'static str {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => "HORUS_CORE_ONLINE",
        Err(_) => "HORUS_CORE_DB_LOCKED",
    }
}

async fn get_stats(State(state): State<AppState>) -> Json<APIStatus> {
    let height: i32 = sqlx::query_scalar("SELECT COALESCE(MAX(height), 0) FROM blocks")
        .fetch_one(&state.pool)
        .await
        .unwrap_or(0);

    Json(APIStatus {
        status: "RUNNING".to_string(),
        version: "0.1.0".to_string(),
        network: "bitcoin_mainnet".to_string(),
        database: "CONNECTED".to_string(),
        indexed_height: height,
    })
}

async fn get_whales(State(state): State<AppState>) -> Json<Vec<WhaleAlert>> {
    let whales = sqlx::query_as::<_, WhaleAlert>(
        "SELECT id, txid, value_btc, timestamp, clustering_hint FROM whale_alerts ORDER BY timestamp DESC LIMIT 50"
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    Json(whales)
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl axum::response::IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, _receiver) = socket.split();
    let mut rx = state.tx.subscribe();

    while let Ok(msg) = rx.recv().await {
        if sender.send(Message::Text(msg)).await.is_err() {
            break;
        }
    }
}
