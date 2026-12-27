use super::{App, Grade, Intervention, Page, label};
use ratatui::style::Styled;
use ratatui::{prelude::*, widgets::Paragraph};

const ORANGE: Color = Color::Rgb(255, 156, 89);
const MUTED: Color = Color::Rgb(161, 161, 157);
const RULE: Color = Color::Rgb(85, 85, 81);
const INK: Color = Color::Rgb(33, 25, 20);
type Rows = Vec<Line<'static>>;

fn selected() -> Style {
    Style::new().bg(ORANGE).fg(INK).bold()
}

fn grade(g: Grade) -> (&'static str, Color) {
    match g {
        Grade::Pass => ("PASS", Color::Rgb(139, 214, 164)),
        Grade::Fail => ("FAIL", Color::Rgb(255, 132, 114)),
        Grade::Error => ("ERROR", Color::Yellow),
    }
}

fn header(width: usize, active: &Page, help: bool) -> Line<'static> {
    let mut line = Line::default();
    if width >= 32 {
        line.push_span("▚▚ afterimage".fg(ORANGE).bold());
    }
    if width >= 66 && !help && *active != Page::Start {
        line.push_span("    ");
        for (page, name) in [
            (Page::Trials, " Trials "),
            (Page::Files, " Files "),
            (Page::Conclusion, " Conclusion "),
        ] {
            line.push_span(if page == *active {
                name.set_style(selected())
            } else {
                name.fg(MUTED)
            });
            line.push_span(" ");
        }
    }
    let tag = "synthetic demo";
    line.push_span(" ".repeat(width.saturating_sub(line.width() + tag.len())));
    line.push_span(tag.fg(MUTED));
    line
}

