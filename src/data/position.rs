use anyhow::{Context, Result};
use chrono::{Duration, NaiveDate, Utc};
use rust_decimal::Decimal;
use std::path::Path;
use std::str::FromStr;

#[derive(Debug, Clone)]
pub struct Position {
    pub source: String,
    pub token: String,
    /// A coin is one of many alike; a card is the only one of itself.
    pub kind: Kind,
    /// When the position can be sold. The file keeps this.
    pub unlock: Unlock,
    /// How far that day is from today: read off `unlock`, never typed.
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

impl Liquidity {
    /// The days a horizon stands for, when a date is made of it.
    fn days(self) -> Option<i64> {
        match self {
            Liquidity::Now => Some(0),
            Liquidity::Month => Some(30),
            Liquidity::Quarter => Some(91),
            Liquidity::Year => Some(365),
            Liquidity::Decade => Some(3650),
            Liquidity::Never => None,
        }
    }
}

/// When a position can be sold: now, on a day to come, or never. The file
/// writes nothing for now, the day as `2027-03-24`, and the word `never`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unlock {
    Now,
    At(NaiveDate),
    Never,
}

impl Unlock {
    /// The name a day of unlock goes by on the page and in a filter: `now`
    /// for what is liquid already, `never`, or the day.
    pub fn key(self, today: NaiveDate) -> String {
        match self {
            Unlock::Never => "never".to_string(),
            Unlock::At(day) if day > today => day.to_string(),
            _ => "now".to_string(),
        }
    }

    /// What a cell of the file or a typed field says. The words of the old
    /// file — month, quarter, year, decade — become that far from `today`.
    pub fn parse(s: &str, today: NaiveDate) -> Option<Unlock> {
        let s = s.trim().to_lowercase();
        match s.as_str() {
            "" | "now" => Some(Unlock::Now),
            "never" => Some(Unlock::Never),
            "month" | "quarter" | "year" | "decade" => Some(Unlock::from_horizon(Liquidity::from(s.as_str()), today)),
            _ => NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok().map(Unlock::At),
        }
    }

    pub fn from_horizon(horizon: Liquidity, today: NaiveDate) -> Unlock {
        match horizon.days() {
            None => Unlock::Never,
            Some(0) => Unlock::Now,
            Some(days) => Unlock::At(today + Duration::days(days)),
        }
    }

    /// As the file keeps it.
    pub fn as_field(&self) -> String {
        match self {
            Unlock::Now => String::new(),
            Unlock::At(day) => day.format("%Y-%m-%d").to_string(),
            Unlock::Never => "never".to_string(),
        }
    }

    /// How far the day is from `today`. A day that has come is now.
    pub fn horizon(&self, today: NaiveDate) -> Liquidity {
        match self {
            Unlock::Now => Liquidity::Now,
            Unlock::Never => Liquidity::Never,
            Unlock::At(day) => match (*day - today).num_days() {
                d if d <= 0 => Liquidity::Now,
                d if d <= 31 => Liquidity::Month,
                d if d <= 92 => Liquidity::Quarter,
                d if d <= 366 => Liquidity::Year,
                d if d <= 3660 => Liquidity::Decade,
                _ => Liquidity::Never,
            },
        }
    }
}

/// A coin is fungible: one of many alike, priced a piece. A card is the only
/// one of itself — a star, a parcel, a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Coin,
    Card,
}

impl Kind {
    pub fn parse(s: &str) -> Kind {
        match s.trim().to_lowercase().as_str() {
            "card" | "nft" => Kind::Card,
            _ => Kind::Coin,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Kind::Coin => "coin",
            Kind::Card => "card",
        }
    }
}

pub fn today() -> NaiveDate {
    Utc::now().date_naive()
}

/// The columns of a positions file, by the names in its first line. The old
/// file had no `kind`, called the unlock `liq` and left the source unnamed.
pub const COLUMNS: [&str; 17] = [
    "source", "token", "kind", "unlock", "strategy", "amount", "price_eth", "valuation_eth", "valuation_usd",
    "pieces", "supply", "cap", "osx", "android", "chrome", "terminal", "neuron",
];

struct Cols(Vec<Option<usize>>);

impl Cols {
    fn of(header: &csv::StringRecord) -> Cols {
        let name = |raw: &str| -> String {
            match raw.trim().to_lowercase().as_str() {
                "" => "source".to_string(),
                "liq" | "liquidity" => "unlock".to_string(),
                "price, eth" => "price_eth".to_string(),
                "valuation, eth" => "valuation_eth".to_string(),
                "valuation, usd" => "valuation_usd".to_string(),
                other => other.to_string(),
            }
        };
        let names: Vec<String> = header.iter().map(name).collect();
        Cols(COLUMNS.iter().map(|c| names.iter().position(|n| n == c)).collect())
    }

