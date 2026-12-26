use super::*;
use ratatui::{
    crossterm::event::{self, Event, KeyCode},
    widgets::{Block, Paragraph},
};
pub fn live() -> Res<()> {
    let mut t = ratatui::init();
    let run = || -> Res<()> {
        loop {
            let s = disk::stats()?;
            let text = format!(
                "Requests  {}\nTokens saved  {}\nMasked  {}\nEstimated USD  {}\n\nPress q to exit",
                s["requests"], s["tokens_saved"], s["masked"], s["estimated_usd"]
            );
            t.draw(|f| {
                f.render_widget(
                    Paragraph::new(text).block(Block::bordered().title(" CTP ")),
                    f.area(),
                )
            })?;
            if event::poll(std::time::Duration::from_secs(1))?
                && let Event::Key(k) = event::read()?
                && matches!(k.code, KeyCode::Char('q') | KeyCode::Esc)
            {
                break Ok(());
            }
        }
    };
    let mut run = run;
    let result = run();
    ratatui::restore();
    result
}
