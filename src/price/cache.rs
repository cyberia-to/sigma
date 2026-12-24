use anyhow::Result;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceEntry {
    pub eth: Decimal,
    pub usd: Decimal,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Default)]
pub struct PriceCache {
    pub prices: HashMap<String, PriceEntry>, // symbol -> price
}

impl PriceCache {
    pub fn cache_path() -> PathBuf {
        let dir = dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".sigma");
        std::fs::create_dir_all(&dir).ok();
        dir.join("price_cache.json")
    }

    pub fn load_from_disk() -> Self {
        let path = Self::cache_path();
        if let Ok(data) = std::fs::read_to_string(&path) {
            if let Ok(prices) = serde_json::from_str(&data) {
                return PriceCache { prices };
            }
        }
        PriceCache::default()
    }

    pub fn save_to_disk(&self) -> Result<()> {
        let path = Self::cache_path();
        let json = serde_json::to_string_pretty(&self.prices)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    pub fn get_price_eth(&self, symbol: &str) -> Option<Decimal> {
        self.prices.get(symbol).map(|e| e.eth)
    }

    pub fn get_eth_usd(&self) -> Decimal {
        self.prices
            .get("ETH")
            .map(|e| e.usd)
            .unwrap_or(Decimal::ZERO)
    }

    pub fn update(&mut self, symbol: String, eth: Decimal, usd: Decimal) {
        self.prices.insert(
            symbol,
            PriceEntry {
                eth,
                usd,
                updated_at: chrono::Utc::now(),
            },
        );
    }
}
