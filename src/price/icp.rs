use rust_decimal::Decimal;
use serde_json::{json, Value};

use super::lighter::BalanceOverride;

/// 1 ICP = 10^8 e8s.
const E8S_PER_ICP: u64 = 100_000_000;

/// An account identifier of the ICP ledger: 64 hex digits.
fn is_account(neuron: &str) -> bool {
    neuron.len() == 64 && neuron.chars().all(|c| c.is_ascii_hexdigit())
}

/// The ids of neurons of the NNS, joined by `+`: `1234567890123456789+27`.
/// An id is a number of up to twenty digits; what is staked in a neuron is
/// public by its id alone.
fn neuron_ids(neuron: &str) -> Option<Vec<&str>> {
    let ids: Vec<&str> = neuron.split('+').map(str::trim).collect();
    let is_id = |id: &&str| !id.is_empty() && id.len() <= 20 && id.chars().all(|c| c.is_ascii_digit());
    ids.iter().all(|id| is_id(id)).then_some(ids)
}

/// Collect what is read for ICP from positions — a ledger account, or a list
/// of neuron ids: (token, strategy, neuron) triples.
pub fn get_icp_accounts(positions: &[(String, String, String)]) -> Vec<(String, String)> {
    positions
        .iter()
        .filter(|(token, _, neuron)| token == "ICP" && (is_account(neuron) || neuron_ids(neuron).is_some()))
        .map(|(_, strategy, neuron)| (strategy.clone(), neuron.clone()))
        .collect()
}

fn e8s_to_icp(e8s: &Value) -> Option<Decimal> {
    let e8s: u64 = e8s.as_str()?.parse().ok()?;
    Some(Decimal::from(e8s) / Decimal::from(E8S_PER_ICP))
}

/// The dashboard's ledger API: `{"account_identifier": …, "balance": "<e8s>"}`.
fn parse_ledger(data: &Value) -> Option<Decimal> {
    e8s_to_icp(data.get("balance")?)
}

/// Rosetta: `{"balances": [{"value": "<e8s>", "currency": {"symbol": "ICP"}}]}`.
fn parse_rosetta(data: &Value) -> Option<Decimal> {
    let balance = data
        .get("balances")?
        .as_array()?
        .iter()
        .find(|b| b.get("currency").and_then(|c| c.get("symbol")).and_then(Value::as_str) == Some("ICP"))?;
    e8s_to_icp(balance.get("value")?)
}

async fn answer(request: reqwest::RequestBuilder, what: &str) -> Result<Value, String> {
    let response = request.send().await.map_err(|e| format!("{}: {}", what, e))?;
    if !response.status().is_success() {
        return Err(format!("{}: HTTP {}", what, response.status()));
    }
    response.json().await.map_err(|e| format!("{}: parse: {}", what, e))
}

/// One account: the ledger API first, the foundation's Rosetta node when it is silent.
async fn read_account(client: &reqwest::Client, account: &str, name: &str) -> Result<Decimal, String> {
    let ledger = answer(
        client.get(format!("https://ledger-api.internetcomputer.org/accounts/{}", account)),
        name,
    )
    .await
    .and_then(|d| parse_ledger(&d).ok_or_else(|| format!("{}: no balance in response", name)));
    if ledger.is_ok() {
        return ledger;
    }
    let body = json!({
        "network_identifier": { "blockchain": "Internet Computer", "network": "00000000000000020101" },
        "account_identifier": { "address": account },
    });
    answer(client.post("https://rosetta-api.internetcomputer.org/account/balance").json(&body), name)
        .await
        .and_then(|d| parse_rosetta(&d).ok_or_else(|| format!("{}: no balance in response", name)))
}

/// The dashboard's neuron: `{"id": "27", "stake_e8s": 1000000000, "state":
/// "NotDissolving", "dissolve_delay_seconds": 63115200, …}` → its stake in
/// ICP and a word on its lock, `locked 730d`.
fn parse_neuron(data: &Value) -> Option<(Decimal, String)> {
    let e8s = data.get("stake_e8s")?.as_u64()?;
    let days = data.get("dissolve_delay_seconds").and_then(Value::as_u64).unwrap_or(0) / 86_400;
    let lock = match data.get("state").and_then(Value::as_str) {
        Some("NotDissolving") => format!("locked {}d", days),
        Some("Dissolving") => format!("dissolving, {}d left", days),
        Some("Dissolved") => "dissolved".to_string(),
        other => other.unwrap_or("state unknown").to_string(),
    };
    Some((Decimal::from(e8s) / Decimal::from(E8S_PER_ICP), lock))
}

