use rust_decimal::Decimal;

use super::lighter::BalanceOverride;

/// 1 KAS = 10^8 sompi.
const SOMPI_PER_KAS: u64 = 100_000_000;

/// Collect Kaspa addresses from positions: (token, strategy, neuron) triples.
/// A KAS position qualifies when its neuron is a `kaspa:` address.
pub fn get_kas_accounts(positions: &[(String, String, String)]) -> Vec<(String, String)> {
    positions
        .iter()
        .filter(|(token, _, neuron)| token == "KAS" && neuron.starts_with("kaspa:"))
        .map(|(_, strategy, neuron)| (strategy.clone(), neuron.clone()))
        .collect()
}

/// The balance in KAS out of the API's answer, `{"address": …, "balance": <sompi>}`.
fn parse_balance(data: &serde_json::Value) -> Option<Decimal> {
    let sompi = data.get("balance")?.as_u64()?;
    Some(Decimal::from(sompi) / Decimal::from(SOMPI_PER_KAS))
}

/// Fetch the on-chain KAS balance of each address from api.kaspa.org (keyless).
pub async fn fetch_kas_balances(
    accounts: &[(String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    if accounts.is_empty() {
        return Ok(Vec::new());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("KAS client: {}", e))?;

    let mut results = Vec::new();

    for (strategy, address) in accounts {
        // "kaspa:qzn2zv" — enough to tell the addresses apart in an error.
        let short: String = address.chars().take(12).collect();
        let url = format!("https://api.kaspa.org/addresses/{}/balance", address);

        let response = client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("KAS {}: {}", short, e))?;

        if !response.status().is_success() {
            return Err(format!("KAS {}: HTTP {}", short, response.status()));
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("KAS {}: parse: {}", short, e))?;

        let amount = parse_balance(&data)
            .ok_or_else(|| format!("KAS {}: no balance in response", short))?;

        results.push(BalanceOverride {
            strategy: strategy.clone(),
            neuron: address.clone(),
            token: Some("KAS".to_string()),
            amount,
            note: None,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sompi_become_kas() {
        let answer = serde_json::json!({ "address": "kaspa:qexample", "balance": 3487657795300u64 });
        assert_eq!(parse_balance(&answer).unwrap().to_string(), "34876.577953");
        assert_eq!(parse_balance(&serde_json::json!({ "balance": 0 })).unwrap(), Decimal::ZERO);
        assert!(parse_balance(&serde_json::json!({ "detail": "not found" })).is_none());
    }

    #[test]
    fn only_a_kaspa_address_is_read() {
        let rows = vec![
            ("KAS".to_string(), "performance".to_string(), "kaspa:qexample".to_string()),
            ("KAS".to_string(), "pow".to_string(), String::new()),
            ("BTC".to_string(), "cash".to_string(), "kaspa:qexample".to_string()),
        ];
        assert_eq!(get_kas_accounts(&rows), vec![("performance".to_string(), "kaspa:qexample".to_string())]);
    }
}