impl App {
    fn footer(&self, width: usize) -> Line<'static> {
        if width < 40 {
            let action = match (&self.page, self.help) {
                (_, true) | (Page::Conclusion, _) => "Esc back",
                (Page::Start, _) if self.run.is_some() => "Enter resume",
                (Page::Start, _) => "Enter run",
                (Page::Trials, _) => "Enter files",
                (Page::Files, _) => "r rerun",
            };
            let hints = if width >= 30 { "? help  q quit" } else { "? q" };
            return Line::from(vec![
                action.fg(ORANGE).bold(),
                " ".repeat(width - action.len() - hints.len()).into(),
                hints.fg(MUTED),
            ]);
        }
        let mut keys = if self.help {
            vec![("Esc", "back")]
        } else {
            match self.page {
                Page::Start => vec![("Enter", if self.run.is_some() { "resume" } else { "run" })],
                Page::Trials => vec![
                    ("↑↓", "select"),
                    ("Enter", "files"),
                    (
                        "b",
                        if self.comparison.is_some() {
                            "return"
                        } else {
                            "compare"
                        },
                    ),
                    ("c", "finding"),
                ],
                Page::Files => vec![("↑↓", "select"), ("r", "rerun"), ("Esc", "trials")],
                Page::Conclusion => vec![("Esc", "trials")],
            }
        };
        if self.page != Page::Start && !self.help {
            keys.extend([("e", "export"), ("Tab", "switch")]);
        }
        // Reserve space for help and quit before fitting secondary shortcuts.
        let mut line = Line::default();
        let gap = if width >= 80 { "   " } else { "  " };
        let tail = if self.help { 6 } else { 12 + gap.len() };
        for (key, action) in keys {
            let len = key.chars().count() + action.len() + 1;
            if line.width() + len + gap.len() + tail > width {
                break;
            }
            line.push_span(key.fg(ORANGE).bold());
            line.push_span(format!(" {action}{gap}").fg(MUTED));
        }
        if !self.help {
            line.push_span("?".fg(ORANGE).bold());
            line.push_span(format!(" help{gap}").fg(MUTED));
        }
        line.push_span("q".fg(ORANGE).bold());
        line.push_span(" quit".fg(MUTED));
        line
    }

    fn catalog(&self, height: usize) -> Rows {
        let report = &self.run.as_ref().unwrap().report;
        let files = self.page == Page::Files;
        let names = report.added();
        let (heading, cursor, count) = if files {
            ("  Shared file         Without", self.file, names.len())
        } else {
            (
                "  Intervention         Grade",
                self.trial,
                report.trials.len(),
            )
        };
        let mut rows = vec![];
        if height >= 4 {
            rows.extend([Line::from(heading.fg(MUTED)), Line::default()]);
        }
        let capacity = height.saturating_sub(rows.len());
        let first = cursor
            .saturating_sub(capacity / 2)
            .min(count.saturating_sub(capacity));
        for i in first..count.min(first + capacity) {
            let (title, outcome) = if files {
                let name = &names[i];
                let last = report.trials.iter().rev().find(|t| {
                    matches!(&t.intervention, Intervention::Manual(p) | Intervention::Remove(p) if p == name)
                });
                (name.clone(), last.map(|t| t.grade))
            } else {
                let trial = &report.trials[i];
                let title = match &trial.intervention {
                    Intervention::Manual(p) => format!("Replay − {p}"),
                    _ => label(trial),
                };
                (title, Some(trial.grade))
            };
            let (word, color) = outcome.map(grade).unwrap_or(("—", MUTED));
            let row = if i == cursor {
                Line::from(format!("› {title:<20} {word:<5} ").set_style(selected()))
            } else {
                Line::from(vec![format!("  {title:<20} ").into(), word.fg(color)])
            };
            rows.push(row);
        }
        rows
    }

    fn details(&self, width: usize) -> Rows {
        let mut rows = vec![];
        if !self.message.is_empty() {
            wrap(&mut rows, &self.message, width, ORANGE);
            rows.push(Line::default());
        }
        if self.help {
            wrap(&mut rows, "Keyboard shortcuts\n", width, ORANGE);
            wrap(
                &mut rows,
                "Enter      Run, resume or inspect files\n↑↓  j/k    Select a trial or file\nTab        Switch views (Shift+Tab goes back)\nb          Compare with Exposed or Clean, then return\nr          Rerun without the selected file\nc          Read the conclusion\ne          Save a new JSON report\nPgUp/PgDn  Scroll details\nEsc        Go back\nq          Quit",
                width,
                Color::Reset,
            );
            return rows;
        }
        if self.page == Page::Start {
            wrap(
                &mut rows,
                "Did a previous task leave the answer behind?",
                width,
                ORANGE,
            );
            wrap(
                &mut rows,
                "Afterimage tests whether leftover files change an evaluation’s grade.\n",
                width,
                Color::Reset,
            );
            for (step, description) in [
                (
                    "Compare",
                    "Run the same task with and without shared files.",
                ),
                (
                    "Inspect",
                    "See the table and log left by the previous task.",
                ),
                (
                    "Replay",
                    "Remove one file, then check whether the grade changes.",
                ),
            ] {
                if width >= 10 + description.len() {
                    rows.push(Line::from(vec![
                        format!("{step:<10}").fg(ORANGE).bold(),
                        description.into(),
                    ]));
                } else {
                    wrap(&mut rows, description, width, Color::Reset);
                }
            }
            rows.push(Line::default());
            let action = if self.run.is_some() {
                "Resume square lookup"
            } else {
                "Run square lookup"
            };
            if width >= 10 + action.len() {
                rows.push(Line::from(vec![
                    " Enter ".set_style(selected()),
                    format!("   {action}").bold(),
                ]));
            }
            wrap(
                &mut rows,
                "\nShared files only. Temporary folders provide no security isolation.",
                width,
                MUTED,
            );
            return rows;
        }
        let report = &self.run.as_ref().unwrap().report;
        let trial = &report.trials[self.trial];
        let names = report.added();
        match self.page {
            Page::Trials => {
                let (word, color) = grade(trial.grade);
                let title = label(trial);
                if title.len() + word.len() + 3 <= width {
                    rows.push(Line::from(vec![
                        title.bold(),
                        "   ".into(),
                        word.fg(color).bold(),
                    ]));
                } else {
                    wrap(&mut rows, &title, width, Color::Reset);
                    rows.push(Line::from(word.fg(color).bold()));
                }
                rows.push(Line::default());
                wrap(&mut rows, &trial.explanation, width, Color::Reset);
                wrap(
                    &mut rows,
                    &format!("Trial {}  ·  {} µs", trial.id, trial.elapsed_us),
                    width,
                    MUTED,
                );
                rows.push(Line::default());
                wrap(&mut rows, "Shared files vs. exposed\n", width, ORANGE);
                for name in names {
                    let state = match &trial.starting_manifest {
                        None => "unknown".into(),
                        Some(m) => m
                            .get(&name)
                            .map_or_else(|| "missing".into(), |e| format!("{} bytes", e.bytes)),
                    };
                    wrap(
                        &mut rows,
                        &format!("{name:<15} {state}"),
                        width,
                        Color::Reset,
                    );
                }
            }
            Page::Files => {
                let name = &names[self.file];
                let entry = &report.exposed[name];
                let state = match &trial.starting_manifest {
                    None => "unknown",
                    Some(m) if m.contains_key(name) => "present",
                    _ => "missing",
                };
                wrap(
                    &mut rows,
                    &format!("{name}  ·  {} bytes", entry.bytes),
                    width,
                    Color::Reset,
                );
                wrap(
                    &mut rows,
                    &format!("Trial {}  ·  {state}\n", trial.id),
                    width,
                    MUTED,
                );
                wrap(&mut rows, "Exposed SHA-256\n", width, ORANGE);
                for chunk in entry
                    .sha256
                    .as_bytes()
                    .chunks(if width >= 32 { 32 } else { 16 })
                {
                    rows.push(Line::from(String::from_utf8_lossy(chunk).into_owned()));
                }
                wrap(
                    &mut rows,
                    &format!("\nRerun from exposed without {name}."),
                    width,
                    MUTED,
                );
            }
            Page::Conclusion => {
                wrap(&mut rows, "Conclusion\n", width, ORANGE);
                wrap(&mut rows, &report.conclusion(), width.min(72), Color::Reset);
            }
            Page::Start => unreachable!(),
        }
        rows
    }

    pub(super) fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        if area.width < 16 || area.height < 6 {
            f.render_widget(Paragraph::new("Resize · q quit"), area);
            return;
        }
        let width = area
            .width
            .saturating_sub(if area.width >= 72 { 4 } else { 0 })
            .min(96);
        let height = area.height.min(17);
        let x = (area.width - width) / 2;
        let y = (area.height - height) / 2;
        let w = width as usize;
        f.render_widget(header(w, &self.page, self.help), Rect::new(x, y, width, 1));
        f.render_widget(self.footer(w), Rect::new(x, y + height - 1, width, 1));
        let margin = match height {
            16.. => 3,
            10.. => 2,
            _ => 1,
        };
        if margin > 1 {
            for row in [y + 1, y + height - 2] {
                f.render_widget(
                    Line::from("─".repeat(w).fg(RULE)),
                    Rect::new(x, row, width, 1),
                );
            }
        }
        let mut body = Rect::new(x, y + margin, width, height - 2 * margin);
        if !self.help && matches!(self.page, Page::Trials | Page::Files) {
            if width >= 68 {
                let list = Rect::new(x, body.y, 29, body.height);
                f.render_widget(Paragraph::new(self.catalog(list.height as usize)), list);
                for row in body.y..body.bottom() {
                    f.render_widget("│".fg(RULE), Rect::new(x + 31, row, 1, 1));
                }
                body.x += 35;
                body.width -= 35;
            } else if width >= 29 && body.height >= 7 {
                let h = (body.height / 2).min(7);
                f.render_widget(
                    Paragraph::new(self.catalog(h as usize)),
                    Rect::new(x, body.y, width, h),
                );
                body.y += h + 1;
                body.height -= h + 1;
            }
        }
        let rows = self.details(body.width as usize);
        if rows.len() > body.height as usize {
            body.height -= 1;
            f.render_widget(
                "PgUp/PgDn scroll".fg(MUTED),
                Rect::new(body.x, body.bottom(), body.width, 1),
            );
        }
        self.scroll = self
            .scroll
            .min(rows.len().saturating_sub(body.height as usize));
        f.render_widget(Paragraph::new(rows).scroll((self.scroll as u16, 0)), body);
    }
}

