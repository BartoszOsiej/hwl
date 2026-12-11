//! HWL OS installer — netinstall TUI.
//!
//! Tryby:
//!   hwl-installer --list                 lista dysków i wyjście
//!   hwl-installer --dry-run --disk ...   wypisanie planu bez wykonywania
//!   hwl-installer                        interaktywny TUI
//!
//! Zasada: instalator NIE zapisuje nic na dysk, dopóki użytkownik nie potwierdzi
//! na ekranie podsumowania (wpisanie nazwy dysku).

mod disk;
mod plan;

use std::io;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

use plan::{build_steps, packages_for, Cmd, InstallConfig, Step};

const ACCENT: Color = Color::Rgb(0, 170, 255);
const DIM: Color = Color::Rgb(140, 148, 160);
const WARN: Color = Color::Rgb(255, 85, 85);

const LINES: [(&str, &str); 4] = [
    ("foal", "FOAL — dla każdego: pulpit, przeglądarka, druk"),
    ("gaming", "GAMING — Steam, Lutris, RetroArch, gamescope"),
    ("office", "OFFICE — dokumenty, druk, skan, chmura"),
    ("cyber", "CYBERSECURITY — 57 narzędzi analizy i testów"),
];

#[derive(PartialEq)]
enum Screen {
    Disk,
    Line,
    Confirm,
    Running,
    Done,
}

struct App {
    disks: Vec<disk::Disk>,
    disk_sel: ListState,
    line_sel: ListState,
    screen: Screen,
    confirm_input: String,
    log: Vec<String>,
    failed: bool,
    rx: Option<Receiver<Msg>>,
    steps_total: usize,
    steps_done: usize,
}

enum Msg {
    Log(String),
    StepDone,
    Error(String),
    Finished,
}

impl App {
    fn new(disks: Vec<disk::Disk>) -> Self {
        let mut disk_sel = ListState::default();
        if !disks.is_empty() {
            disk_sel.select(Some(0));
        }
        let mut line_sel = ListState::default();
        line_sel.select(Some(0));
        App {
            disks,
            disk_sel,
            line_sel,
            screen: Screen::Disk,
            confirm_input: String::new(),
            log: Vec::new(),
            failed: false,
            rx: None,
            steps_total: 0,
            steps_done: 0,
        }
    }

    fn selected_disk(&self) -> Option<&disk::Disk> {
        self.disk_sel.selected().and_then(|i| self.disks.get(i))
    }

    fn selected_line(&self) -> &str {
        LINES[self.line_sel.selected().unwrap_or(0)].0
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("hwl-installer {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "HWL OS installer {}\n\n\
             Użycie:\n  \
             hwl-installer --list                     pokaż dyski\n  \
             hwl-installer --dry-run --disk /dev/sdX --line foal   pokaż plan\n  \
             hwl-installer                            tryb interaktywny\n\n\
             Linie: foal, gaming, office, cyber",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }

    let disks = match disk::detect() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("nie mogę odczytać listy dysków: {e}");
            Vec::new()
        }
    };

    if args.iter().any(|a| a == "--list") {
        if disks.is_empty() {
            println!("brak dysków nadających się na instalację");
        }
        for d in &disks {
            println!("{}", d.label());
        }
        return Ok(());
    }

    // instalacja i partycjonowanie wymagają roota — sprawdzamy PRZED jakimkolwiek dotknięciem dysku
    if !args.iter().any(|a| a == "--list" || a == "--dry-run") && unsafe { libc_geteuid() } != 0 {
        eprintln!("hwl-installer musi być uruchomiony jako root.");
        std::process::exit(1);
    }

    let dry_run = args.iter().any(|a| a == "--dry-run");
    let disk_arg = arg_value(&args, "--disk");
    let line_arg = arg_value(&args, "--line");

    if dry_run {
        let disk = match disk_arg {
            Some(d) => d,
            None => {
                eprintln!("--dry-run wymaga --disk /dev/...");
                std::process::exit(2);
            }
        };
        let line = line_arg.unwrap_or_else(|| "foal".into());
        let cfg = default_config(&disk, &line);
        let verbose = args.iter().any(|a| a == "--verbose" || a == "-v");
        println!("PLAN INSTALACJI — dysk {disk}, linia {line} (nic nie zostanie zapisane)\n");
        for (i, step) in build_steps(&cfg).iter().enumerate() {
            let (kind, cmd) = match &step.cmd {
                Cmd::Shell(c) => ("host", c),
                Cmd::Chroot(c) => ("chroot", c),
            };
            println!("{:>2}. [{}] {}", i + 1, kind, step.desc);
            if verbose {
                println!("      $ {cmd}");
            }
        }
        return Ok(());
    }

    if disks.is_empty() {
        eprintln!("Nie znaleziono żadnego dysku do instalacji.");
        std::process::exit(1);
    }

    let mut terminal = ratatui::init();
    let mut app = App::new(disks);
    let result = run_ui(&mut terminal, &mut app);
    ratatui::restore();
    result
}

