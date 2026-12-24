use anyhow::Result;
use crossterm::event::{self, Event, KeyEvent, KeyEventKind};
use std::time::Duration;

pub enum AppEvent {
    Keys(Vec<KeyEvent>),
    Paste(String),
    Tick,
}

pub fn poll_event(tick_rate: Duration) -> Result<AppEvent> {
    if event::poll(tick_rate)? {
        let mut keys: Vec<KeyEvent> = Vec::new();
        let mut paste_text: Option<String> = None;
        // Drain all pending events to avoid queue buildup from mouse/scroll events
        loop {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    keys.push(key);
                }
                Event::Paste(text) => {
                    paste_text = Some(text);
                }
                _ => {}
            }
            // Check if more events are immediately available
            if !event::poll(Duration::ZERO)? {
                break;
            }
        }
        if let Some(text) = paste_text {
            return Ok(AppEvent::Paste(text));
        }
        if !keys.is_empty() {
            return Ok(AppEvent::Keys(keys));
        }
    }
    Ok(AppEvent::Tick)
}
