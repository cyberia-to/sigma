use anyhow::{Context, Result};
use rust_decimal::Decimal;
use std::path::Path;
use std::str::FromStr;

#[derive(Debug, Clone)]
pub struct Position {
    pub source: String,
    pub token: String,
    pub liquidity: Liquidity,
    pub strategy: String,
    pub amount: Decimal,
    pub price_eth: Decimal,
    pub valuation_eth: Decimal,
    pub valuation_usd: Decimal,
    pub pieces: Option<Decimal>,
    pub supply: Option<Decimal>,
    pub cap: Option<Decimal>,
    pub osx: String,
    pub android: String,
    pub chrome: String,
    pub terminal: String,
    pub neuron: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Liquidity {
    Never,
    Decade,
    Year,
    Quarter,
    Month,
    Now,
}

impl Liquidity {
    pub fn next(self) -> Self {
        match self {
            Liquidity::Never => Liquidity::Decade,
            Liquidity::Decade => Liquidity::Year,
            Liquidity::Year => Liquidity::Quarter,
            Liquidity::Quarter => Liquidity::Month,
            Liquidity::Month => Liquidity::Now,
            Liquidity::Now => Liquidity::Never,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Liquidity::Never => "never",
            Liquidity::Decade => "decade",
            Liquidity::Year => "year",
            Liquidity::Quarter => "quarter",
            Liquidity::Month => "month",
            Liquidity::Now => "now",
        }
    }

    /// Sort order: never=0 (least liquid) .. now=5 (most liquid)
    pub fn order(&self) -> u8 {
        match self {
            Liquidity::Never => 0,
            Liquidity::Decade => 1,
            Liquidity::Year => 2,
            Liquidity::Quarter => 3,
            Liquidity::Month => 4,
            Liquidity::Now => 5,
        }
    }
}

impl From<&str> for Liquidity {
    fn from(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "never" => Liquidity::Never,
            "decade" => Liquidity::Decade,
            "year" => Liquidity::Year,
            "quarter" => Liquidity::Quarter,
            "month" => Liquidity::Month,
            _ => Liquidity::Now,
        }
    }
}

fn parse_decimal(s: &str) -> Option<Decimal> {
    let cleaned = s.trim().trim_matches('"').replace(',', "");
    if cleaned.is_empty() || cleaned.contains("DIV") || cleaned.contains("todo") {
        return None;
    }
    Decimal::from_str(&cleaned).ok()
}

fn get_field(record: &csv::StringRecord, idx: usize) -> String {
    record.get(idx).unwrap_or("").trim().to_string()
}

/// The strategies in a `strategy` field: its parts between commas, each trimmed.
pub fn split_strategies(field: &str) -> impl Iterator<Item = &str> {
    field.split(',').map(str::trim).filter(|t| !t.is_empty())
}

/// A typed list of strategies as the file keeps it: lowercase, each once, joined by `, `.
pub fn normalize_strategies(field: &str) -> String {
    let mut all: Vec<String> = Vec::new();
    for one in split_strategies(field) {
        let one = one.to_lowercase();
        if !all.contains(&one) {
            all.push(one);
        }
    }
    all.join(", ")
}

impl Position {
    /// The strategies of the row: its `strategy` column, split at the commas.
    pub fn strategies(&self) -> impl Iterator<Item = &str> {
        split_strategies(&self.strategy)
    }

    /// Whether the row carries the strategy, whatever the case of its letters.
    pub fn has_strategy(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        self.strategies().any(|s| s.to_lowercase() == name)
    }

    pub fn from_csv_record(record: &csv::StringRecord) -> Option<Self> {
        let token = get_field(record, 1);
        if token.is_empty() {
            return None;
        }

        let amount = parse_decimal(&get_field(record, 4)).unwrap_or(Decimal::ZERO);
        let price_eth = parse_decimal(&get_field(record, 5)).unwrap_or(Decimal::ZERO);
        let valuation_eth = parse_decimal(&get_field(record, 6)).unwrap_or(amount * price_eth);
        let valuation_usd = parse_decimal(&get_field(record, 7)).unwrap_or(Decimal::ZERO);

        Some(Position {
            source: get_field(record, 0),
            token,
            liquidity: Liquidity::from(get_field(record, 2).as_str()),
            strategy: get_field(record, 3),
            amount,
            price_eth,
            valuation_eth,
            valuation_usd,
            pieces: parse_decimal(&get_field(record, 8)),
            supply: parse_decimal(&get_field(record, 9)),
            cap: parse_decimal(&get_field(record, 10)),
            osx: get_field(record, 11),
            android: get_field(record, 12),
            chrome: get_field(record, 13),
            terminal: get_field(record, 14),
            neuron: get_field(record, 15),
        })
    }

