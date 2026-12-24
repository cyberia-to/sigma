use rust_decimal::Decimal;

use super::lighter::BalanceOverride;

/// 1 ERG = 10^9 nanoErgs.
const NANO_PER_ERG: u64 = 1_000_000_000;

/// The Ergo explorer's own API (explorer.ergoplatform.com is its page).
const API: &str = "https://api.ergoplatform.com/api/v1/addresses";

/// A pay-to-public-key address of Ergo's mainnet: base58, starting with `9`.
/// It goes into a path, so nothing but letters and digits passes.
fn is_address(neuron: &str) -> bool {
    neuron.starts_with('9')
        && (40..=60).contains(&neuron.len())
        && neuron.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Collect Ergo addresses from positions: (token, strategy, neuron) triples.
/// The file calls the coin ERGO; its ticker ERG is read as well.
pub fn get_ergo_accounts(positions: &[(String, String, String)]) -> Vec<(String, String, String)> {
    positions
        .iter()
        .filter(|(token, _, neuron)| (token == "ERGO" || token == "ERG") && is_address(neuron))
        .cloned()
        .collect()
}

/// The confirmed balance in ERG out of the explorer's answer:
/// `{"confirmed": {"nanoErgs": <n>, "tokens": […]}, "unconfirmed": {…}}`.
/// The tokens an address was sent are not ERG and are not counted.
fn parse_balance(data: &serde_json::Value) -> Option<Decimal> {
    let nano = data.get("confirmed")?.get("nanoErgs")?.as_u64()?;
    Some(Decimal::from(nano) / Decimal::from(NANO_PER_ERG))
}

/// Fetch the on-chain ERG balance of each address (keyless).
pub async fn fetch_ergo_balances(
    accounts: &[(String, String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    if accounts.is_empty() {
        return Ok(Vec::new());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("ERGO client: {}", e))?;

    let mut results = Vec::new();

    for (token, strategy, address) in accounts {
        // "ERGO 9f8DEbXprA" — enough to tell the addresses apart in an error.
        let short: String = address.chars().take(10).collect();
        let url = format!("{}/{}/balance/total", API, address);

        let response = client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("ERGO {}: {}", short, e))?;

        if !response.status().is_success() {
            return Err(format!("ERGO {}: HTTP {}", short, response.status()));
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("ERGO {}: parse: {}", short, e))?;

        let amount = parse_balance(&data)
            .ok_or_else(|| format!("ERGO {}: no balance in response", short))?;

        results.push(BalanceOverride {
            strategy: strategy.clone(),
            neuron: address.clone(),
            token: Some(token.clone()),
            amount,
            note: None,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ADDR: &str = "9fRAWhdxEsTcdb8PhGNrZfwqa65zfkuYHAMmkQLcic1gdLSV5vA";

    #[test]
    fn nanoergs_become_erg() {
        let answer = json!({
            "confirmed": { "nanoErgs": 1089465231035u64, "tokens": [{ "tokenId": "31ac", "amount": 4103, "decimals": 1 }] },
            "unconfirmed": { "nanoErgs": 0, "tokens": [] },
        });
        assert_eq!(parse_balance(&answer).unwrap().to_string(), "1089.465231035");
        assert!(parse_balance(&json!({ "status": 500, "reason": "Internal Server Error" })).is_none());
    }

    #[test]
    fn only_an_ergo_address_is_read() {
        let rows = vec![
            ("ERGO".to_string(), "pow".to_string(), ADDR.to_string()),
            ("ERGO".to_string(), "pow".to_string(), "nautilus".to_string()),
            ("ERGO".to_string(), "pow".to_string(), format!("{}/x", &ADDR[..40])),
            ("BTC".to_string(), "cash".to_string(), ADDR.to_string()),
        ];
        assert_eq!(get_ergo_accounts(&rows), vec![rows[0].clone()]);
    }
}
