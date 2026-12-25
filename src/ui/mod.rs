pub mod dashboard;
pub mod table;
pub mod aggregation;
pub mod input;
pub mod status_bar;

use ratatui::Frame;
use crate::app::{App, Tab, ModalState};

pub fn render(frame: &mut Frame, app: &mut App) {
    use ratatui::layout::{Layout, Constraint, Direction};
    use ratatui::widgets::{Block, Borders};
    use ratatui::style::{Style, Color};
    use ratatui::text::{Line, Span};

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),  // dashboard (hero number)
            Constraint::Min(10),   // main content
            Constraint::Length(1), // separator
            Constraint::Length(1), // status bar
        ])
        .split(frame.area());

    // Dashboard - hero number
    dashboard::render(frame, app, chunks[0]);

    // Main content: positions left, separator, aggregations right
    let main_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(65),  // positions table
            Constraint::Length(1),       // vertical separator
            Constraint::Percentage(35),  // aggregation panels
        ])
        .split(chunks[1]);

    // Left: positions table (always visible)
    let pos_focused = app.active_tab == Tab::Positions;
    table::render(frame, app, main_cols[0], pos_focused);

    // Vertical separator
    let vsep = Block::default()
        .borders(Borders::LEFT)
        .border_style(Style::default().fg(Color::DarkGray));
    frame.render_widget(vsep, main_cols[1]);

    // Right panel: source view or 3 stacked aggregation panels
    if app.source_view {
        aggregation::render_by_source(frame, app, main_cols[2]);
    } else {
        let right_panels = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(8), // By Liq (6 types + header + border)
                Constraint::Length(12), // By Strategy
                Constraint::Min(5),    // By Token (scrollable, fills rest)
            ])
            .split(main_cols[2]);

        aggregation::render_by_liquidity(frame, app, right_panels[0], app.active_tab == Tab::ByLiquidity);
        aggregation::render_by_strategy(frame, app, right_panels[1], app.active_tab == Tab::ByStrategy);
        aggregation::render_by_token(frame, app, right_panels[2], app.active_tab == Tab::ByToken);
    }

    // Separator
    let sep_block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::DarkGray));
    frame.render_widget(sep_block, chunks[2]);

    // Bottom row: status bar (left) + message (right), matching main columns
    let bottom_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(65),  // status bar under positions
            Constraint::Percentage(35),  // message under aggregations
        ])
        .split(chunks[3]);

    status_bar::render(frame, app, bottom_cols[0]);

    if !app.status_message.is_empty() {
        use ratatui::widgets::Paragraph;
        let msg = Paragraph::new(Line::from(Span::styled(
            format!(" {}", &app.status_message),
            Style::default().fg(Color::Yellow),
        )));
        frame.render_widget(msg, bottom_cols[1]);
    }

    // Modal overlay
    if let Some(ref modal) = app.modal {
        match modal {
            ModalState::UpdateBalance(_) | ModalState::EditPosition(_) | ModalState::AddPosition(_) => {
                input::render(frame, app);
            }
            ModalState::ConfirmDelete { token, .. } => {
                input::render_confirm_delete(frame, token);
            }
            ModalState::Help => {
                input::render_help(frame);
            }
        }
    }
}
