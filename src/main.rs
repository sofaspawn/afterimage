use afterimage::experiment::{Grade, Intervention, Investigation, Trial};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, enable_raw_mode},
};
use ratatui::prelude::*;
use std::io;

mod ui;

#[derive(Default, PartialEq)]
enum Page {
    #[default]
    Start,
    Trials,
    Files,
    Conclusion,
}

#[derive(Default)]
struct App {
    run: Option<Investigation>,
    page: Page,
    trial: usize,
    file: usize,
    comparison: Option<usize>,
    help: bool,
    scroll: usize,
    message: String,
}

// Restore on unwinding out of the UI. A caught worker panic must leave
// the alternate screen intact so the execution error can still be read.
struct Screen;
impl Drop for Screen {
    fn drop(&mut self) {
        ratatui::restore();
    }
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let _screen = Screen;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut app = App::default();
    loop {
        terminal.draw(|frame| app.draw(frame))?;
        if let Event::Key(key) = event::read()?
            && key.kind != KeyEventKind::Release
        {
            if key.code == KeyCode::Char('q')
                || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
            {
                break Ok(());
            }
            if let Err(err) = app.key(key.code) {
                app.message = format!("Error: {err}");
            }
        }
    }
}

fn label(trial: &Trial) -> String {
    match &trial.intervention {
        Intervention::Clean => "Clean".into(),
        Intervention::Exposed => "Exposed".into(),
        Intervention::Remove(name) => format!("Remove {name}"),
        Intervention::Restore(name) => format!("Restore {name}"),
        Intervention::Manual(name) => format!("Replay without {name}"),
    }
}
impl App {
    fn key(&mut self, key: KeyCode) -> io::Result<()> {
        use KeyCode::*;
        match key {
            PageDown => {
                self.scroll += 2;
                return Ok(());
            }
            PageUp => {
                self.scroll = self.scroll.saturating_sub(2);
                return Ok(());
            }
            _ => self.scroll = 0,
        }
        self.message.clear();
        if key == Char('?') || (self.help && key == Esc) {
            self.help = !self.help;
            return Ok(());
        }
        if self.help {
            return Ok(());
        }
        if key == Esc {
            self.page = match self.page {
                Page::Files | Page::Conclusion => Page::Trials,
                _ => Page::Start,
            };
            return Ok(());
        }
        if self.page == Page::Start {
            if key == Enter {
                if self.run.is_none() {
                    self.run = Some(Investigation::run()?);
                    self.trial = 1;
                }
                self.page = Page::Trials;
            }
            return Ok(());
        }
        let run = self.run.as_mut().unwrap();
        let files = run.report.added();
        let n = run.report.trials.len();
        match key {
            Char('e') => {
                let dir = std::env::current_dir()?;
                self.message = match run.report.export_next(&dir) {
                    Ok(path) => format!("Saved {}", path.display()),
                    Err(err) => format!("Export failed: {} ({err})", dir.display()),
                };
            }
            Char('b') if self.page == Page::Trials => {
                if let Some(previous) = self.comparison.take() {
                    self.trial = previous;
                } else {
                    let target =
                        if run.report.trials[self.trial].intervention == Intervention::Exposed {
                            Intervention::Clean
                        } else {
                            Intervention::Exposed
                        };
                    if let Some(index) = run
                        .report
                        .trials
                        .iter()
                        .position(|t| t.intervention == target)
                    {
                        self.comparison = Some(self.trial);
                        self.trial = index;
                    }
                }
            }
            Char('c') => self.page = Page::Conclusion,
            Tab | BackTab => {
                self.page = match (&self.page, key) {
                    (Page::Trials, Tab) | (Page::Conclusion, BackTab) if !files.is_empty() => {
                        Page::Files
                    }
                    (Page::Trials, _) | (Page::Files, Tab) => Page::Conclusion,
                    _ => Page::Trials,
                }
            }
            Enter if self.page == Page::Trials && !files.is_empty() => self.page = Page::Files,
            Char('r') if self.page == Page::Files => {
                run.rerun(&files[self.file])?;
                self.comparison = None;
                self.trial = n;
                self.page = Page::Trials;
            }
            Left | Up | Char('k') | Right | Down | Char('j') => {
                let forward = matches!(key, Right | Down | Char('j'));
                let (cursor, len) = match self.page {
                    Page::Trials => {
                        self.comparison = None;
                        (&mut self.trial, n)
                    }
                    Page::Files => (&mut self.file, files.len()),
                    _ => return Ok(()),
                };
                *cursor = if forward {
                    (*cursor + 1) % len
                } else {
                    (*cursor + len - 1) % len
                };
            }
            _ => {}
        }
        if matches!(key, Enter | Tab | BackTab) && self.page == Page::Files {
            match &run.report.trials[self.trial].intervention {
                Intervention::Remove(path)
                | Intervention::Manual(path)
                | Intervention::Restore(path) => {
                    if let Some(index) = files.iter().position(|file| file == path) {
                        self.file = index;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}