extern "C" {
    #[link_name = "geteuid"]
    fn libc_geteuid() -> u32;
}

fn arg_value(args: &[String], key: &str) -> Option<String> {
    args.iter()
        .position(|a| a == key)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn default_config(disk: &str, line: &str) -> InstallConfig {
    InstallConfig {
        disk: disk.to_string(),
        packages: packages_for(line),
        hostname: "hwl".into(),
        username: "hwl".into(),
        full_name: "HWL User".into(),
        timezone: "Europe/Warsaw".into(),
        locale: "pl_PL.UTF-8".into(),
        line: line.to_string(),
        line_version: "0.1.0".into(),
    }
}

fn run_ui(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|f| draw(f, app))?;

        if app.screen == Screen::Running {
            if let Some(rx) = &app.rx {
                while let Ok(msg) = rx.try_recv() {
                    match msg {
                        Msg::Log(l) => app.log.push(l),
                        Msg::StepDone => app.steps_done += 1,
                        Msg::Error(e) => {
                            app.log.push(format!("BŁĄD: {e}"));
                            app.failed = true;
                        }
                        Msg::Finished => app.screen = Screen::Done,
                    }
                }
            }
            if event::poll(Duration::from_millis(120))? {
                if let Event::Key(k) = event::read()? {
                    if k.kind == KeyEventKind::Press
                        && k.code == KeyCode::Char('q')
                        && app.screen == Screen::Done
                    {
                        return Ok(());
                    }
                }
            }
            continue;
        }

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match (&app.screen, key.code) {
                (Screen::Disk, KeyCode::Up) | (Screen::Disk, KeyCode::Char('k')) => {
                    let i = app.disk_sel.selected().unwrap_or(0);
                    app.disk_sel.select(Some(i.saturating_sub(1)));
                }
                (Screen::Disk, KeyCode::Down) | (Screen::Disk, KeyCode::Char('j')) => {
                    let i = app.disk_sel.selected().unwrap_or(0);
                    if i + 1 < app.disks.len() {
                        app.disk_sel.select(Some(i + 1));
                    }
                }
                (Screen::Disk, KeyCode::Enter) => app.screen = Screen::Line,
                (Screen::Line, KeyCode::Up) | (Screen::Line, KeyCode::Char('k')) => {
                    let i = app.line_sel.selected().unwrap_or(0);
                    app.line_sel.select(Some(i.saturating_sub(1)));
                }
                (Screen::Line, KeyCode::Down) | (Screen::Line, KeyCode::Char('j')) => {
                    let i = app.line_sel.selected().unwrap_or(0);
                    if i + 1 < LINES.len() {
                        app.line_sel.select(Some(i + 1));
                    }
                }
                (Screen::Line, KeyCode::Enter) => {
                    app.confirm_input.clear();
                    app.screen = Screen::Confirm;
                }
                (Screen::Confirm, KeyCode::Char(c)) => app.confirm_input.push(c),
                (Screen::Confirm, KeyCode::Backspace) => {
                    app.confirm_input.pop();
                }
                (Screen::Confirm, KeyCode::Esc) => app.screen = Screen::Line,
                (Screen::Confirm, KeyCode::Enter) => {
                    let disk = app
                        .selected_disk()
                        .map(|d| d.path.clone())
                        .unwrap_or_default();
                    if app.confirm_input.trim() == disk {
                        start_install(app, &disk);
                    } else {
                        app.confirm_input.clear();
                    }
                }
                (Screen::Done, KeyCode::Char('q')) | (Screen::Done, KeyCode::Esc) => return Ok(()),
                (_, KeyCode::Esc) => return Ok(()),
                _ => {}
            }
        }
    }
}

fn start_install(app: &mut App, disk: &str) {
    let cfg = default_config(disk, app.selected_line());
    let steps = build_steps(&cfg);
    app.steps_total = steps.len();
    app.steps_done = 0;
    app.log.clear();
    app.failed = false;
    app.screen = Screen::Running;

    let (tx, rx) = channel();
    app.rx = Some(rx);

    std::thread::spawn(move || {
        for step in steps {
            let _ = tx.send(Msg::Log(format!("→ {}", step.desc)));
            match run_step(&step) {
                Ok(()) => {
                    let _ = tx.send(Msg::StepDone);
                }
                Err(e) => {
                    let _ = tx.send(Msg::Error(format!("{} — {e}", step.desc)));
                    let _ = tx.send(Msg::Finished);
                    return;
                }
            }
        }
        let _ = tx.send(Msg::Log(
            "Instalacja zakończona. Możesz uruchomić ponownie.".into(),
        ));
        let _ = tx.send(Msg::Finished);
    });
}

fn run_step(step: &Step) -> Result<(), String> {
    let (program, args): (&str, Vec<String>) = match &step.cmd {
        Cmd::Shell(c) => ("sh", vec!["-c".into(), c.clone()]),
        Cmd::Chroot(c) => (
            "arch-chroot",
            vec![plan::MNT.into(), "sh".into(), "-c".into(), c.clone()],
        ),
    };

    let out = std::process::Command::new(program)
        .args(&args)
        .output()
        .map_err(|e| format!("nie mogę uruchomić {program}: {e}"))?;

    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tail: String = stderr.lines().rev().take(3).collect::<Vec<_>>().join(" | ");
        Err(format!("kod {:?}: {tail}", out.status.code()))
    }
}

fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(3),
        ])
        .split(f.area());

    draw_header(f, chunks[0], app);

    match app.screen {
        Screen::Disk => draw_disks(f, chunks[1], app),
        Screen::Line => draw_lines(f, chunks[1], app),
        Screen::Confirm => draw_confirm(f, chunks[1], app),
        Screen::Running | Screen::Done => draw_progress(f, chunks[1], app),
    }

    draw_footer(f, chunks[2], app);
}

fn draw_header(f: &mut Frame, area: Rect, app: &App) {
    let step = match app.screen {
        Screen::Disk => "1/3 wybór dysku",
        Screen::Line => "2/3 wybór linii",
        Screen::Confirm => "3/3 potwierdzenie",
        Screen::Running => "instalacja",
        Screen::Done => "zakończono",
    };
    let title = Line::from(vec![
        Span::styled(
            " HWL OS ",
            Style::default()
                .fg(Color::Black)
                .bg(ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  instalator  ", Style::default().fg(DIM)),
        Span::styled(step, Style::default().fg(ACCENT)),
    ]);
    f.render_widget(
        Paragraph::new(title).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(ACCENT)),
        ),
        area,
    );
}

fn draw_disks(f: &mut Frame, area: Rect, app: &App) {
    let items: Vec<ListItem> = app
        .disks
        .iter()
        .map(|d| ListItem::new(Line::from(d.label())))
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" dyski (wskaże ten, na którym NIE stoi live system) ")
                .border_style(Style::default().fg(DIM)),
        )
        .highlight_style(
            Style::default()
                .bg(ACCENT)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    let mut state = app.disk_sel.clone();
    f.render_stateful_widget(list, area, &mut state);
}

fn draw_lines(f: &mut Frame, area: Rect, app: &App) {
    let items: Vec<ListItem> = LINES
        .iter()
        .map(|(name, desc)| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("{name:<8}"),
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                ),
                Span::raw(*desc),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" linia HWL OS ")
                .border_style(Style::default().fg(DIM)),
        )
        .highlight_style(Style::default().bg(ACCENT).fg(Color::Black))
        .highlight_symbol("▶ ");

    let mut state = app.line_sel.clone();
    f.render_stateful_widget(list, area, &mut state);
}

fn draw_confirm(f: &mut Frame, area: Rect, app: &App) {
    let disk = app
        .selected_disk()
        .map(|d| d.path.clone())
        .unwrap_or_default();
    let line = app.selected_line();
    let pkgs = packages_for(line).len();

    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "  UWAGA: ",
                Style::default().fg(WARN).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "wszystkie dane na tym dysku zostaną usunięte.",
                Style::default().fg(WARN),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("  dysk:  "),
            Span::styled(
                disk.clone(),
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("  linia: "),
            Span::styled(
                line.to_uppercase(),
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("  paczki: "),
            Span::raw(format!("{pkgs} (dociągane z mirrorów Archa)")),
        ]),
        Line::from(""),
        Line::from("  Aby potwierdzić, wpisz ścieżkę dysku i naciśnij Enter:"),
        Line::from(""),
        Line::from(vec![
            Span::raw("  > "),
            Span::styled(app.confirm_input.clone(), Style::default().fg(Color::White)),
            Span::styled("█", Style::default().fg(ACCENT)),
        ]),
    ];

    f.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: false }).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(WARN)),
        ),
        area,
    );
}

fn draw_progress(f: &mut Frame, area: Rect, app: &App) {
    let visible = area.height.saturating_sub(2) as usize;
    let start = app.log.len().saturating_sub(visible);
    let lines: Vec<Line> = app.log[start..]
        .iter()
        .map(|l| {
            let style = if l.starts_with("BŁĄD") {
                Style::default().fg(WARN)
            } else if l.starts_with('→') {
                Style::default().fg(ACCENT)
            } else {
                Style::default().fg(DIM)
            };
            Line::from(Span::styled(l.clone(), style))
        })
        .collect();

    let title = format!(" postęp {}/{} ", app.steps_done, app.steps_total);
    f.render_widget(
        Paragraph::new(lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .border_style(Style::default().fg(if app.failed { WARN } else { ACCENT })),
        ),
        area,
    );
}

fn draw_footer(f: &mut Frame, area: Rect, app: &App) {
    let hint = match app.screen {
        Screen::Disk | Screen::Line => "↑/↓ wybór   Enter dalej   Esc wyjście",
        Screen::Confirm => "wpisz nazwę dysku   Enter start   Esc wstecz",
        Screen::Running => "instalacja trwa — nie wyłączaj komputera",
        Screen::Done => "q wyjście",
    };
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!(" {hint}"),
            Style::default().fg(DIM),
        )))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(DIM)),
        ),
        area,
    );
}
