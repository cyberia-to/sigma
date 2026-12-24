use anyhow::Result;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Transaction {
    pub timestamp: DateTime<Utc>,
    pub kind: TransactionKind,
    pub source: String,
    pub token: String,
    pub amount: Decimal,
    pub note: String,
}

#[derive(Debug, Clone)]
pub enum TransactionKind {
    Add,
    Remove,
    Swap { to_token: String, to_amount: Decimal },
}

impl Transaction {
    pub fn append_to_log(&self, path: &Path) -> Result<()> {
        use std::io::Write;

        let exists = path.exists();
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;

        if !exists {
            writeln!(file, "timestamp,kind,source,token,amount,to_token,to_amount,note")?;
        }

        let (kind_str, to_token, to_amount) = match &self.kind {
            TransactionKind::Add => ("add", String::new(), String::new()),
            TransactionKind::Remove => ("remove", String::new(), String::new()),
            TransactionKind::Swap { to_token, to_amount } => {
                ("swap", to_token.clone(), to_amount.to_string())
            }
        };

        writeln!(
            file,
            "{},{},{},{},{},{},{},{}",
            self.timestamp.to_rfc3339(),
            kind_str,
            self.source,
            self.token,
            self.amount,
            to_token,
            to_amount,
            self.note,
        )?;

        Ok(())
    }
}
