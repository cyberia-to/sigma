use rust_decimal::Decimal;
use std::str::FromStr;
use tokio::sync::mpsc;

use super::coingecko::PriceData;

/// Fiat currencies: hardcoded USD=1, fetch forex rates for others
pub async fn fetch_fiat_prices(
    symbols: &[String],
    eth_usd: Decimal,
    tx: &mpsc::Sender<Result<Vec<PriceData>, String>>,
) {
    if symbols.is_empty() || eth_usd == Decimal::ZERO {
        return;
    }

    let mut results = Vec::new();

    for symbol in symbols {
        match symbol.as_str() {
            "USD" => {
                // 1 USD = 1 USD
                let price_eth = Decimal::ONE / eth_usd;
                results.push(PriceData {
                    symbol: "USD".to_string(),
                    eth: price_eth,
                    usd: Decimal::ONE,
                });
            }
            "USDT" | "USDC" => {
                let price_eth = Decimal::ONE / eth_usd;
                results.push(PriceData {
                    symbol: symbol.clone(),
                    eth: price_eth,
                    usd: Decimal::ONE,
                });
            }
            "IDR" | "EUR" => {
                if let Some(rate) = fetch_forex_rate(symbol).await {
                    // rate = how many units of this currency per 1 USD
                    let usd_per_unit = Decimal::ONE / rate;
                    let eth_per_unit = usd_per_unit / eth_usd;
                    results.push(PriceData {
                        symbol: symbol.clone(),
                        eth: eth_per_unit,
                        usd: usd_per_unit,
                    });
                }
            }
            _ => {}
        }
    }

    if !results.is_empty() {
        let _ = tx.try_send(Ok(results));
    }
}

pub fn get_fiat_symbols(symbols: &[String]) -> Vec<String> {
    symbols
        .iter()
        .filter(|s| matches!(s.as_str(), "USD" | "USDT" | "USDC" | "IDR" | "EUR"))
        .cloned()
        .collect()
}

/// Fetch USD/currency rate from free API
async fn fetch_forex_rate(currency: &str) -> Option<Decimal> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .ok()?;

    let url = "https://open.er-api.com/v6/latest/USD";
    let response = client.get(url).send().await.ok()?;

    if !response.status().is_success() {
        return None;
    }

    let data: serde_json::Value = response.json().await.ok()?;
    let rate = data
        .get("rates")
        .and_then(|r| r.get(currency))
        .and_then(|v| v.as_f64())?;

    Decimal::from_str(&rate.to_string()).ok()
}
