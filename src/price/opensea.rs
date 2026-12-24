use rust_decimal::Decimal;
use std::path::PathBuf;
use std::str::FromStr;
use tokio::sync::mpsc;

use super::coingecko::PriceData;

fn load_opensea_api_key() -> Option<String> {
    let path = dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".sigma")
        .join("config.json");
    let data = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&data).ok()?;
    v.get("opensea_api_key").and_then(|k| k.as_str()).map(|s| s.to_string())
}

/// symbol -> OpenSea collection slug
fn symbol_to_opensea_slug(symbol: &str) -> Option<&'static str> {
    match symbol {
        "LAND" => Some("decentraland"),
        "AZP" => Some("urbit-id-star"),
        _ => None,
    }
}

/// Collections priced by what they sold for, not by the lowest ask. An Urbit
/// star is asked 0.38 ETH and sells at 0.15 (audit/urbit-2026-12-20.md): its
/// floor is a price nobody pays.
fn priced_by_sales(symbol: &str) -> bool {
    symbol == "AZP"
}

/// The price of one piece in ETH from the collection's stats:
/// `{"total": {"floor_price": 0.38}, "intervals": [{"interval": "thirty_day",
/// "sales": 6, "volume": 0.889}, …]}`. For a collection priced by its sales,
/// the mean of the last thirty days' sales when there were any; the floor
/// otherwise, and for every other collection.
fn price_eth(symbol: &str, data: &serde_json::Value) -> Option<f64> {
    let floor = data.get("total").and_then(|t| t.get("floor_price")).and_then(|p| p.as_f64());
    let sold = data
        .get("intervals")
        .and_then(|i| i.as_array())
        .and_then(|i| i.iter().find(|x| x.get("interval").and_then(|n| n.as_str()) == Some("thirty_day")))
        .and_then(|x| {
            let sales = x.get("sales")?.as_f64()?;
            let volume = x.get("volume")?.as_f64()?;
            (sales > 0.0 && volume > 0.0).then(|| volume / sales)
        });
    let price = if priced_by_sales(symbol) { sold.or(floor) } else { floor };
    price.filter(|p| *p > 0.0)
}

pub fn get_opensea_symbols(symbols: &[String]) -> Vec<String> {
    symbols
        .iter()
        .filter(|s| symbol_to_opensea_slug(s).is_some())
        .cloned()
        .collect()
}

pub async fn fetch_opensea_prices(
    symbols: &[String],
    eth_usd: Decimal,
    tx: &mpsc::Sender<Result<Vec<PriceData>, String>>,
) {
    if symbols.is_empty() || eth_usd == Decimal::ZERO {
        return;
    }

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
    {
        Ok(c) => c,
        Err(_) => return,
    };

    let api_key = load_opensea_api_key();

    let mut results = Vec::new();

    for symbol in symbols {
        let slug = match symbol_to_opensea_slug(symbol) {
            Some(s) => s,
            None => continue,
        };

        let url = format!(
            "https://api.opensea.io/api/v2/collections/{}/stats",
            slug
        );

        let mut req = client
            .get(&url)
            .header("Accept", "application/json");
        if let Some(ref key) = api_key {
            req = req.header("x-api-key", key);
        }

        let response = match req
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                let _ = tx.try_send(Err(format!("OpenSea {}: {}", symbol, e)));
                continue;
            }
        };

        if !response.status().is_success() {
            let _ = tx.try_send(Err(format!("OpenSea {}: {}", symbol, response.status())));
            continue;
        }

        let data: serde_json::Value = match response.json().await {
            Ok(d) => d,
            Err(_) => continue,
        };

        let floor_eth = match price_eth(symbol, &data) {
            Some(p) => p,
            None => continue,
        };

        let usd = floor_eth * eth_usd.to_string().parse::<f64>().unwrap_or(0.0);

        if let (Ok(eth_dec), Ok(usd_dec)) = (
            Decimal::from_str(&floor_eth.to_string()),
            Decimal::from_str(&usd.to_string()),
        ) {
            results.push(PriceData {
                symbol: symbol.clone(),
                eth: eth_dec,
                usd: usd_dec,
            });
        }

        // Small delay between requests to avoid rate limiting
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }

    if !results.is_empty() {
        let _ = tx.try_send(Ok(results));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_star_is_priced_by_its_sales_and_land_by_its_floor() {
        let stats = json!({
            "total": { "floor_price": 0.3798 },
            "intervals": [
                { "interval": "one_day", "sales": 0, "volume": 0.0 },
                { "interval": "thirty_day", "sales": 6, "volume": 0.889 },
            ],
        });
        assert!((price_eth("AZP", &stats).unwrap() - 0.889 / 6.0).abs() < 1e-12);
        assert_eq!(price_eth("LAND", &stats), Some(0.3798));
        // A month without a sale leaves the floor.
        let quiet = json!({ "total": { "floor_price": 0.3798 }, "intervals": [{ "interval": "thirty_day", "sales": 0, "volume": 0.0 }] });
        assert_eq!(price_eth("AZP", &quiet), Some(0.3798));
        assert_eq!(price_eth("AZP", &json!({ "errors": ["unauthorized"] })), None);
    }
}
