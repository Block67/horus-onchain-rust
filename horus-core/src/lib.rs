use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Block {
    pub height: i32,
    pub hash: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Transaction {
    pub txid: String,
    pub block_hash: String,
    pub value_btc: f64,
    pub fee_sat: i64,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct WhaleAlert {
    pub id: i32,
    pub txid: String,
    pub value_btc: f64,
    pub timestamp: DateTime<Utc>,
    pub clustering_hint: Option<String>,
}

pub mod db {
    use sqlx::postgres::PgPoolOptions;
    use sqlx::PgPool;
    use std::env;

    pub async fn establish_connection() -> PgPool {
        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set");
        PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
            .expect("Failed to create pool")
    }
}
