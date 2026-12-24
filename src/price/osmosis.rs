use rust_decimal::Decimal;
use std::str::FromStr;
use tokio::sync::mpsc;

use super::coingecko::PriceData;

/// Osmosis pool-based price sources: (symbol, pool_id, is_base_token)
/// For a 50/50 pool with token A and OSMO:
///   price_A = (osmo_amount / a_amount) * osmo_price
/// is_base_token: true if the target token is the IBC denom (not uosmo)
struct OsmosisPool {
    symbol: &'static str,
    pool_id: u64,
}

const OSMOSIS_POOLS: &[OsmosisPool] = &[
    OsmosisPool { symbol: "L1", pool_id: 732 },
];

pub fn get_osmosis_symbols(symbols: &[String]) -> Vec<String> {
    symbols
        .iter()
        .filter(|s| OSMOSIS_POOLS.iter().any(|p| p.symbol == s.as_str()))
        .cloned()
        .collect()
}

pub async fn fetch_osmosis_prices(
    symbols: &[String],
    eth_usd: Decimal,
    osmo_usd: Option<Decimal>,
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

    // Use provided OSMO price or fetch it ourselves
    let osmo_usd = match osmo_usd {
        Some(p) if p > Decimal::ZERO => p,
        _ => match fetch_osmo_price(&client).await {
            Some(p) => p,
            None => return,
        },
    };

    let mut results = Vec::new();

    for symbol in symbols {
        let pool = match OSMOSIS_POOLS.iter().find(|p| p.symbol == symbol.as_str()) {
            Some(p) => p,
            None => continue,
        };

        let url = format!(
            "https://lcd-osmosis.keplr.app/osmosis/poolmanager/v1beta1/pools/{}",
            pool.pool_id
        );

        let response = match client.get(&url).send().await {
            Ok(r) => r,
            Err(e) => {
                let _ = tx.try_send(Err(format!("Osmosis {}: {}", symbol, e)));
                continue;
            }
        };

        if !response.status().is_success() {
            continue;
        }

        let data: serde_json::Value = match response.json().await {
            Ok(d) => d,
            Err(_) => continue,
        };

        // Parse pool assets: find uosmo amount and the other token amount
        let pool_assets = match data.get("pool").and_then(|p| p.get("pool_assets")).and_then(|a| a.as_array()) {
            Some(a) => a,
            None => continue,
        };

        let mut osmo_amount: f64 = 0.0;
        let mut token_amount: f64 = 0.0;

        for asset in pool_assets {
            let denom = asset
                .get("token")
                .and_then(|t| t.get("denom"))
                .and_then(|d| d.as_str())
                .unwrap_or("");
            let amount = asset
                .get("token")
                .and_then(|t| t.get("amount"))
                .and_then(|a| a.as_str())
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0);

            if denom == "uosmo" {
                osmo_amount = amount / 1_000_000.0; // uosmo -> OSMO
            } else {
                // L1 has 18 decimals (el1)
                token_amount = amount / 1e18;
            }
        }

        if osmo_amount <= 0.0 || token_amount <= 0.0 {
            continue;
        }

        // price = (osmo_in_pool / token_in_pool) * osmo_usd_price
        let price_usd = (osmo_amount / token_amount)
            * osmo_usd.to_string().parse::<f64>().unwrap_or(0.0);
        let price_eth = price_usd / eth_usd.to_string().parse::<f64>().unwrap_or(1.0);

        if let (Ok(eth_dec), Ok(usd_dec)) = (
            Decimal::from_str(&price_eth.to_string()),
            Decimal::from_str(&price_usd.to_string()),
        ) {
            results.push(PriceData {
                symbol: symbol.clone(),
                eth: eth_dec,
                usd: usd_dec,
            });
        }
    }

    if !results.is_empty() {
        let _ = tx.try_send(Ok(results));
    }
}

async fn fetch_osmo_price(client: &reqwest::Client) -> Option<Decimal> {
    let url = "https://api.coingecko.com/api/v3/simple/price?ids=osmosis&vs_currencies=usd";
    let resp = client.get(url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let data: serde_json::Value = resp.json().await.ok()?;
    let usd = data.get("osmosis")?.get("usd")?.as_f64()?;
    Decimal::from_str(&usd.to_string()).ok()
}
