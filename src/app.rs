use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::TableState;
use rust_decimal::Decimal;
use std::path::PathBuf;

use crate::data::position::{today, Kind, Position, Unlock};
use crate::price::cache::PriceCache;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tab {
    Positions,
    ByToken,
    ByLiquidity,
    ByStrategy,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LiqFilter {
    All,
    Liquid,
    Illiquid,
}

impl LiqFilter {
    pub fn next(self) -> Self {
        match self {
            LiqFilter::All => LiqFilter::Liquid,
            LiqFilter::Liquid => LiqFilter::Illiquid,
            LiqFilter::Illiquid => LiqFilter::All,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LiqFilter::All => "All",
            LiqFilter::Liquid => "Liquid",
            LiqFilter::Illiquid => "Illiquid",
        }
    }
}

#[derive(Debug)]
pub enum ModalState {
    UpdateBalance(OperationForm),
    EditPosition(OperationForm),
    AddPosition(OperationForm),
    ConfirmDelete { token: String, real_idx: usize },
    Help,
}

#[derive(Debug)]
pub struct OperationForm {
    pub fields: Vec<FormField>,
    pub focused: usize,
}

#[derive(Debug)]
pub struct FormField {
    pub label: &'static str,
    pub value: String,
}

pub struct App {
    pub positions: Vec<Position>,
    pub price_cache: PriceCache,
    pub eth_usd_price: Decimal,
    pub last_price_update: Option<chrono::DateTime<chrono::Utc>>,

    pub active_tab: Tab,
    pub table_state: TableState,
    pub table_selected: usize,

    pub agg_token_state: TableState,
    pub agg_token_selected: usize,
    pub agg_liq_state: TableState,
    pub agg_liq_selected: usize,
    pub agg_strat_state: TableState,
    pub agg_strat_selected: usize,

    pub source_view: bool,
    pub source_state: TableState,
    pub source_selected: usize,

    pub filter_text: String,
    pub filter_active: bool,
    pub liq_filter: LiqFilter,
    pub modal: Option<ModalState>,
    pub running: bool,
    pub price_refresh_requested: bool,
    pub balance_refresh_requested: bool,

    pub data_path: PathBuf,
    pub status_message: String,
}

impl App {
    pub fn new(positions: Vec<Position>, price_cache: PriceCache, data_path: PathBuf) -> Self {
        let eth_usd = price_cache.get_eth_usd();

        App {
            positions,
            price_cache,
            eth_usd_price: eth_usd,
            last_price_update: None,
            active_tab: Tab::Positions,
            table_state: TableState::default().with_selected(0),
            table_selected: 0,
            agg_token_state: TableState::default(),
            agg_token_selected: 0,
            agg_liq_state: TableState::default(),
            agg_liq_selected: 0,
            agg_strat_state: TableState::default(),
            agg_strat_selected: 0,
            source_view: false,
            source_state: TableState::default(),
            source_selected: 0,
            filter_text: String::new(),
            filter_active: false,
            liq_filter: LiqFilter::All,
            modal: None,
            running: true,
            price_refresh_requested: true, // fetch on startup
            balance_refresh_requested: false,
            data_path,
            status_message: String::new(),
        }
    }

    pub fn handle_paste(&mut self, text: &str) {
        // Paste into active modal field
        if let Some(ModalState::UpdateBalance(form) | ModalState::EditPosition(form) | ModalState::AddPosition(form)) = &mut self.modal {
            let clean: String = text.chars().filter(|c| !c.is_control()).collect();
            form.fields[form.focused].value.push_str(&clean);
        } else if self.filter_active {
            let clean: String = text.chars().filter(|c| !c.is_control()).collect();
            self.filter_text.push_str(&clean);
            self.table_selected = 0;
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        // Ctrl+C always quits
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.running = false;
            return;
        }

        // Modal input
        if let Some(ref mut modal) = self.modal {
            match modal {
                ModalState::Help => {
                    if matches!(key.code, KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?')) {
                        self.modal = None;
                    }
                }
                ModalState::ConfirmDelete { real_idx, .. } => {
                    match key.code {
                        KeyCode::Char('y') | KeyCode::Char('Y') => {
                            let idx = *real_idx;
                            self.modal = None;
                            self.delete_position(idx);
                        }
                        _ => {
                            self.modal = None;
                        }
                    }
                }
                ModalState::EditPosition(form) | ModalState::UpdateBalance(form) | ModalState::AddPosition(form) => {
                    match key.code {
                        KeyCode::Esc => {
                            self.modal = None;
                        }
                        KeyCode::Tab => {
                            form.focused = (form.focused + 1) % form.fields.len();
                        }
                        KeyCode::BackTab => {
                            if form.focused == 0 {
                                form.focused = form.fields.len() - 1;
                            } else {
                                form.focused -= 1;
                            }
                        }
                        KeyCode::Backspace => {
                            form.fields[form.focused].value.pop();
                        }
                        KeyCode::Char(c) => {
                            form.fields[form.focused].value.push(c);
                        }
                        KeyCode::Enter => {
                            self.execute_operation();
                        }
                        _ => {}
                    }
                }
            }
            return;
        }

        // Filter mode
        if self.filter_active {
            match key.code {
                KeyCode::Esc => {
                    self.filter_active = false;
                    self.filter_text.clear();
                    self.table_selected = 0;
                }
                KeyCode::Enter => {
                    self.filter_active = false;
                }
                KeyCode::Backspace => {
                    self.filter_text.pop();
                    self.table_selected = 0;
                }
                KeyCode::Char(c) => {
                    self.filter_text.push(c);
                    self.table_selected = 0;
                }
                _ => {}
            }
            return;
        }

        // Normal mode
        match key.code {
            KeyCode::Char('q') => self.running = false,
            KeyCode::Char('1') => { self.active_tab = Tab::Positions; }
            KeyCode::Char('2') => { self.active_tab = Tab::ByToken; }
            KeyCode::Char('3') => { self.active_tab = Tab::ByLiquidity; }
            KeyCode::Char('4') => { self.active_tab = Tab::ByStrategy; }
            KeyCode::Tab => {
                self.active_tab = match self.active_tab {
                    Tab::Positions => Tab::ByToken,
                    Tab::ByToken => Tab::ByLiquidity,
                    Tab::ByLiquidity => Tab::ByStrategy,
                    Tab::ByStrategy => Tab::Positions,
                };
            }
            KeyCode::Char('j') | KeyCode::Down => {
                let sel = self.active_selected_mut();
                *sel = sel.saturating_add(1);
            }
            KeyCode::Char('k') | KeyCode::Up => {
                let sel = self.active_selected_mut();
                *sel = sel.saturating_sub(1);
            }
            KeyCode::Char('J') => {
                self.move_position_down();
            }
            KeyCode::Char('K') => {
                self.move_position_up();
            }
            KeyCode::Char('g') => *self.active_selected_mut() = 0,
            KeyCode::Char('G') => *self.active_selected_mut() = usize::MAX,
            KeyCode::Char('/') => {
                self.filter_active = true;
                self.filter_text.clear();
            }
            KeyCode::Char('u') if self.active_tab == Tab::Positions => {
                self.open_update_balance();
            }
            KeyCode::Char('d') if self.active_tab == Tab::Positions => {
                self.confirm_delete();
            }
            KeyCode::Char('l') if self.active_tab == Tab::Positions => {
                self.cycle_liquidity();
            }
            KeyCode::Char('e') if self.active_tab == Tab::Positions => {
                self.open_edit_position();
            }
            KeyCode::Enter if self.active_tab == Tab::Positions => {
                self.open_explorer();
            }
            KeyCode::Char('a') if self.active_tab == Tab::Positions => {
                self.open_add_position();
            }
            KeyCode::Char('s') => {
                self.source_view = !self.source_view;
            }
            KeyCode::Char('i') => {
                self.liq_filter = self.liq_filter.next();
                self.table_selected = 0;
            }
            KeyCode::Char('p') => {
                self.price_refresh_requested = true;
                self.status_message = "Refreshing prices...".to_string();
            }
            KeyCode::Char('b') => {
                self.balance_refresh_requested = true;
                self.status_message = "Refreshing balances...".to_string();
            }
            KeyCode::Char('?') => {
                self.modal = Some(ModalState::Help);
            }
            _ => {}
        }
    }

    fn open_explorer(&self) {
        let filtered: Vec<&Position> = crate::data::portfolio::filter_positions(
            &self.positions,
            &self.filter_text,
            self.liq_filter,
        );
        if let Some(pos) = filtered.get(self.table_selected) {
            if let Some(url) = explorer_url(&pos.token, &pos.neuron) {
                std::process::Command::new("open")
                    .arg(&url)
                    .spawn()
                    .ok();
            }
        }
    }

    fn open_update_balance(&mut self) {
        let filtered: Vec<&Position> = crate::data::portfolio::filter_positions(
            &self.positions,
            &self.filter_text,
            self.liq_filter,
        );
        if let Some(pos) = filtered.get(self.table_selected) {
            let form = OperationForm {
                fields: vec![
                    FormField { label: "Amount", value: pos.amount.normalize().to_string() },
                ],
                focused: 0,
            };
            self.modal = Some(ModalState::UpdateBalance(form));
        }
    }

    fn open_edit_position(&mut self) {
        let filtered: Vec<&Position> = crate::data::portfolio::filter_positions(
            &self.positions,
            &self.filter_text,
            self.liq_filter,
        );
        if let Some(pos) = filtered.get(self.table_selected) {
            let form = OperationForm {
                fields: vec![
                    FormField { label: "Source", value: pos.source.clone() },
                    FormField { label: "Strategy", value: pos.strategy.clone() },
                    FormField { label: "Neuron", value: pos.neuron.clone() },
                ],
                focused: 0,
            };
            self.modal = Some(ModalState::EditPosition(form));
        }
    }

    fn open_add_position(&mut self) {
        let form = OperationForm {
            fields: vec![
                FormField { label: "Source", value: String::new() },
                FormField { label: "Token", value: String::new() },
                FormField { label: "Strategy", value: String::new() },
                FormField { label: "Neuron", value: String::new() },
            ],
            focused: 0,
        };
        self.modal = Some(ModalState::AddPosition(form));
    }

    fn cycle_liquidity(&mut self) {
        if let Some(real_idx) = self.selected_real_index() {
            let pos = &mut self.positions[real_idx];
            // The next horizon, as a day that far from today.
            pos.set_unlock(Unlock::from_horizon(pos.liquidity.next(), today()));
            let new_liq = pos.liquidity.as_str().to_string();
            let token = pos.token.clone();
            crate::data::position::save_positions(&self.data_path, &self.positions).ok();
            self.status_message = format!("{} -> liq: {}", token, new_liq);
        }
    }

    fn move_position_up(&mut self) {
        if self.active_tab != Tab::Positions || self.filter_active {
            return;
        }
        if !self.filter_text.is_empty() {
            self.status_message = "Clear filter first to reorder".to_string();
            return;
        }
        let idx = self.table_selected;
        if idx == 0 || idx >= self.positions.len() {
            return;
        }
        self.positions.swap(idx, idx - 1);
        self.table_selected = idx - 1;
        crate::data::position::save_positions(&self.data_path, &self.positions).ok();
    }

    fn move_position_down(&mut self) {
        if self.active_tab != Tab::Positions || self.filter_active {
            return;
        }
        if !self.filter_text.is_empty() {
            self.status_message = "Clear filter first to reorder".to_string();
            return;
        }
        let idx = self.table_selected;
        if idx + 1 >= self.positions.len() {
            return;
        }
        self.positions.swap(idx, idx + 1);
        self.table_selected = idx + 1;
        crate::data::position::save_positions(&self.data_path, &self.positions).ok();
    }

    fn confirm_delete(&mut self) {
        if let Some(real_idx) = self.selected_real_index() {
            let pos = &self.positions[real_idx];
            self.modal = Some(ModalState::ConfirmDelete {
                token: format!("{} {} ({})", pos.source, pos.token, pos.amount.normalize()),
                real_idx,
            });
        }
    }

    fn delete_position(&mut self, real_idx: usize) {
        if real_idx < self.positions.len() {
            let removed = self.positions.remove(real_idx);
            crate::data::position::save_positions(&self.data_path, &self.positions).ok();
            self.status_message = format!("Deleted {} {} ({})", removed.source, removed.token, removed.amount);
            if self.table_selected > 0 {
                self.table_selected -= 1;
            }
        }
    }

    fn active_selected_mut(&mut self) -> &mut usize {
        if self.source_view && self.active_tab != Tab::Positions {
            return &mut self.source_selected;
        }
        match self.active_tab {
            Tab::Positions => &mut self.table_selected,
            Tab::ByToken => &mut self.agg_token_selected,
            Tab::ByLiquidity => &mut self.agg_liq_selected,
            Tab::ByStrategy => &mut self.agg_strat_selected,
        }
    }

    pub fn clamp_selection(&mut self, max: usize) {
        if max == 0 {
            self.table_selected = 0;
        } else if self.table_selected >= max {
            self.table_selected = max - 1;
        }
        self.table_state.select(Some(self.table_selected));
    }

    pub fn clamp_agg_selection(selected: &mut usize, state: &mut TableState, max: usize) {
        if max == 0 {
            *selected = 0;
        } else if *selected >= max {
            *selected = max - 1;
        }
        state.select(Some(*selected));
    }

    pub fn update_prices(&mut self, prices: Vec<crate::price::coingecko::PriceData>) {
        for p in &prices {
            self.price_cache.update(p.symbol.clone(), p.eth, p.usd);
        }

        self.eth_usd_price = self.price_cache.get_eth_usd();
        self.last_price_update = Some(chrono::Utc::now());

        // Hardcode fiat prices: 1 USD = $1, 1 USDT ≈ $1
        if self.eth_usd_price != Decimal::ZERO {
            let usd_eth = Decimal::ONE / self.eth_usd_price;
            self.price_cache.update("USD".to_string(), usd_eth, Decimal::ONE);
        }

        // Update position prices
        for pos in &mut self.positions {
            if let Some(price_eth) = self.price_cache.get_price_eth(&pos.token) {
                pos.price_eth = price_eth;
            }
            pos.recalculate(self.eth_usd_price);
        }

        self.price_cache.save_to_disk().ok();
        self.status_message = format!(
            "Prices updated ({} tokens)",
            prices.len()
        );
    }

    pub fn apply_balance_overrides(&mut self, overrides: Vec<crate::price::lighter::BalanceOverride>) {
        for ov in &overrides {
            for pos in &mut self.positions {
                if pos.strategy == ov.strategy
                    && pos.neuron == ov.neuron
                    && ov.token.as_ref().is_none_or(|t| &pos.token == t)
                {
                    pos.amount = ov.amount;
                    // Ensure stablecoin price is set even if fiat fetch hasn't arrived yet
                    // (lighter "war" positions are USD-denominated; others price separately)
                    if pos.has_strategy("war")
                        && pos.price_eth == Decimal::ZERO
                        && self.eth_usd_price != Decimal::ZERO
                    {
                        pos.price_eth = Decimal::ONE / self.eth_usd_price;
                    }
                    pos.recalculate(self.eth_usd_price);
                }
            }
        }
        if !overrides.is_empty() {
            self.status_message = format!("{} balance(s) updated", overrides.len());
        }
    }

    fn execute_operation(&mut self) {
        let modal = self.modal.take();
        match modal {
            Some(ModalState::EditPosition(form)) => {
                let new_source = form.fields[0].value.trim().to_string();
                let new_strategy = crate::data::position::normalize_strategies(&form.fields[1].value);
                let new_neuron = form.fields[2].value.clone();
                if let Some(real_idx) = self.selected_real_index() {
                    self.positions[real_idx].source = new_source;
                    self.positions[real_idx].strategy = new_strategy;
                    self.positions[real_idx].neuron = new_neuron;
                    crate::data::position::save_positions(&self.data_path, &self.positions).ok();
                    let token = self.positions[real_idx].token.clone();
                    self.status_message = format!("{} updated", token);
                }
            }
            Some(ModalState::UpdateBalance(form)) => {
                let amount_str = &form.fields[0].value;
                let amount = match amount_str.parse::<Decimal>() {
                    Ok(a) => a,
                    Err(_) => {
                        self.status_message = "Invalid amount".to_string();
                        return;
                    }
                };
                if let Some(real_idx) = self.selected_real_index() {
                    let old = self.positions[real_idx].amount;
                    self.positions[real_idx].amount = amount;
                    self.positions[real_idx].recalculate(self.eth_usd_price);
                    crate::data::position::save_positions(&self.data_path, &self.positions).ok();
                    let token = self.positions[real_idx].token.clone();
                    self.status_message = format!("{} {} -> {}", token, old.normalize(), amount.normalize());
                }
            }
            Some(ModalState::AddPosition(form)) => {
                let source = form.fields[0].value.trim().to_string();
                let token = form.fields[1].value.trim().to_uppercase();
                let strategy = crate::data::position::normalize_strategies(&form.fields[2].value);
                let neuron = form.fields[3].value.trim().to_string();

                if source.is_empty() || token.is_empty() {
                    self.status_message = "Source and Token are required".to_string();
                    return;
                }

                use crate::data::position::Liquidity;

                let new_pos = Position {
                    source,
                    token: token.clone(),
                    kind: Kind::Coin,
                    unlock: Unlock::Now,
                    liquidity: Liquidity::Now,
                    strategy,
                    amount: Decimal::ZERO,
                    price_eth: Decimal::ZERO,
                    valuation_eth: Decimal::ZERO,
                    valuation_usd: Decimal::ZERO,
                    pieces: None,
                    supply: None,
                    cap: None,
                    osx: String::new(),
                    android: String::new(),
                    chrome: String::new(),
                    terminal: String::new(),
                    neuron,
                };

                // Insert after current selection
                let insert_idx = self.selected_real_index()
                    .map(|i| i + 1)
                    .unwrap_or(self.positions.len());
                self.positions.insert(insert_idx, new_pos);
                crate::data::position::save_positions(&self.data_path, &self.positions).ok();
                self.status_message = format!("Added {}", token);
                self.table_selected = insert_idx;
            }
            _ => {}
        }
    }

    fn selected_real_index(&self) -> Option<usize> {
        // The same filter the table is drawn with: the row under the cursor is
        // the row an operation lands on.
        crate::data::portfolio::filter_indices(&self.positions, &self.filter_text, self.liq_filter)
            .get(self.table_selected)
            .copied()
    }
}

pub(crate) fn explorer_url(token: &str, neuron: &str) -> Option<String> {
    let addr = neuron.trim();
    if addr.is_empty() || addr == "todo" {
        return None;
    }

    // The token names its chain better than the shape of the address does:
    // a Qubitcoin address looks like Bitcoin's, a Sui one like Ethereum's.
    match token.to_uppercase().as_str() {
        "QTC" => return Some(format!("https://explorer.superquantum.io/address/{}", addr)),
        "ALPH" => return Some(format!("https://explorer.alephium.org/addresses/{}", addr)),
        "SUI" => return Some(format!("https://suiscan.xyz/mainnet/account/{}", addr)),
        "ALEO" => return Some(format!("https://explorer.aleo.org/address/{}", addr)),
        "XTZ" => return Some(format!("https://tzkt.io/{}", addr)),
        "XEL" => return Some(format!("https://explorer.xelis.io/accounts/{}", addr)),
        "KAS" => return Some(format!("https://explorer.kaspa.org/addresses/{}", addr)),
        "NOID" => return Some(format!("https://noidexplorer.org/address/{}", addr)),
        // An ICP account is 64 hex digits; the dashboard's front page says
        // nothing about where the money is, so anything else gets no link.
        "ICP" if addr.len() == 64 && addr.chars().all(|c| c.is_ascii_hexdigit()) => {
            return Some(format!("https://dashboard.internetcomputer.org/account/{}", addr));
        }
        // Neuron ids, `id+id`: the first one opens on the dashboard.
        "ICP" => {
            let first = addr.split('+').next().unwrap_or("").trim();
            let is_id = !first.is_empty() && first.len() <= 20 && first.chars().all(|c| c.is_ascii_digit());
            return is_id.then(|| format!("https://dashboard.internetcomputer.org/neuron/{}", first));
        }
        // A wallet descriptor or an extended key is never shown to an explorer.
        "BTC" if addr.contains('(') || addr.contains("pub") => return None,
        "BTC" => return Some(format!("https://mempool.space/address/{}", addr)),
        // Chains that hide balances have no page for an address.
        "XMR" | "ZEPH" | "ZRS" | "ZYS" | "DERO" | "GRIN" | "BEAM" | "IRON" => return None,
        // `cyb/…` names a place in the app, only a bostrom address has a page.
        "GBOOT" if !addr.starts_with("bostrom1") => return None,
        _ => {}
    }

    // Ethereum-like 0x addresses
    if addr.starts_with("0x") {
        let url = match token.to_uppercase().as_str() {
            "ARB" => format!("https://arbiscan.io/address/{}", addr),
            "OP" => format!("https://optimistic.etherscan.io/address/{}", addr),
            "STRK" => format!("https://starkscan.co/contract/{}", addr),
            "AVAX" => format!("https://snowtrace.io/address/{}", addr),
            "GLMR" => format!("https://moonscan.io/address/{}", addr),
            "CTXC" => format!("https://cerebroscan.com/address/{}", addr),
            "ALPH" => format!("https://explorer.alephium.org/addresses/{}", addr),
            "ALEO" => format!("https://explorer.aleo.org/address/{}", addr),
            "TIG" | "ALLO" => format!("https://etherscan.io/address/{}", addr),
            _ => format!("https://etherscan.io/address/{}", addr),
        };
        return Some(url);
    }

    // Bitcoin
    if addr.starts_with("bc1") {
        return Some(format!("https://mempool.space/address/{}", addr));
    }

    // Cosmos ecosystem
    if addr.starts_with("cosmos1") {
        return Some(format!("https://www.mintscan.io/cosmos/address/{}", addr));
    }
    if addr.starts_with("osmo1") {
        return Some(format!("https://www.mintscan.io/osmosis/address/{}", addr));
    }
    if addr.starts_with("akash1") {
        return Some(format!("https://www.mintscan.io/akash/address/{}", addr));
    }
    if addr.starts_with("celestia1") {
        return Some(format!("https://www.mintscan.io/celestia/address/{}", addr));
    }
    if addr.starts_with("gravity1") {
        return Some(format!("https://www.mintscan.io/gravity-bridge/address/{}", addr));
    }
    if addr.starts_with("nomic1") {
        return Some(format!("https://www.mintscan.io/nomic/address/{}", addr));
    }
    if addr.starts_with("gonka1") {
        return Some(format!("https://node1.gonka.ai:8443/dashboard/gonka/account/{}", addr));
    }
    if addr.starts_with("genesis1") {
        return Some(format!("https://www.mintscan.io/genesis-l1/address/{}", addr));
    }
    if addr.starts_with("allo1") {
        return Some(format!("https://www.mintscan.io/allora/address/{}", addr));
    }
    if addr.starts_with("znam1") {
        return Some(format!("https://namada.info/address/{}", addr));
    }

    // Polkadot ecosystem
    if addr.starts_with("5") && addr.len() > 40 && token == "TAO" {
        return Some(format!("https://taostats.io/account/{}", addr));
    }
    if (addr.starts_with("1") || addr.starts_with("5") || addr.starts_with("Y") || addr.starts_with("d"))
        && addr.len() > 40
    {
        return Some(format!("https://polkadot.subscan.io/account/{}", addr));
    }

    // Solana
    if token == "SOL" {
        return Some(format!("https://solscan.io/account/{}", addr));
    }

    // TON
    if token == "TON" {
        return Some(format!("https://tonscan.org/address/{}", addr));
    }

    // Cardano
    if addr.starts_with("01") && addr.len() > 100 && token == "ADA" {
        return Some(format!("https://cardanoscan.io/address/{}", addr));
    }

    // NEAR
    if addr.ends_with(".near") {
        return Some(format!("https://nearblocks.io/address/{}", addr));
    }

    // SUI
    if addr.starts_with("0x") {
        return Some(format!("https://suiscan.xyz/mainnet/account/{}", addr));
    }

    // Stacks
    if addr.starts_with("SP") {
        return Some(format!("https://explorer.hiro.so/address/{}", addr));
    }

    // Ergo
    if addr.starts_with("9") && token == "ERGO" {
        return Some(format!("https://explorer.ergoplatform.com/en/addresses/{}", addr));
    }

    // CKB
    if addr.starts_with("ckb1") {
        return Some(format!("https://explorer.nervos.org/address/{}", addr));
    }

    // Handshake
    if addr.starts_with("hs1") {
        return Some(format!("https://e.hnsfans.com/address/{}", addr));
    }

    // Arweave
    if token == "AR" {
        return Some(format!("https://viewblock.io/arweave/address/{}", addr));
    }

    // DESO
    if token == "DESO" {
        return Some(format!("https://explorer.deso.org/?public-key={}", addr));
    }

    // DOT
    if token == "DOT" {
        return Some(format!("https://polkadot.subscan.io/account/{}", addr));
    }

    // QRL
    if addr.starts_with("Q") {
        return Some(format!("https://explorer.theqrl.org/a/{}", addr));
    }

    // Aeternity
    if addr.starts_with("ak_") {
        return Some(format!("https://aescan.io/accounts/{}", addr));
    }

    // Cyber/Bostrom
    if addr.starts_with("cyb/") || token == "GBOOT" {
        return Some(format!("https://cyb.ai/network/bostrom/contract/{}", addr));
    }

    // Qubitcoin
    if token == "QTC" {
        return Some(format!("https://explorer.superquantum.io/address/{}", addr));
    }

    // Grin
    if token == "GRIN" {
        return None; // Grin uses Slatepack, no address explorer
    }

    // MANA (Decentraland) - same as ETH address
    // FOAM - same as ETH address

    // Fallback: if it looks like a URL-safe string, don't try
    None
}

#[cfg(test)]
mod tests {
    use super::explorer_url;

    fn host(token: &str, neuron: &str) -> Option<String> {
        explorer_url(token, neuron).map(|u| u.split('/').nth(2).unwrap().to_string())
    }

    #[test]
    fn the_token_decides_before_the_shape_of_the_address() {
        // Each of these used to follow the address's look to another chain.
        assert_eq!(host("QTC", "bc1qexample").as_deref(), Some("explorer.superquantum.io"));
        assert_eq!(host("SUI", "0x8322c5be").as_deref(), Some("suiscan.xyz"));
        assert_eq!(host("ALPH", &format!("14{}", "a".repeat(43))).as_deref(), Some("explorer.alephium.org"));
        assert_eq!(host("DERO", &format!("dero1{}", "q".repeat(60))), None);
        assert_eq!(host("ETH", "0xd8dA6BF2").as_deref(), Some("etherscan.io"));
        assert_eq!(host("BTC", "bc1qexample").as_deref(), Some("mempool.space"));
    }

    #[test]
    fn an_icp_account_links_to_its_own_page() {
        let account = "ab".repeat(32);
        assert_eq!(
            explorer_url("ICP", &account).unwrap(),
            format!("https://dashboard.internetcomputer.org/account/{}", account)
        );
        // A principal or a note is not an account: no link beats a link to the front page.
        assert_eq!(explorer_url("ICP", "nns"), None);
        assert_eq!(explorer_url("ICP", "27+28").unwrap(), "https://dashboard.internetcomputer.org/neuron/27");
    }

    #[test]
    fn a_wallet_key_never_goes_to_an_explorer() {
        assert_eq!(explorer_url("BTC", "wpkh(xpub6CUGRUo)"), None);
        assert_eq!(explorer_url("BTC", "zpub6rFR7y4Q2"), None);
        assert_eq!(explorer_url("BTC", "tr(xpub6CUGRUo)"), None);
    }

    #[test]
    fn a_place_in_the_app_is_not_an_address() {
        assert_eq!(explorer_url("GBOOT", "cyb/sigma"), None);
        assert_eq!(host("GBOOT", "bostrom1abc").as_deref(), Some("cyb.ai"));
        assert_eq!(explorer_url("ETH", "todo"), None);
        assert_eq!(explorer_url("ETH", ""), None);
    }
}