    fn get(&self, record: &csv::StringRecord, column: &str) -> String {
        let at = COLUMNS.iter().position(|c| *c == column).and_then(|k| self.0[k]);
        at.and_then(|i| record.get(i)).unwrap_or("").trim().to_string()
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

    /// Set when the position can be sold; its horizon follows.
    pub fn set_unlock(&mut self, unlock: Unlock) {
        self.unlock = unlock;
        self.liquidity = unlock.horizon(today());
    }

    fn from_csv_record(record: &csv::StringRecord, cols: &Cols) -> Option<Self> {
        let get_field = |_: &csv::StringRecord, column: &str| cols.get(record, column);
        let token = get_field(record, "token");
        if token.is_empty() {
            return None;
        }

        let amount = parse_decimal(&get_field(record, "amount")).unwrap_or(Decimal::ZERO);
        let price_eth = parse_decimal(&get_field(record, "price_eth")).unwrap_or(Decimal::ZERO);
        let valuation_eth = parse_decimal(&get_field(record, "valuation_eth")).unwrap_or(amount * price_eth);
        let valuation_usd = parse_decimal(&get_field(record, "valuation_usd")).unwrap_or(Decimal::ZERO);

        // A cell that is neither a day nor a known word is read as never: a
        // position is not called liquid by a slip of the hand.
        let unlock = Unlock::parse(&get_field(record, "unlock"), today()).unwrap_or(Unlock::Never);

        Some(Position {
            source: get_field(record, "source"),
            token,
            kind: Kind::parse(&get_field(record, "kind")),
            unlock,
            liquidity: unlock.horizon(today()),
            strategy: get_field(record, "strategy"),
            amount,
            price_eth,
            valuation_eth,
            valuation_usd,
            pieces: parse_decimal(&get_field(record, "pieces")),
            supply: parse_decimal(&get_field(record, "supply")),
            cap: parse_decimal(&get_field(record, "cap")),
            osx: get_field(record, "osx"),
            android: get_field(record, "android"),
            chrome: get_field(record, "chrome"),
            terminal: get_field(record, "terminal"),
            neuron: get_field(record, "neuron"),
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
    let mut cols: Option<Cols> = None;

    for result in rdr.records() {
        let record = result?;

        // The first line names the columns.
        let Some(cols) = &cols else {
            cols = Some(Cols::of(&record));
            continue;
        };

        if let Some(pos) = Position::from_csv_record(&record, cols) {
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
    writeln!(file, "{}", COLUMNS.join(","))?;

    // Rows go through the csv writer: a comma or a quote typed into a field
    // (a page form takes anything) is quoted instead of shifting the columns.
    let mut wtr = csv::WriterBuilder::new().has_headers(false).from_writer(file);
    for p in positions {
        wtr.write_record([
            p.source.clone(),
            p.token.clone(),
            p.kind.as_str().to_string(),
            p.unlock.as_field(),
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
            kind: Kind::Coin,
            unlock: Unlock::from_horizon(Liquidity::from(liq), today()),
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
        let day = (today() + Duration::days(365)).format("%Y-%m-%d");
        assert_eq!(text.lines().next().unwrap(), COLUMNS.join(","));
        assert_eq!(text.lines().nth(1).unwrap(), format!("main,ETH,coin,{},3 whales,1.5,2,3,9000,,21000000,,frame,,,,0xd8dA6B", day));
    }

    #[test]
    fn the_old_file_is_read_by_its_headings() {
        let path = std::env::temp_dir().join(format!("sigma-old-{}.csv", std::process::id()));
        std::fs::write(&path, "\"\",token,liq,strategy,amount,\"price, ETH\",\"valuation, ETH\",\"valuation, USD\",pieces,supply,cap,osx,android,chrome,terminal,neuron\n\
            main,ETH,year,3 whales,1.5,2,3,9000,,21000000,,frame,,,,0xd8dA6B\n\
            main,AZP,never,collection,12,0.1,1.2,3000,,,,,,,,0x0000\n\
            main,USD,now,cash,100,0.0005,0.05,100,,,,,,,,safe\n").unwrap();
        let read = load_positions(&path).unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!(read.len(), 3);
        assert_eq!((read[0].source.as_str(), read[0].neuron.as_str(), read[0].kind), ("main", "0xd8dA6B", Kind::Coin));
        assert_eq!(read[0].unlock, Unlock::At(today() + Duration::days(365)));
        assert_eq!((read[1].unlock, read[1].liquidity), (Unlock::Never, Liquidity::Never));
        assert_eq!((read[2].unlock, read[2].liquidity, read[2].amount.to_string()), (Unlock::Now, Liquidity::Now, "100".to_string()));
    }

    #[test]
    fn an_unlock_is_a_day_and_its_horizon_is_read_off_it() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        let day = |s: &str| Unlock::parse(s, today).unwrap();
        assert_eq!(day(""), Unlock::Now);
        assert_eq!(day("never"), Unlock::Never);
        assert_eq!(day("2027-12-24"), Unlock::At(NaiveDate::from_ymd_opt(2027, 12, 24).unwrap()));
        assert_eq!(day("quarter"), Unlock::At(NaiveDate::from_ymd_opt(2027, 3, 25).unwrap()));
        assert_eq!(Unlock::parse("soon", today), None);
        assert_eq!(day("2026-12-01").horizon(today), Liquidity::Now);
        assert_eq!(day("2027-01-10").horizon(today), Liquidity::Month);
        assert_eq!(day("2027-03-01").horizon(today), Liquidity::Quarter);
        assert_eq!(day("2027-12-24").horizon(today), Liquidity::Year);
        assert_eq!(day("2031-01-01").horizon(today), Liquidity::Decade);
        assert_eq!(day("2126-01-01").horizon(today), Liquidity::Never);
        assert_eq!((day("2027-03-24").as_field(), day("").as_field(), day("never").as_field()), ("2027-03-24".into(), String::new(), "never".into()));
        assert_eq!((Kind::parse("card"), Kind::parse(""), Kind::parse("NFT")), (Kind::Card, Kind::Coin, Kind::Card));
    }
}
