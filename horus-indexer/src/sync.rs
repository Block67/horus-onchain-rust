use bitcoincore_rpc::{Client, RpcApi};
use sqlx::{PgPool, Postgres};
use tracing::{info, error};
use horus_core::{Block, Transaction, WhaleAlert};
use chrono::Utc;

pub async fn sync_blocks(rpc: &Client, pool: &PgPool) -> Result<(), Box<dyn std::error::Error>> {
    // 1. Get current tip from DB
    let last_height: i32 = sqlx::query_scalar("SELECT COALESCE(MAX(height), -1) FROM blocks")
        .fetch_one(pool)
        .await?;

    // 2. Get current tip from Node
    let node_height = rpc.get_block_count()? as i32;

    if last_height >= node_height {
        return Ok(());
    }

    info!("Syncing blocks from {} to {}", last_height + 1, node_height);

    for height in (last_height + 1)..=node_height {
        let block_hash = rpc.get_block_hash(height as u64)?;
        let block = rpc.get_block(&block_hash)?;
        
        // Insert Block
        sqlx::query("INSERT INTO blocks (height, hash, timestamp) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
            .bind(height)
            .bind(block_hash.to_string())
            .bind(Utc::now()) // Simplified for now, should use block.header.time
            .execute(pool)
            .await?;

        for tx in block.txdata {
            let txid = tx.compute_txid().to_string();
            let mut total_value_sat: u64 = 0;
            for output in &tx.output {
                total_value_sat += output.value.to_sat();
            }
            
            let value_btc = total_value_sat as f64 / 100_000_000.0;
            
            // Insert Transaction
            sqlx::query("INSERT INTO transactions (txid, block_hash, value_btc, fee_sat) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING")
                .bind(&txid)
                .bind(block_hash.to_string())
                .bind(value_btc)
                .bind(0i64) // Fee calculation requires input values
                .execute(pool)
                .await?;

            // Whale Alert (> 50 BTC)
            if value_btc >= 50.0 {
                info!("🚨 WHALE ALERT: {} BTC moved in tx {}", value_btc, txid);
                let alert = WhaleAlert {
                    id: 0, // DB will assign
                    txid: txid.clone(),
                    value_btc,
                    timestamp: Utc::now(),
                    clustering_hint: None,
                };

                // Persist to DB
                sqlx::query("INSERT INTO whale_alerts (txid, value_btc, timestamp) VALUES ($1, $2, $3)")
                    .bind(&txid)
                    .bind(value_btc)
                    .bind(alert.timestamp)
                    .execute(pool)
                    .await?;

                // Publish to Redis
                if let Ok(mut con) = redis::Client::open(std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1/".to_string()))?
                    .get_async_connection().await 
                {
                    let payload = serde_json::to_string(&alert).unwrap_or_default();
                    let _: () = redis::cmd("PUBLISH")
                        .arg("whale-alerts")
                        .arg(payload)
                        .query_async(&mut con)
                        .await
                        .unwrap_or_default();
                }
            }
        }
        
        info!("Indexed block #{} ({} transactions)", height, block.txdata.len());
    }

    Ok(())
}
