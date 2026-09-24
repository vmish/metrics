use std::io;
use std::iter::Iterator;
use std::sync::LazyLock;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyEvent, KeyEventKind};

static DELAY: LazyLock<Duration> = LazyLock::new(|| {
    if let Some(s) = std::env::args().nth(2)
        && let Ok(f) = s.parse()
        && f > 0.0
    {
        Duration::from_secs_f64(f)
    } else {
        Duration::from_secs(1)
    }
});

pub struct InputEvents;

impl InputEvents {
    pub fn next() -> io::Result<Option<KeyEvent>> {
        if event::poll(*DELAY)? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => return Ok(Some(key)),
                _ => {}
            }
        }
        Ok(None)
    }
}