/// The neurons of one row: their stakes added up, and a note that names each.
/// The maturity of a neuron is not public and is not in the amount.
async fn read_neurons(client: &reqwest::Client, ids: &[&str]) -> Result<(Decimal, String), String> {
    let mut total = Decimal::ZERO;
    let mut parts = Vec::new();
    for id in ids {
        let name = format!("ICP neuron {}", id);
        let data = answer(client.get(format!("https://ic-api.internetcomputer.org/api/v3/neurons/{}", id)), &name).await?;
        let (stake, lock) = parse_neuron(&data).ok_or_else(|| format!("{}: no stake in response", name))?;
        total += stake;
        parts.push(format!("{} {}", stake.normalize(), lock));
    }
    Ok((total, format!("{} neuron(s): {}; maturity is not public — not in the amount", ids.len(), parts.join(" + "))))
}

/// Fetch what each ICP row holds (keyless): the ledger balance of an account,
/// or the stakes of the neurons a row names. What an account staked into a
/// neuron is another account: it is counted only under the neuron's id.
pub async fn fetch_icp_balances(
    accounts: &[(String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    if accounts.is_empty() {
        return Ok(Vec::new());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("ICP client: {}", e))?;

    let mut results = Vec::new();

    for (strategy, account) in accounts {
        let (amount, note) = if is_account(account) {
            // "ICP 29d214d3" — enough to tell the accounts apart in an error.
            let name = format!("ICP {}", &account[..8]);
            (read_account(&client, account, &name).await?, None)
        } else {
            let ids = neuron_ids(account).ok_or_else(|| format!("ICP {}: neither an account nor neuron ids", account))?;
            let (amount, note) = read_neurons(&client, &ids).await?;
            (amount, Some(note))
        };
        results.push(BalanceOverride {
            strategy: strategy.clone(),
            neuron: account.clone(),
            token: Some("ICP".to_string()),
            amount,
            note,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCOUNT: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn e8s_become_icp_at_both_doors() {
        let ledger = json!({ "account_identifier": ACCOUNT, "balance": "6350060000", "transaction_count": "17" });
        assert_eq!(parse_ledger(&ledger).unwrap().to_string(), "63.5006");
        assert!(parse_ledger(&json!({ "error": "Invalid account identifier." })).is_none());

        let rosetta = json!({
            "block_identifier": { "index": 41124113 },
            "balances": [{ "value": "6350060000", "currency": { "symbol": "ICP", "decimals": 8 } }],
        });
        assert_eq!(parse_rosetta(&rosetta).unwrap().to_string(), "63.5006");
        assert!(parse_rosetta(&json!({ "code": 700, "message": "Internal server error" })).is_none());
    }

    #[test]
    fn only_a_ledger_account_is_read() {
        let rows = vec![
            ("ICP".to_string(), "performance".to_string(), ACCOUNT.to_string()),
            ("ICP".to_string(), "performance".to_string(), "todo".to_string()),
            ("ETH".to_string(), "cash".to_string(), ACCOUNT.to_string()),
        ];
        assert_eq!(get_icp_accounts(&rows), vec![("performance".to_string(), ACCOUNT.to_string())]);
    }

    #[test]
    fn a_row_of_neuron_ids_is_read_by_their_stakes() {
        let rows = vec![
            ("ICP".to_string(), "performance".to_string(), "27+1234567890123456789".to_string()),
            ("ICP".to_string(), "performance".to_string(), "27+".to_string()),
            ("ICP".to_string(), "performance".to_string(), "27+abc".to_string()),
            ("ICP".to_string(), "performance".to_string(), "123456789012345678901".to_string()),
            ("ICP".to_string(), "performance".to_string(), String::new()),
        ];
        assert_eq!(get_icp_accounts(&rows), vec![("performance".to_string(), "27+1234567890123456789".to_string())]);
        assert_eq!(neuron_ids(" 27 + 28 "), Some(vec!["27", "28"]));

        let locked = json!({ "id": "27", "stake_e8s": 1_000_000_000u64, "state": "NotDissolving", "dissolve_delay_seconds": 63_115_200u64 });
        assert_eq!(parse_neuron(&locked), Some((Decimal::from(10), "locked 730d".to_string())));
        let leaving = json!({ "id": "28", "stake_e8s": 250_050_000_000u64, "state": "Dissolving", "dissolve_delay_seconds": 8_640_000u64 });
        assert_eq!(parse_neuron(&leaving), Some((Decimal::new(25005, 1), "dissolving, 100d left".to_string())));
        assert_eq!(parse_neuron(&json!({ "detail": "Neuron not found" })), None);
    }
}
