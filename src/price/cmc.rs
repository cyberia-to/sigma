use rust_decimal::Decimal;
use std::path::PathBuf;
use std::str::FromStr;
use tokio::sync::mpsc;

use super::coingecko::PriceData;

fn config_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".sigma")
}

fn load_cmc_api_key() -> Option<String> {
    let path = config_dir().join("config.json");
    let data = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&data).ok()?;
    v.get("cmc_api_key").and_then(|k| k.as_str()).map(|s| s.to_string())
}

/// symbol -> CMC slug
fn symbol_to_cmc_slug(symbol: &str) -> Option<&'static str> {
    match symbol {
        _ => None,
    }
}

pub fn get_cmc_symbols(symbols: &[String]) -> Vec<String> {
    symbols
        .iter()
        .filter(|s| symbol_to_cmc_slug(s).is_some())
        .cloned()
        .collect()
}

pub async fn fetch_cmc_prices(
    symbols: &[String],
    eth_usd: Decimal,
    tx: &mpsc::Sender<Result<Vec<PriceData>, String>>,
) {
    if symbols.is_empty() || eth_usd == Decimal::ZERO {
        return;
    }

    let api_key = match load_cmc_api_key() {
        Some(k) => k,
        None => return,
    };

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
    {
        Ok(c) => c,
        Err(_) => return,
    };

    let slugs: Vec<&str> = symbols
        .iter()
        .filter_map(|s| symbol_to_cmc_slug(s))
        .collect();

    let url = format!(
        "https://pro-api.coinmarketcap.com/v1/cryptocurrency/quotes/latest?slug={}&convert=USD",
        slugs.join(",")
    );

    let response = match client
        .get(&url)
        .header("X-CMC_PRO_API_KEY", &api_key)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            let _ = tx.try_send(Err(format!("CMC: {}", e)));
            return;
        }
    };

    if !response.status().is_success() {
        let _ = tx.try_send(Err(format!("CMC: {}", response.status())));
        return;
    }

    let data: serde_json::Value = match response.json().await {
        Ok(d) => d,
        Err(e) => {
            let _ = tx.try_send(Err(format!("CMC JSON: {}", e)));
            return;
        }
    };

    let mut results = Vec::new();

    if let Some(entries) = data.get("data").and_then(|d| d.as_object()) {
        for (_id, coin) in entries {
            let symbol = match coin.get("symbol").and_then(|s| s.as_str()) {
                Some(s) => s,
                None => continue,
            };

            let usd = coin
                .get("quote")
                .and_then(|q| q.get("USD"))
                .and_then(|u| u.get("price"))
                .and_then(|p| p.as_f64())
                .unwrap_or(0.0);

            if usd <= 0.0 {
                continue;
            }

            if let Ok(usd_dec) = Decimal::from_str(&usd.to_string()) {
                let eth_dec = usd_dec / eth_usd;
                results.push(PriceData {
                    symbol: symbol.to_string(),
                    eth: eth_dec,
                    usd: usd_dec,
                });
            }
        }
    }

    if !results.is_empty() {
        let _ = tx.try_send(Ok(results));
    }
}
