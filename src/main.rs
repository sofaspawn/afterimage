use afterimage::experiment::{Grade, Intervention, Investigation, Trial};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, enable_raw_mode},
};
use ratatui::{prelude::*, widgets::Paragraph};
use std::io;

const VIOLET: Color = Color::Rgb(194, 166, 255);
const DIM: Color = Color::Rgb(157, 156, 177);
const MINT: Color = Color::Rgb(133, 231, 185);
const PEACH: Color = Color::Rgb(255, 169, 130);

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
fn grade(grade: Grade) -> (&'static str, Color) {
    match grade {
        Grade::Pass => ("PASS", MINT),
        Grade::Fail => ("FAIL", PEACH),
        Grade::Error => ("ERROR", Color::Red),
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
                let path = std::env::current_dir()?.join("afterimage.json");
                self.message = match run.report.export(&path) {
                    Ok(()) => format!("Saved {}", path.display()),
                    Err(err) => format!("Export failed: {} ({err})", path.display()),
                };
            }
            Char('c') => self.page = Page::Conclusion,
            Enter if self.page == Page::Trials && !files.is_empty() => self.page = Page::Files,
            Char('r') if self.page == Page::Files => {
                run.rerun(&files[self.file])?;
                self.trial = n;
                self.page = Page::Trials;
            }
            Left | Up | Char('k') | Right | Down | Char('j') => {
                let forward = matches!(key, Right | Down | Char('j'));
                let (cursor, len) = match self.page {
                    Page::Trials => (&mut self.trial, n),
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
        Ok(())
    }

    fn content(&self, width: usize) -> (Vec<Line<'static>>, &'static str) {
        let mut rows = vec![];
        if !self.message.is_empty() {
            wrap(&mut rows, &self.message, width, VIOLET);
            rows.push(Line::default());
        }
        if self.help {
            wrap(
                &mut rows,
                "KEYS\n\nEnter   Run or resume, then inspect files\nj/k or arrows   Select trial or file\nr   Replay from exposed without selected file\nc   Conclusion from all observations\ne   Write afterimage.json in current directory (once)\nPgUp/PgDn   Scroll evidence\nEsc   Back     q   Quit\n\nOnly shared files are observed. Temporary directories provide no security isolation.",
                width,
                Color::Reset,
            );
            return (rows, "Esc back   PgUp/PgDn scroll   q quit");
        }
        if self.page == Page::Start {
            if width >= 40 {
                rows.extend(
                    [
                        "  ▄▀█  █▀▀  ▀█▀  █▀▀  █▀█",
                        "  █▀█  █▀    █   ██▄  █▀▄",
                        "  █  █▀▄▀█  ▄▀█  █▀▀  █▀▀",
                        "  █  █ ▀ █  █▀█  █▄█  ██▄",
                    ]
                    .map(|s| Line::from(s.bold().fg(VIOLET))),
                );
            }
            wrap(
                &mut rows,
                "\nSquare lookup  /  synthetic fixture\n\nCan one leftover file explain a pass?\n\nA writes a table and a log. B tries to build the same table in a fresh workspace. Only shared files are observed.\n\nLocal temporary directories provide no security isolation.",
                width,
                Color::Reset,
            );
            return (
                rows,
                if self.run.is_some() {
                    "Enter resume   ? help   q quit"
                } else {
                    "Enter run   ? help   q quit"
                },
            );
        }
        let report = &self.run.as_ref().unwrap().report;
        let trial = &report.trials[self.trial];
        let (status, color) = grade(trial.grade);
        let files = report.added();
        let footer = match self.page {
            Page::Trials => {
                let split = width >= 74;
                let width = if split { width - 36 } else { width };
                let count = report.trials.len();
                let visible = (width / 4).max(1).min(count);
                let start = self.trial.saturating_sub(visible / 2).min(count - visible);
                rows.push(Line::from(
                    (start..start + visible)
                        .map(|i| {
                            let s = format!(" {:02} ", i + 1);
                            if i == self.trial {
                                s.black().bg(VIOLET).bold()
                            } else {
                                s.fg(DIM)
                            }
                        })
                        .collect::<Vec<_>>(),
                ));
                rows.push(Line::default());
                if width >= 22 && trial.grade != Grade::Error {
                    let art = if trial.grade == Grade::Pass {
                        ["█▀█  ▄▀█  █▀  █▀", "█▀▀  █▀█  ▄█  ▄█"]
                    } else {
                        ["█▀▀  ▄▀█  █  █  ", "█▀   █▀█  █  █▄▄"]
                    };
                    rows.extend(art.map(|s| Line::from(s.fg(color).bold())));
                }
                wrap(
                    &mut rows,
                    &format!("{status}   {}   /   {} µs", label(trial), trial.elapsed_us),
                    width,
                    color,
                );
                wrap(
                    &mut rows,
                    &format!("{}\n", trial.explanation),
                    width,
                    Color::Reset,
                );
                let diff = match &trial.starting_manifest {
                    None => "unknown".into(),
                    Some(m) => {
                        let missing = files
                            .iter()
                            .filter(|p| !m.contains_key(*p))
                            .cloned()
                            .collect::<Vec<_>>();
                        if missing.is_empty() {
                            "unchanged".into()
                        } else {
                            format!("missing {}", missing.join(", "))
                        }
                    }
                };
                wrap(&mut rows, &format!("Against exposed: {diff}\n"), width, DIM);
                if let Some(manifest) = &trial.starting_manifest {
                    for (path, entry) in manifest {
                        wrap(
                            &mut rows,
                            &format!("{path}   {} B", entry.bytes),
                            width,
                            Color::Reset,
                        );
                    }
                }
                let mut catalog = vec![Line::from("  TRIALS".fg(VIOLET).bold()), Line::default()];
                for t in &report.trials {
                    let selected = t.id == trial.id;
                    let pointer = if selected { "›" } else { " " };
                    let title = match &t.intervention {
                        Intervention::Manual(name) => format!("Replay − {name}"),
                        _ => label(t),
                    };
                    let line =
                        format!("{pointer} {:02}  {:5}  {title:<19}", t.id, grade(t.grade).0);
                    if split {
                        catalog.push(Line::from(if selected {
                            line.black().bg(VIOLET).bold()
                        } else {
                            line.fg(DIM)
                        }));
                    } else {
                        wrap(
                            &mut catalog,
                            line.trim_end(),
                            width,
                            if selected { VIOLET } else { DIM },
                        );
                    }
                }
                if split {
                    rows.resize(rows.len().max(catalog.len()), Line::default());
                    for (i, row) in rows.iter_mut().enumerate() {
                        let mut left = catalog.get(i).cloned().unwrap_or_default();
                        left.push_span(" ".repeat(33usize.saturating_sub(left.width())));
                        left.push_span("│  ".fg(DIM));
                        left.spans.append(&mut row.spans);
                        *row = left;
                    }
                } else {
                    rows.push(Line::default());
                    rows.extend(catalog);
                }
                "↑↓ trials  Enter files  c finding  e save  ? help  Esc back  q quit"
            }
            Page::Files => {
                wrap(
                    &mut rows,
                    &format!("FILES FROM A   /   {}   {status}\n", label(trial)),
                    width,
                    VIOLET,
                );
                for (i, name) in files.iter().enumerate() {
                    let state = match &trial.starting_manifest {
                        None => "unknown",
                        Some(m) if m.contains_key(name) => "present",
                        _ => "absent",
                    };
                    let observed = report
                        .trials
                        .iter()
                        .filter(|t| {
                            matches!(&t.intervention,
                            Intervention::Remove(p) | Intervention::Manual(p) if p==name)
                        })
                        .map(|t| grade(t.grade).0)
                        .collect::<Vec<_>>()
                        .join(", ");
                    let mark = if i == self.file { "›" } else { " " };
                    wrap(
                        &mut rows,
                        &format!("{mark} {name}  [{state}]  without: {observed}"),
                        width,
                        if i == self.file { VIOLET } else { DIM },
                    );
                }
                let name = &files[self.file];
                let entry = &report.exposed[name];
                wrap(
                    &mut rows,
                    &format!(
                        "\nExposed / {name}   {} bytes\nSHA-256\n{}\n\nr  Run B without {name} from a fresh exposed copy.",
                        entry.bytes, entry.sha256
                    ),
                    width,
                    Color::Reset,
                );
                "↑↓ files  r remove + rerun  c finding  e save  ? help  Esc back  q quit"
            }
            Page::Conclusion => {
                wrap(&mut rows, "CONCLUSION\n", width, VIOLET);
                wrap(&mut rows, &report.conclusion(), width, Color::Reset);
                "Esc trials   e save   ? help   q quit"
            }
            Page::Start => unreachable!(),
        };
        (rows, footer)
    }

    fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        let width = area.width.min(92);
        if width < 16 || area.height < 6 {
            f.render_widget(Paragraph::new("Resize · q quit"), area);
            return;
        }
        let x = (area.width - width) / 2;
        let (rows, footer) = self.content(width as usize);
        let header = if width >= 36 {
            "▞ afterimage       synthetic demo"
        } else {
            "synthetic demo"
        };
        f.render_widget(
            Paragraph::new(header.fg(VIOLET).bold()),
            Rect::new(x, 0, width, 1),
        );
        let mut keys = vec![];
        wrap(&mut keys, footer, width.into(), VIOLET);
        if keys.len() > area.height as usize / 3 {
            keys = vec![Line::from("? keys  q quit".fg(VIOLET))]
        }
        let h = area.height - keys.len() as u16 - 1;
        let overflow = rows.len() > h as usize;
        let size = h as usize - usize::from(overflow);
        self.scroll = self.scroll.min(rows.len().saturating_sub(size));
        let y = 1 + size.saturating_sub(rows.len()) as u16 / 2;
        f.render_widget(
            Paragraph::new(rows).scroll((self.scroll as u16, 0)),
            Rect::new(x, y, width, size as u16),
        );
        if overflow {
            f.render_widget(
                Paragraph::new("PgUp/PgDn scroll".fg(DIM)),
                Rect::new(x, h, width, 1),
            );
        }
        f.render_widget(
            Paragraph::new(keys),
            Rect::new(x, h + 1, width, area.height - h - 1),
        );
    }
}

fn wrap(rows: &mut Vec<Line<'static>>, text: &str, width: usize, color: Color) {
    for line in text.split('\n') {
        let mut rest = line;
        while let Some((end, _)) = rest.char_indices().nth(width) {
            let cut = rest[..end]
                .rfind(' ')
                .filter(|i| *i > width / 3)
                .unwrap_or(end);
            rows.push(Line::from(rest[..cut].to_string().fg(color)));
            rest = rest[cut..].trim_start();
        }
        rows.push(Line::from(rest.to_owned().fg(color)));
    }
}
