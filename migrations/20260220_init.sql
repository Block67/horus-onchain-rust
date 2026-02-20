-- Initial Schema for HORUS ONCHAIN

CREATE TABLE blocks (
    height INT PRIMARY KEY,
    hash TEXT NOT NULL UNIQUE,
    timestamp TIMESTAMPTZ NOT NULL
);

CREATE TABLE transactions (
    txid TEXT PRIMARY KEY,
    block_hash TEXT REFERENCES blocks(hash) ON DELETE CASCADE,
    value_btc DOUBLE PRECISION NOT NULL,
    fee_sat BIGINT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE whale_alerts (
    id SERIAL PRIMARY KEY,
    txid TEXT NOT NULL,
    value_btc DOUBLE PRECISION NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL,
    clustering_hint TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE network_stats (
    date DATE PRIMARY KEY,
    avg_fee_sat BIGINT,
    mempool_size_mb INT,
    hashrate_ehs DOUBLE PRECISION,
    taproot_adoption_rate DOUBLE PRECISION
);

CREATE INDEX idx_transactions_block_hash ON transactions(block_hash);
CREATE INDEX idx_whale_alerts_timestamp ON whale_alerts(timestamp);
