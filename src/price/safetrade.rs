use rust_decimal::Decimal;
use std::str::FromStr;
use tokio::sync::mpsc;

use super::coingecko::PriceData;

/// Every market's ticker in one answer, keyless.
const TICKERS: &str = "https://safe.trade/api/v2/trade/public/tickers";

/// symbol -> SafeTrade market. For these tokens SafeTrade is the market: the
/// aggregators either need a key or repeat its price days late.
fn symbol_to_market(symbol: &str) -> Option<&'static str> {
    match symbol {
        "XNT" => Some("xntusdt"),
        "GNK" => Some("gnkusdt"),
        "NOID" => Some("noidusdt"),
        _ => None,
    }
}

pub fn get_safetrade_symbols(symbols: &[String]) -> Vec<String> {
    symbols
        .iter()
        .filter(|s| symbol_to_market(s).is_some())
        .cloned()
        .collect()
}

/// The last trade of a market in its quote, USDT, taken as dollars:
/// `{"xntusdt": {"last": "0.17", …}, …}`. A market that never traded has no price.
fn parse_last(tickers: &serde_json::Value, market: &str) -> Option<Decimal> {
    let last = Decimal::from_str(tickers.get(market)?.get("last")?.as_str()?).ok()?;
    (last > Decimal::ZERO).then_some(last)
}

pub async fn fetch_safetrade_prices(
    symbols: &[String],
    eth_usd: Decimal,
    tx: &mpsc::Sender<Result<Vec<PriceData>, String>>,
) {
    if symbols.is_empty() || eth_usd == Decimal::ZERO {
        return;
    }

    // The exchange's front refuses HTTP/2 clients that are not browsers (403);
    // over HTTP/1.1 the public API answers anyone.
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .http1_only()
        .user_agent("sigma")
        .build()
    {
        Ok(c) => c,
        Err(_) => return,
    };

    let response = match client.get(TICKERS).header("Accept", "application/json").send().await {
        Ok(r) => r,
        Err(e) => {
            let _ = tx.try_send(Err(format!("SafeTrade: {}", e)));
            return;
        }
    };

    if !response.status().is_success() {
        let _ = tx.try_send(Err(format!("SafeTrade: {}", response.status())));
        return;
    }

    let tickers: serde_json::Value = match response.json().await {
        Ok(d) => d,
        Err(e) => {
            let _ = tx.try_send(Err(format!("SafeTrade JSON: {}", e)));
            return;
        }
    };

    let mut results = Vec::new();
    for symbol in symbols {
        let Some(market) = symbol_to_market(symbol) else { continue };
        match parse_last(&tickers, market) {
            Some(usd) => results.push(PriceData { symbol: symbol.clone(), eth: usd / eth_usd, usd }),
            None => {
                let _ = tx.try_send(Err(format!("SafeTrade {}: no last price for {}", symbol, market)));
            }
        }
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
    fn the_last_trade_is_the_price() {
        let tickers = json!({
            "xntusdt": { "id": "xntusdt", "name": "XNT/USDT", "base_unit": "xnt", "quote_unit": "usdt", "last": "0.17", "volume": "532.155867" },
            "deadusdt": { "id": "deadusdt", "last": "0.0", "volume": "0" },
        });
        assert_eq!(parse_last(&tickers, "xntusdt").unwrap().to_string(), "0.17");
        assert!(parse_last(&tickers, "deadusdt").is_none());
        assert!(parse_last(&tickers, "nonesuch").is_none());
        assert!(parse_last(&json!("404 Not Found"), "xntusdt").is_none());
    }

    #[test]
    fn only_a_mapped_symbol_is_asked() {
        let symbols = vec!["XNT".to_string(), "BTC".to_string(), "GNK".to_string()];
        assert_eq!(get_safetrade_symbols(&symbols), vec!["XNT".to_string(), "GNK".to_string()]);
    }

    /// Live diagnostic: SAFETRADE_LIVE=1 cargo test safetrade_live -- --nocapture
    #[tokio::test]
    async fn safetrade_live() {
        if std::env::var("SAFETRADE_LIVE").is_err() {
            return;
        }
        let (tx, mut rx) = mpsc::channel(4);
        fetch_safetrade_prices(&["XNT".to_string()], Decimal::from(1500), &tx).await;
        let got = rx.try_recv().expect("an answer");
        println!("{:?}", got);
        assert!(got.is_ok());
    }
}
