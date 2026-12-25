use anyhow::Result;
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::str::FromStr;
use tokio::sync::mpsc;

use crate::price::mapping::{coingecko_id_to_symbol, symbol_to_coingecko_id, symbol_price_multiplier};

#[derive(Debug)]
pub struct PriceData {
    pub symbol: String,
    pub eth: Decimal,
    pub usd: Decimal,
}

pub fn get_all_coingecko_ids(symbols: &[String]) -> Vec<String> {
    symbols
        .iter()
        .filter_map(|s| symbol_to_coingecko_id(s).map(|id| id.to_string()))
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect()
}

/// Fetches prices in batches, sending partial results through the channel
/// so the UI updates progressively.
/// Returns (eth_usd, osmo_usd) observed during fetching (for use by other price sources).
pub async fn fetch_prices_progressive(
    ids: &[String],
    tx: &mpsc::Sender<Result<Vec<PriceData>, String>>,
) -> (Decimal, Option<Decimal>) {
    if ids.is_empty() {
        return (Decimal::ZERO, None);
    }

    let mut eth_usd = Decimal::ZERO;
    let mut osmo_usd: Option<Decimal> = None;
    let mut zeph_eth = Decimal::ZERO;
    let mut zeph_usd = Decimal::ZERO;

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("sigma-portfolio/0.1")
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.try_send(Err(format!("{}", e)));
            return (Decimal::ZERO, None);
        }
    };

    let chunks: Vec<&[String]> = ids.chunks(30).collect();

    for (i, chunk) in chunks.iter().enumerate() {
        // 65s delay between batches to respect CoinGecko free rate limit
        if i > 0 {
            tokio::time::sleep(std::time::Duration::from_secs(65)).await;
        }

        let ids_str = chunk.join(",");
        let url = format!(
            "https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=eth,usd",
            ids_str
        );

        let response = match client.get(&url).send().await {
            Ok(r) => r,
            Err(e) => {
                let _ = tx.try_send(Err(format!("batch {}/{}: {}", i + 1, chunks.len(), e)));
                continue;
            }
        };

        let status = response.status();
        if !status.is_success() {
            let _body = response.text().await.unwrap_or_default();
            let _ = tx.try_send(Err(format!("CoinGecko {} (batch {}/{})", status, i + 1, chunks.len())));
            continue;
        }

        let resp: HashMap<String, HashMap<String, f64>> = match response.json().await {
            Ok(r) => r,
            Err(e) => {
                let _ = tx.try_send(Err(format!("JSON parse (batch {}/{}): {}", i + 1, chunks.len(), e)));
                continue;
            }
        };

        let mut results = Vec::new();
        for (id, prices) in &resp {
            if let Some(symbol) = coingecko_id_to_symbol(id) {
                let eth = prices
                    .get("eth")
                    .and_then(|v| Decimal::from_str(&v.to_string()).ok())
                    .unwrap_or(Decimal::ZERO);
                let usd = prices
                    .get("usd")
                    .and_then(|v| Decimal::from_str(&v.to_string()).ok())
                    .unwrap_or(Decimal::ZERO);

                // Capture ETH price for CMC conversion
                if symbol == "ETH" {
                    eth_usd = usd;
                }
                // Capture OSMO price for Osmosis pool calculations
                if symbol == "OSMO" && usd > Decimal::ZERO {
                    osmo_usd = Some(usd);
                }
                // Capture ZEPH price for sub-token calculation
                if symbol == "ZEPH" {
                    zeph_eth = eth;
                    zeph_usd = usd;
                }

                let mult = symbol_price_multiplier(symbol);
                results.push(PriceData {
                    symbol: symbol.to_string(),
                    eth: eth * mult,
                    usd: usd * mult,
                });
            }
        }

        let _ = tx.try_send(Ok(results));
    }

    // Fetch Zephyr sub-token prices (ZRS, ZYS are priced in ZEPH)
    if zeph_eth != Decimal::ZERO && zeph_usd != Decimal::ZERO {
        fetch_zephyr_prices(&client, tx, zeph_eth, zeph_usd).await;
    }

    (eth_usd, osmo_usd)
}

async fn fetch_zephyr_prices(
    client: &reqwest::Client,
    tx: &mpsc::Sender<Result<Vec<PriceData>, String>>,
    zeph_eth: Decimal,
    zeph_usd: Decimal,
) {
    let zeph_eth_f64: f64 = zeph_eth.to_string().parse().unwrap_or(0.0);
    let zeph_usd_f64: f64 = zeph_usd.to_string().parse().unwrap_or(0.0);

    // Fetch ZRS/ZYS rates from zeph.network
    let zeph_api = match client
        .get("https://zeph.network/api/data-ajax?days=1")
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r,
        _ => return,
    };

    let data: serde_json::Value = match zeph_api.json().await {
        Ok(d) => d,
        Err(_) => return,
    };

    // Get latest pricing_record
    let pr = match data.get("pricing_record").and_then(|v| v.as_array()) {
        Some(arr) if !arr.is_empty() => &arr[arr.len() - 1],
        _ => return,
    };

    let mut results = Vec::new();

    // ZRS: zrs_rate_spot = how many ZEPH per 1 ZRS
    if let Some(zrs_rate) = pr.get("zrs_rate_spot").and_then(|v| v.as_f64()) {
        if let (Ok(eth), Ok(usd)) = (
            Decimal::from_str(&(zrs_rate * zeph_eth_f64).to_string()),
            Decimal::from_str(&(zrs_rate * zeph_usd_f64).to_string()),
        ) {
            results.push(PriceData { symbol: "ZRS".to_string(), eth, usd });
        }
    }

    // ZYS: yield_price is in ZSD (≈ USD), not in ZEPH
    if let Some(zys_usd) = pr.get("yield_price").and_then(|v| v.as_f64()) {
        if zeph_usd_f64 > 0.0 {
            let zys_eth = zys_usd / (zeph_usd_f64 / zeph_eth_f64); // convert USD to ETH
            if let (Ok(eth), Ok(usd)) = (
                Decimal::from_str(&zys_eth.to_string()),
                Decimal::from_str(&zys_usd.to_string()),
            ) {
                results.push(PriceData { symbol: "ZYS".to_string(), eth, usd });
            }
        }
    }

    if !results.is_empty() {
        let _ = tx.try_send(Ok(results));
    }
}