    pub fn recalculate(&mut self, eth_usd: Decimal) {
        self.valuation_eth = self.amount * self.price_eth;
        self.valuation_usd = self.valuation_eth * eth_usd;
    }
}

pub fn load_positions(path: &Path) -> Result<Vec<Position>> {
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_path(path)
        .with_context(|| format!("Failed to open CSV: {}", path.display()))?;

    let mut positions = Vec::new();
    let mut first = true;

    for result in rdr.records() {
        let record = result?;

        // Skip header row
        if first {
            first = false;
            continue;
        }

        if let Some(pos) = Position::from_csv_record(&record) {
            positions.push(pos);
        }
    }

    Ok(positions)
}

pub fn save_positions(path: &Path, positions: &[Position]) -> Result<()> {
    use std::io::Write;

    let tmp_path = path.with_extension("csv.tmp");
    let mut file = std::fs::File::create(&tmp_path)?;

    // Write header
    writeln!(file, "\"\",token,liq,strategy,amount,\"price, ETH\",\"valuation, ETH\",\"valuation, USD\",pieces,supply,cap,osx,android,chrome,terminal,neuron")?;

    // Rows go through the csv writer: a comma or a quote typed into a field
    // (a page form takes anything) is quoted instead of shifting the columns.
    let mut wtr = csv::WriterBuilder::new().has_headers(false).from_writer(file);
    for p in positions {
        wtr.write_record([
            p.source.clone(),
            p.token.clone(),
            p.liquidity.as_str().to_string(),
            p.strategy.clone(),
            format_decimal_csv(p.amount),
            p.price_eth.to_string(),
            format_decimal_csv(p.valuation_eth),
            format_decimal_csv(p.valuation_usd),
            p.pieces.map(format_decimal_csv).unwrap_or_default(),
            p.supply.map(format_decimal_csv).unwrap_or_default(),
            p.cap.map(format_decimal_csv).unwrap_or_default(),
            p.osx.clone(),
            p.android.clone(),
            p.chrome.clone(),
            p.terminal.clone(),
            p.neuron.clone(),
        ])?;
    }
    wtr.flush()?;
    drop(wtr);

    std::fs::rename(&tmp_path, path)?;
    Ok(())
}

fn format_decimal_csv(d: Decimal) -> String {
    if d == Decimal::ZERO {
        return "0".to_string();
    }
    d.normalize().to_string()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn position(source: &str, token: &str, liq: &str, strategy: &str, neuron: &str) -> Position {
        Position {
            source: source.to_string(),
            token: token.to_string(),
            liquidity: Liquidity::from(liq),
            strategy: strategy.to_string(),
            amount: Decimal::new(15, 1),
            price_eth: Decimal::new(2, 0),
            valuation_eth: Decimal::new(3, 0),
            valuation_usd: Decimal::new(9000, 0),
            pieces: None,
            supply: Some(Decimal::new(21_000_000, 0)),
            cap: None,
            osx: "frame".to_string(),
            android: String::new(),
            chrome: String::new(),
            terminal: String::new(),
            neuron: neuron.to_string(),
        }
    }

    #[test]
    fn a_comma_or_a_quote_in_a_field_survives_the_file() {
        let path = std::env::temp_dir().join(format!("sigma-roundtrip-{}.csv", std::process::id()));
        let written = vec![
            position("main", "ETH", "year", "3 whales", "0xd8dA6B"),
            position("a, b", "BTC", "month", "say \"cash\"", "wpkh([a/84h]xpub,x)"),
        ];
        save_positions(&path, &written).unwrap();
        let read = load_positions(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).ok();

        assert_eq!(read.len(), 2);
        for (w, r) in written.iter().zip(&read) {
            assert_eq!((&w.source, &w.token, &w.strategy, &w.neuron, &w.osx), (&r.source, &r.token, &r.strategy, &r.neuron, &r.osx));
            assert_eq!((w.liquidity, w.amount, w.price_eth, w.supply), (r.liquidity, r.amount, r.price_eth, r.supply));
        }
        // A plain row is written as it always was: no quotes appear.
        assert_eq!(text.lines().nth(1).unwrap(), "main,ETH,year,3 whales,1.5,2,3,9000,,21000000,,frame,,,,0xd8dA6B");
    }
}