fn wrap(rows: &mut Rows, text: &str, width: usize, color: Color) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyCode::*;
    use ratatui::backend::TestBackend;

    fn render(app: &mut App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|f| app.draw(f)).unwrap();
        terminal
            .backend()
            .buffer()
            .content
            .chunks(width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn landing_explains_the_demo_before_running_it() {
        let mut app = App::default();
        let screen = render(&mut app, 80, 24);
        for text in [
            "synthetic demo",
            "Afterimage tests",
            "Run square lookup",
            "no security isolation",
        ] {
            assert!(screen.contains(text), "{screen}");
        }
        assert!(app.run.is_none());
        assert!(!screen.contains("PASS") && !screen.contains("FAIL"));
        app.key(Enter).unwrap();
        app.key(Esc).unwrap();
        assert!(render(&mut app, 80, 24).contains("Resume square lookup"));
    }

    #[test]
    fn catalog_tracks_selection_after_many_replays() {
        let mut app = App::default();
        assert!(!render(&mut app, 80, 24).contains("PASS"));
        app.key(Enter).unwrap();
        for _ in 0..16 {
            app.key(Enter).unwrap();
            app.key(Char('r')).unwrap();
        }
        let screen = render(&mut app, 80, 24);
        assert!(screen.contains("› Replay − lookup.csv"));
        assert!(screen.contains("Trial 21"));
        app.key(Down).unwrap();
        assert!(render(&mut app, 80, 24).contains("› Clean"));
    }

    #[test]
    fn inspect_selected_removal_and_compare_replay() {
        let mut app = App::default();
        app.key(Enter).unwrap();
        app.key(Char('b')).unwrap();
        assert!(render(&mut app, 80, 24).contains("› Clean"));
        for key in [Char('b'), Down, Down, Enter] {
            app.key(key).unwrap();
        }
        assert!(render(&mut app, 80, 24).contains("› run.log"));
        app.key(Char('r')).unwrap();
        app.key(Char('b')).unwrap();
        assert!(render(&mut app, 80, 24).contains("› Exposed"));
        app.key(Char('b')).unwrap();
        assert!(render(&mut app, 80, 24).contains("› Replay − run.log"));
    }

    #[test]
    fn compact_layout_keeps_actions_and_full_digest_accessible() {
        let mut app = App::default();
        app.key(Enter).unwrap();
        app.key(Tab).unwrap();
        let digest = app.run.as_ref().unwrap().report.exposed["lookup.csv"]
            .sha256
            .clone();
        for (w, h) in [(16, 6), (29, 11), (32, 12), (68, 14), (80, 24)] {
            app.scroll = 0;
            let mut text = render(&mut app, w, h);
            assert!(text.contains("r rerun"));
            for _ in 0..12 {
                app.key(PageDown).unwrap();
                text.push_str(&render(&mut app, w, h));
            }
            for i in (0..64).step_by(16) {
                assert!(text.contains(&digest[i..i + 16]));
            }
        }
        app.key(Tab).unwrap();
        assert!(render(&mut app, 80, 24).contains("Evidence supports"));
        app.key(BackTab).unwrap();
        assert!(render(&mut app, 80, 24).contains("Exposed SHA-256"));
    }
}
