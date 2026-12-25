use rust_decimal::Decimal;

use super::btc::esplora_stats;
use super::lighter::BalanceOverride;

/// Qubitcoin keeps Bitcoin's units: 1 QTC = 10^8 of the smallest one.
const UNITS_PER_QTC: u64 = 100_000_000;

/// The explorer's own API (explorer.superquantum.io is its page), Esplora-shaped.
const API: &str = "https://explorer-api.superquantum.io";

/// A Qubitcoin address has Bitcoin's shapes; it goes into a path, so nothing
/// but letters and digits passes.
fn is_address(neuron: &str) -> bool {
    (26..=90).contains(&neuron.len()) && neuron.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Collect Qubitcoin addresses from positions: (token, strategy, neuron) triples.
pub fn get_qtc_accounts(positions: &[(String, String, String)]) -> Vec<(String, String)> {
    positions
        .iter()
        .filter(|(token, _, neuron)| token == "QTC" && is_address(neuron))
        .map(|(_, strategy, neuron)| (strategy.clone(), neuron.clone()))
        .collect()
}

/// The balance in QTC out of the API's answer; an answer without the chain's
/// counters is no answer.
fn parse_balance(data: &serde_json::Value) -> Option<Decimal> {
    data.get("chain_stats")?.get("funded_txo_sum")?.as_i64()?;
    let (units, _) = esplora_stats(data);
    Some(Decimal::from(units.max(0)) / Decimal::from(UNITS_PER_QTC))
}

/// Fetch the on-chain QTC balance of each address (keyless).
pub async fn fetch_qtc_balances(
    accounts: &[(String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    if accounts.is_empty() {
        return Ok(Vec::new());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("QTC client: {}", e))?;

    let mut results = Vec::new();

    for (strategy, address) in accounts {
        // "QTC bc1qw508d6qe" — enough to tell the addresses apart in an error.
        let short: String = address.chars().take(12).collect();
        let url = format!("{}/address/{}", API, address);

        let response = client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("QTC {}: {}", short, e))?;

        if !response.status().is_success() {
            return Err(format!("QTC {}: HTTP {}", short, response.status()));
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("QTC {}: parse: {}", short, e))?;

        let amount = parse_balance(&data)
            .ok_or_else(|| format!("QTC {}: no balance in response", short))?;

        results.push(BalanceOverride {
            strategy: strategy.clone(),
            neuron: address.clone(),
            token: Some("QTC".to_string()),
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

    #[test]
    fn funded_less_spent_is_the_balance() {
        let answer = json!({
            "address": "bc1qexample",
            "chain_stats": { "funded_txo_count": 13, "funded_txo_sum": 5588968711730u64, "spent_txo_count": 12, "spent_txo_sum": 4782657499980u64, "tx_count": 13 },
            "mempool_stats": { "funded_txo_count": 0, "funded_txo_sum": 0, "spent_txo_count": 0, "spent_txo_sum": 0, "tx_count": 0 },
        });
        assert_eq!(parse_balance(&answer).unwrap().to_string(), "8063.1121175");
        assert!(parse_balance(&json!({ "error": "Invalid address" })).is_none());
    }

    #[test]
    fn only_a_plain_address_is_read() {
        let rows = vec![
            ("QTC".to_string(), "quantum".to_string(), "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4".to_string()),
            ("QTC".to_string(), "quantum".to_string(), String::new()),
            ("QTC".to_string(), "quantum".to_string(), "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7k/../x".to_string()),
            ("BTC".to_string(), "cash".to_string(), "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4".to_string()),
        ];
        assert_eq!(
            get_qtc_accounts(&rows),
            vec![("quantum".to_string(), "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4".to_string())],
        );
    }
}
