use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::layout::Alignment;
use ratatui::text::Text;
use ratatui::widgets::{Block, Borders, Row, Table, Cell};

use crate::app::App;
use crate::data::portfolio::{aggregate_by_token, aggregate_by_liquidity, aggregate_by_strategy, positions_by_source, AggRow, SourceRow};

pub fn render_by_token(frame: &mut Frame, app: &mut App, area: Rect, focused: bool) {
    let rows = aggregate_by_token(&app.positions);
    App::clamp_agg_selection(&mut app.agg_token_selected, &mut app.agg_token_state, rows.len());
    render_agg_table(frame, &mut app.agg_token_state, area, " 2:By Token ", &rows, focused, true);
}

pub fn render_by_liquidity(frame: &mut Frame, app: &mut App, area: Rect, focused: bool) {
    let rows = aggregate_by_liquidity(&app.positions);
    App::clamp_agg_selection(&mut app.agg_liq_selected, &mut app.agg_liq_state, rows.len());
    render_agg_table(frame, &mut app.agg_liq_state, area, " 3:By Liquidity ", &rows, focused, true);
}

pub fn render_by_strategy(frame: &mut Frame, app: &mut App, area: Rect, focused: bool) {
    let rows = aggregate_by_strategy(&app.positions);
    App::clamp_agg_selection(&mut app.agg_strat_selected, &mut app.agg_strat_state, rows.len());
    render_agg_table(frame, &mut app.agg_strat_state, area, " 4:By Strategy ", &rows, focused, true);
}

pub fn render_by_source(frame: &mut Frame, app: &mut App, area: Rect) {
    let data = positions_by_source(&app.positions);
    App::clamp_agg_selection(&mut app.source_selected, &mut app.source_state, data.len());

    let header = Row::new(vec![
        Cell::from("Source"),
        Cell::from("Token"),
        Cell::from("Neuron"),
        Cell::from("Amount"),
        Cell::from("ETH Val"),
        Cell::from("USD Val"),
    ])
    .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD));

    let rows: Vec<Row> = data
        .iter()
        .map(|r| match r {
            SourceRow::Header { source, count, total_eth, total_usd } => {
                let eth_v: f64 = total_eth.to_string().parse().unwrap_or(0.0);
                let usd_v: f64 = total_usd.to_string().parse().unwrap_or(0.0);
                Row::new(vec![
                    Cell::from(format!("── {}", source)),
                    Cell::from(format!("({})", count)),
                    Cell::from(""),
                    Cell::from(""),
                    right_cell(format_number_with_commas(eth_v, 2)),
                    right_cell(format!("${}", format_number_with_commas(usd_v, 2))),
                ])
                .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            }
            SourceRow::Position { token, neuron, amount, eth_val, usd_val } => {
                let eth_v: f64 = eth_val.to_string().parse().unwrap_or(0.0);
                let usd_v: f64 = usd_val.to_string().parse().unwrap_or(0.0);
                let amt: f64 = amount.to_string().parse().unwrap_or(0.0);
                let neuron_short = if neuron.len() > 14 {
                    format!("{}..{}", &neuron[..6], &neuron[neuron.len()-4..])
                } else {
                    neuron.clone()
                };
                Row::new(vec![
                    Cell::from(""),
                    Cell::from(token.as_str()),
                    Cell::from(neuron_short),
                    right_cell(format_number_with_commas(amt, 4)),
                    right_cell(format_number_with_commas(eth_v, 2)),
                    right_cell(format!("${}", format_number_with_commas(usd_v, 2))),
                ])
            }
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(24),  // Source
            Constraint::Percentage(10),  // Token
            Constraint::Percentage(16),  // Neuron
            Constraint::Percentage(16),  // Amount
            Constraint::Percentage(16),  // ETH Val
            Constraint::Percentage(18),  // USD Val
        ],
    )
    .header(header)
    .row_highlight_style(Style::default().fg(Color::Black).bg(Color::Green))
    .block(Block::default().borders(Borders::TOP).title(" 5:By Source ")
        .border_style(Style::default().fg(Color::Cyan)));

    frame.render_stateful_widget(table, area, &mut app.source_state);
}

fn render_agg_table(frame: &mut Frame, state: &mut ratatui::widgets::TableState, area: Rect, title: &str, data: &[AggRow], focused: bool, top_border: bool) {
    let header = Row::new(vec![
        Cell::from("Name"),
        Cell::from("ETH Val"),
        Cell::from("USD Val"),
        Cell::from("%"),
        Cell::from("Count"),
    ])
    .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD));

    let rows: Vec<Row> = data
        .iter()
        .map(|r| {
            let eth_v: f64 = r.total_eth.to_string().parse().unwrap_or(0.0);
            let usd_v: f64 = r.total_usd.to_string().parse().unwrap_or(0.0);
            let eth_str = format_number_with_commas(eth_v, 2);
            let usd_str = format!("${}", format_number_with_commas(usd_v, 2));

            Row::new(vec![
                Cell::from(r.label.as_str()),
                right_cell(eth_str),
                right_cell(usd_str),
                right_cell(format!("{:.1}%", r.pct)),
                right_cell(format!("{}", r.count)),
            ])
        })
        .collect();

    let border_color = if focused { Color::Cyan } else { Color::DarkGray };

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(25),  // Name
            Constraint::Percentage(20),  // ETH Val
            Constraint::Percentage(25),  // USD Val
            Constraint::Percentage(15),  // %
            Constraint::Percentage(15),  // Count
        ],
    )
    .header(header)
    .row_highlight_style(if focused {
        Style::default().fg(Color::Black).bg(Color::Green)
    } else {
        Style::default()
    })
    .block({
        let mut block = Block::default().title(title)
            .border_style(Style::default().fg(border_color));
        if top_border { block = block.borders(Borders::TOP); }
        block
    });

    frame.render_stateful_widget(table, area, state);
}

fn right_cell(s: String) -> Cell<'static> {
    Cell::from(Text::from(s).alignment(Alignment::Right))
}

pub(crate) fn format_number_with_commas(v: f64, decimals: usize) -> String {
    let abs = v.abs();
    let s = format!("{:.prec$}", abs, prec = decimals);
    let parts: Vec<&str> = s.split('.').collect();
    let int_part = parts[0];
    let mut result = String::new();
    for (i, c) in int_part.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    let formatted: String = result.chars().rev().collect();
    let with_dec = if parts.len() > 1 {
        format!("{}.{}", formatted, parts[1])
    } else {
        formatted
    };
    if v < 0.0 { format!("-{}", with_dec) } else { with_dec }
}
