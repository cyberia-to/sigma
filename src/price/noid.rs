use rust_decimal::Decimal;

use super::lighter::BalanceOverride;

/// 1 NOID = 10^6 micronoid.
const MICRO_PER_NOID: u64 = 1_000_000;

/// Parano1d's public explorer; its address page is `/address/<o1…>`.
const API: &str = "https://noidexplorer.org/api/v1/address";

/// A Parano1d address: `o1` and bech32's lowercase letters and digits. It goes
/// into a path, so nothing else passes.
fn is_address(neuron: &str) -> bool {
    neuron.starts_with("o1")
        && (40..=90).contains(&neuron.len())
        && neuron.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// Collect Parano1d addresses from positions: (token, strategy, neuron) triples.
pub fn get_noid_accounts(positions: &[(String, String, String)]) -> Vec<(String, String)> {
    positions
        .iter()
        .filter(|(token, _, neuron)| token == "NOID" && is_address(neuron))
        .map(|(_, strategy, neuron)| (strategy.clone(), neuron.clone()))
        .collect()
}

/// The balance in NOID out of the explorer's answer:
/// `{"address": …, "live_balance_micronoid": "<micronoid>", …}` — the live outputs.
fn parse_balance(data: &serde_json::Value) -> Option<Decimal> {
    let micro: u64 = data.get("live_balance_micronoid")?.as_str()?.parse().ok()?;
    Some(Decimal::from(micro) / Decimal::from(MICRO_PER_NOID))
}

/// Fetch the on-chain NOID balance of each address from noidexplorer.org (keyless).
pub async fn fetch_noid_balances(
    accounts: &[(String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    if accounts.is_empty() {
        return Ok(Vec::new());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("sigma")
        .build()
        .map_err(|e| format!("NOID client: {}", e))?;

    let mut results = Vec::new();

    for (strategy, address) in accounts {
        // "NOID o1h3lgg23k" — enough to tell the addresses apart in an error.
        let short: String = address.chars().take(10).collect();
        let url = format!("{}/{}", API, address);

        let response = client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("NOID {}: {}", short, e))?;

        if !response.status().is_success() {
            return Err(format!("NOID {}: HTTP {}", short, response.status()));
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("NOID {}: parse: {}", short, e))?;

        let amount = parse_balance(&data)
            .ok_or_else(|| format!("NOID {}: no balance in response", short))?;

        results.push(BalanceOverride {
            strategy: strategy.clone(),
            neuron: address.clone(),
            token: Some("NOID".to_string()),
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

    const ADDR: &str = "o1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq";

    #[test]
    fn micronoid_become_noid() {
        let answer = json!({ "address": ADDR, "live_balance_micronoid": "50000946000", "live_utxo_count": 4 });
        assert_eq!(parse_balance(&answer).unwrap().to_string(), "50000.946");
        assert_eq!(parse_balance(&json!({ "live_balance_micronoid": "0" })).unwrap(), Decimal::ZERO);
        assert!(parse_balance(&json!({ "error": "unknown API endpoint" })).is_none());
    }

    #[test]
    fn only_a_parano1d_address_is_read() {
        let rows = vec![
            ("NOID".to_string(), "escape".to_string(), ADDR.to_string()),
            ("NOID".to_string(), "escape".to_string(), String::new()),
            ("NOID".to_string(), "escape".to_string(), format!("{}/../x", ADDR)),
            ("NOID".to_string(), "escape".to_string(), "0x1111000000000000000000000000000000001111".to_string()),
            ("XNT".to_string(), "escape".to_string(), ADDR.to_string()),
        ];
        assert_eq!(get_noid_accounts(&rows), vec![("escape".to_string(), ADDR.to_string())]);
    }
}
