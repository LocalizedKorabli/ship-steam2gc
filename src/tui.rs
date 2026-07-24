use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::time::Duration;

use chrono::{Local, TimeZone};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Tabs};
use ratatui::DefaultTerminal;

use crate::backup::list_backups;
use crate::config::{Config, StoredGame};
use crate::detector::{detect_mk_steam_instances, detect_wows_steam_instances};
use crate::i18n::{Language, Text};
use crate::output::LogEvent;
use crate::GameKind;

pub enum TuiAction {
    Convert {
        game: GameKind,
        game_dir: PathBuf,
    },
    Restore {
        game_dir: PathBuf,
        backup_dir: PathBuf,
    },
}

pub struct TuiSelection {
    pub language: Language,
    pub action: TuiAction,
}

pub fn select_workflow(config: &Config) -> io::Result<Option<TuiSelection>> {
    let detected_mk = detect_mk_steam_instances();
    let persisted_mk: Vec<_> = config
        .installed_clients
        .iter()
        .filter(|client| client.game == StoredGame::Mk)
        .map(|client| client.path.clone())
        .collect();
    let mk_instances = merge_paths(&detected_mk, &persisted_mk);
    let detected_wows = detect_wows_steam_instances();
    let persisted_wows: Vec<_> = config
        .installed_clients
        .iter()
        .filter(|client| client.game == StoredGame::Wows)
        .map(|client| client.path.clone())
        .collect();
    let wows_instances = merge_paths(&detected_wows, &persisted_wows);
    let restore_instances = merge_paths(&mk_instances, &wows_instances);
    ratatui::run(|terminal| {
        App::new(
            config.language,
            config.initialized,
            mk_instances,
            restore_instances,
            wows_instances,
        )
        .run(terminal)
    })
}

fn merge_paths(detected: &[PathBuf], persisted: &[PathBuf]) -> Vec<PathBuf> {
    let mut result = Vec::new();
    for path in detected.iter().chain(persisted) {
        let key = path.to_string_lossy().to_ascii_lowercase();
        if !result
            .iter()
            .any(|existing: &PathBuf| existing.to_string_lossy().to_ascii_lowercase() == key)
        {
            result.push(path.clone());
        }
    }
    result
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Language,
    Action,
    Convert,
    RestoreInstance,
    RestoreBackup,
    About,
    ExitConfirm,
}

#[derive(Clone, Copy)]
enum ManualPurpose {
    Convert,
    Restore,
}

struct App {
    language: Language,
    screen: Screen,
    game: GameKind,
    mk_instances: Vec<PathBuf>,
    restore_instances: Vec<PathBuf>,
    wows_instances: Vec<PathBuf>,
    selected: usize,
    editing: Option<ManualPurpose>,
    manual_path: String,
    restore_game_dir: Option<PathBuf>,
    backups: Vec<PathBuf>,
    notice: Option<String>,
}

impl App {
    fn new(
        language: Language,
        language_configured: bool,
        mk_instances: Vec<PathBuf>,
        restore_instances: Vec<PathBuf>,
        wows_instances: Vec<PathBuf>,
    ) -> Self {
        Self {
            language,
            screen: if language_configured {
                Screen::Action
            } else {
                Screen::Language
            },
            game: GameKind::Mk,
            mk_instances,
            restore_instances,
            wows_instances,
            selected: Language::ALL
                .iter()
                .position(|candidate| *candidate == language)
                .unwrap_or(0),
            editing: None,
            manual_path: String::new(),
            restore_game_dir: None,
            backups: Vec::new(),
            notice: None,
        }
    }

    fn run(mut self, terminal: &mut DefaultTerminal) -> io::Result<Option<TuiSelection>> {
        loop {
            terminal.draw(|frame| self.draw(frame))?;
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            if self.editing.is_some() {
                if let Some(selection) = self.handle_manual_key(key.code) {
                    return Ok(Some(selection));
                }
                continue;
            }

            match key.code {
                KeyCode::Char('l')
                    if !matches!(self.screen, Screen::Language | Screen::ExitConfirm) =>
                {
                    self.open_language();
                }
                KeyCode::Esc if self.screen == Screen::Action => {
                    self.screen = Screen::ExitConfirm;
                }
                KeyCode::Esc => self.go_back(),
                KeyCode::Up | KeyCode::Char('k') => {
                    self.selected = self.selected.saturating_sub(1);
                    self.update_language_preview();
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.selected = (self.selected + 1).min(self.item_count().saturating_sub(1));
                    self.update_language_preview();
                }
                KeyCode::Left | KeyCode::Char('h') if self.screen == Screen::Convert => {
                    self.set_game(GameKind::Mk);
                }
                KeyCode::Right if self.screen == Screen::Convert => {
                    self.set_game(GameKind::Wows);
                }
                KeyCode::Enter if self.screen == Screen::ExitConfirm => return Ok(None),
                KeyCode::Enter => {
                    if let Some(selection) = self.activate() {
                        return Ok(Some(selection));
                    }
                }
                _ => {}
            }
        }
    }

    fn activate(&mut self) -> Option<TuiSelection> {
        self.notice = None;
        match self.screen {
            Screen::Language => {
                self.language = Language::ALL[self.selected];
                if let Err(error) = Config::save_language(self.language) {
                    self.notice = Some(error.to_string());
                }
                self.screen = Screen::Action;
                self.selected = 0;
            }
            Screen::Action => {
                self.screen = match self.selected {
                    0 => Screen::Convert,
                    1 => Screen::RestoreInstance,
                    _ => Screen::About,
                };
                self.selected = 0;
            }
            Screen::Convert => {
                let instances = self.current_instances();
                if self.selected < instances.len() {
                    return Some(TuiSelection {
                        language: self.language,
                        action: TuiAction::Convert {
                            game: self.game,
                            game_dir: instances[self.selected].clone(),
                        },
                    });
                } else {
                    self.begin_manual(ManualPurpose::Convert);
                }
            }
            Screen::RestoreInstance => {
                if self.selected < self.restore_instances.len() {
                    self.open_backups(self.restore_instances[self.selected].clone());
                } else {
                    self.begin_manual(ManualPurpose::Restore);
                }
            }
            Screen::RestoreBackup => {
                if let (Some(game_dir), Some(backup_dir)) = (
                    self.restore_game_dir.clone(),
                    self.backups.get(self.selected).cloned(),
                ) {
                    return Some(TuiSelection {
                        language: self.language,
                        action: TuiAction::Restore {
                            game_dir,
                            backup_dir,
                        },
                    });
                }
            }
            Screen::About => {}
            Screen::ExitConfirm => {}
        }
        None
    }

    fn handle_manual_key(&mut self, key: KeyCode) -> Option<TuiSelection> {
        match key {
            KeyCode::Esc => {
                self.editing = None;
                self.manual_path.clear();
            }
            KeyCode::Enter if !self.manual_path.trim().is_empty() => {
                let path = PathBuf::from(self.manual_path.trim().trim_matches('"'));
                match self.editing.take() {
                    Some(ManualPurpose::Convert) => {
                        return Some(TuiSelection {
                            language: self.language,
                            action: TuiAction::Convert {
                                game: self.game,
                                game_dir: path,
                            },
                        });
                    }
                    Some(ManualPurpose::Restore) => {
                        self.manual_path.clear();
                        self.open_backups(path);
                    }
                    None => {}
                }
            }
            KeyCode::Backspace => {
                self.manual_path.pop();
            }
            KeyCode::Char(character) => self.manual_path.push(character),
            _ => {}
        }
        None
    }

    fn begin_manual(&mut self, purpose: ManualPurpose) {
        self.editing = Some(purpose);
        self.manual_path.clear();
    }

    fn open_backups(&mut self, game_dir: PathBuf) {
        self.backups = list_backups(&game_dir);
        self.restore_game_dir = Some(game_dir);
        self.screen = Screen::RestoreBackup;
        self.selected = 0;
        self.notice = self
            .backups
            .is_empty()
            .then(|| Text::new(self.language).no_backups().to_owned());
    }

    fn open_language(&mut self) {
        self.screen = Screen::Language;
        self.selected = Language::ALL
            .iter()
            .position(|candidate| *candidate == self.language)
            .unwrap_or(0);
    }

    fn open_action(&mut self) {
        self.screen = Screen::Action;
        self.selected = 0;
        self.notice = None;
    }

    fn update_language_preview(&mut self) {
        if self.screen == Screen::Language {
            self.language = Language::ALL[self.selected];
        }
    }

    fn set_game(&mut self, game: GameKind) {
        self.game = game;
        self.selected = 0;
        self.notice = None;
    }

    fn go_back(&mut self) {
        self.notice = None;
        match self.screen {
            Screen::Language => self.open_action(),
            Screen::Action => self.open_language(),
            Screen::Convert | Screen::RestoreInstance => {
                self.screen = Screen::Action;
                self.selected = 0;
            }
            Screen::About => self.open_action(),
            Screen::RestoreBackup => {
                self.screen = Screen::RestoreInstance;
                self.selected = 0;
            }
            Screen::ExitConfirm => self.open_action(),
        }
    }

    fn item_count(&self) -> usize {
        match self.screen {
            Screen::Language => Language::ALL.len(),
            Screen::Action => 3,
            Screen::Convert => self.current_instances().len() + 1,
            Screen::RestoreInstance => self.restore_instances.len() + 1,
            Screen::RestoreBackup => self.backups.len(),
            Screen::About => 0,
            Screen::ExitConfirm => 0,
        }
    }

    fn current_instances(&self) -> &[PathBuf] {
        match self.game {
            GameKind::Mk => &self.mk_instances,
            GameKind::Wows => &self.wows_instances,
        }
    }

    fn draw(&self, frame: &mut ratatui::Frame) {
        let text = Text::new(self.language);
        let [header, body, notice, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(7),
            Constraint::Length(if self.notice.is_some() { 3 } else { 0 }),
            Constraint::Length(3),
        ])
        .areas(frame.area());

        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                self.language.title(),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )))
            .block(Block::default().borders(Borders::ALL)),
            header,
        );

        if self.editing.is_some() {
            frame.render_widget(
                Paragraph::new(self.manual_path.as_str())
                    .style(Style::default().fg(Color::Yellow))
                    .block(
                        Block::default()
                            .title(format!(" {} ", text.enter_path()))
                            .borders(Borders::ALL),
                    ),
                body,
            );
            let cursor_x = (body.x + 1 + self.manual_path.chars().count() as u16)
                .min(body.right().saturating_sub(2));
            frame.set_cursor_position((cursor_x, body.y + 1));
        } else {
            self.draw_screen(frame, body, text);
        }

        if let Some(message) = &self.notice {
            frame.render_widget(
                Paragraph::new(message.as_str())
                    .style(Style::default().fg(Color::Yellow))
                    .block(Block::default().borders(Borders::ALL)),
                notice,
            );
        }

        let help = if self.editing.is_some() {
            text.help_edit()
        } else {
            match self.screen {
                Screen::Language => text.help_language(),
                Screen::Action => text.help_action(),
                Screen::About => text.help_about(),
                Screen::ExitConfirm => text.help_exit_confirm(),
                _ => text.help_list(),
            }
        };
        frame.render_widget(
            Paragraph::new(help).block(Block::default().borders(Borders::ALL)),
            footer,
        );
    }

    fn draw_screen(&self, frame: &mut ratatui::Frame, area: ratatui::layout::Rect, text: Text) {
        match self.screen {
            Screen::Language => {
                let items = Language::ALL.map(|language| ListItem::new(language.native_name()));
                render_list(frame, area, items, self.selected, text.choose_language());
            }
            Screen::Action => {
                let items = [
                    ListItem::new(text.convert()),
                    ListItem::new(text.restore()),
                    ListItem::new(text.about()),
                ];
                render_list(frame, area, items, self.selected, text.choose_action());
            }
            Screen::Convert => self.draw_convert(frame, area, text),
            Screen::RestoreInstance => {
                self.draw_instances(frame, area, text, text.restore(), &self.restore_instances);
            }
            Screen::RestoreBackup => {
                let items: Vec<_> = self
                    .backups
                    .iter()
                    .map(|path| ListItem::new(backup_label(path)))
                    .collect();
                render_list(
                    frame,
                    area,
                    items,
                    self.selected,
                    &text.backups(self.backups.len()),
                );
            }
            Screen::About => {
                let panel = centered_rect(80, 50, area);
                let content = vec![
                    Line::from(format!("{}: {}", text.version(), env!("CARGO_PKG_VERSION"))),
                    Line::from(""),
                    Line::from(format!("{}:", text.github_repository())),
                    Line::from("https://github.com/LocalizedKorabli/ship-steam2gc"),
                    Line::from(""),
                    Line::from(format!("{}: GNU AGPL v3.0", text.license())),
                ];
                frame.render_widget(
                    Paragraph::new(content).alignment(Alignment::Center).block(
                        Block::default()
                            .title(format!(" {} ", text.about()))
                            .borders(Borders::ALL),
                    ),
                    panel,
                );
            }
            Screen::ExitConfirm => {
                let items = [
                    ListItem::new(text.convert()),
                    ListItem::new(text.restore()),
                    ListItem::new(text.about()),
                ];
                render_list(frame, area, items, self.selected, text.choose_action());
                let popup = centered_rect(60, 30, frame.area());
                frame.render_widget(Clear, popup);
                frame.render_widget(
                    Paragraph::new(text.exit_confirm())
                        .style(
                            Style::default()
                                .fg(Color::Yellow)
                                .add_modifier(Modifier::BOLD),
                        )
                        .block(
                            Block::default()
                                .title(format!(" {} ", text.choose_action()))
                                .borders(Borders::ALL),
                        ),
                    popup,
                );
            }
        }
    }

    fn draw_convert(&self, frame: &mut ratatui::Frame, area: ratatui::layout::Rect, text: Text) {
        let [games, instances] =
            Layout::vertical([Constraint::Length(3), Constraint::Min(4)]).areas(area);
        frame.render_widget(
            Tabs::new(["Mir Korabley", "World of Warships"])
                .select(usize::from(self.game == GameKind::Wows))
                .highlight_style(
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )
                .block(
                    Block::default()
                        .title(format!(" {} ", text.game()))
                        .borders(Borders::ALL),
                ),
            games,
        );
        self.draw_instances(
            frame,
            instances,
            text,
            text.convert(),
            self.current_instances(),
        );
    }

    fn draw_instances(
        &self,
        frame: &mut ratatui::Frame,
        area: ratatui::layout::Rect,
        text: Text,
        _purpose: &str,
        paths: &[PathBuf],
    ) {
        let mut items: Vec<_> = paths
            .iter()
            .map(|path| ListItem::new(path.display().to_string()))
            .collect();
        items.push(ListItem::new(text.manual_path()));
        render_list(
            frame,
            area,
            items,
            self.selected,
            &text.instances(paths.len()),
        );
    }
}

pub fn show_logs(language: Language, receiver: Receiver<LogEvent>) -> io::Result<()> {
    ratatui::run(|terminal| LogApp::new(language, receiver).run(terminal))
}

struct LogApp {
    language: Language,
    receiver: Receiver<LogEvent>,
    lines: Vec<(bool, String)>,
    scroll: u16,
    done: bool,
    success: bool,
    confirmation: Option<(String, Sender<bool>)>,
}

impl LogApp {
    fn new(language: Language, receiver: Receiver<LogEvent>) -> Self {
        Self {
            language,
            receiver,
            lines: Vec::new(),
            scroll: 0,
            done: false,
            success: false,
            confirmation: None,
        }
    }

    fn run(mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            self.drain_events();
            terminal.draw(|frame| self.draw(frame))?;

            if !event::poll(Duration::from_millis(80))? {
                continue;
            }
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind != KeyEventKind::Press {
                continue;
            }

            if let Some((prompt, response)) = self.confirmation.take() {
                match key.code {
                    KeyCode::Char(character)
                        if character.eq_ignore_ascii_case(&'y')
                            || matches!(character, 'д' | 'Д') =>
                    {
                        let _ = response.send(true);
                    }
                    KeyCode::Char(character)
                        if character.eq_ignore_ascii_case(&'n')
                            || matches!(character, 'н' | 'Н') =>
                    {
                        let _ = response.send(false);
                    }
                    _ => {
                        self.confirmation = Some((prompt, response));
                    }
                }
                continue;
            }

            match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    self.scroll = self.scroll.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.scroll = self.scroll.saturating_add(1);
                }
                KeyCode::Enter | KeyCode::Esc if self.done => return Ok(()),
                _ => {}
            }
        }
    }

    fn drain_events(&mut self) {
        loop {
            match self.receiver.try_recv() {
                Ok(LogEvent::Info(message)) => self.push_lines(false, message),
                Ok(LogEvent::Warning(message)) => self.push_lines(true, message),
                Ok(LogEvent::Confirm { prompt, response }) => {
                    self.confirmation = Some((prompt, response));
                }
                Ok(LogEvent::Done(result)) => {
                    self.done = true;
                    self.success = result.is_ok();
                    if let Err(error) = result {
                        self.push_lines(true, error);
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.done = true;
                    break;
                }
            }
        }
    }

    fn push_lines(&mut self, warning: bool, message: String) {
        self.lines
            .extend(message.lines().map(|line| (warning, line.to_owned())));
        self.scroll = self.lines.len().saturating_sub(1) as u16;
    }

    fn draw(&self, frame: &mut ratatui::Frame) {
        let text = Text::new(self.language);
        let [header, logs, prompt, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(if self.confirmation.is_some() { 3 } else { 0 }),
            Constraint::Length(3),
        ])
        .areas(frame.area());

        let status = if !self.done {
            text.running()
        } else if self.success {
            text.succeeded()
        } else {
            text.failed()
        };
        let status_color = if !self.done {
            Color::Cyan
        } else if self.success {
            Color::Green
        } else {
            Color::Red
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(
                    self.language.title(),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::raw("  "),
                Span::styled(status, Style::default().fg(status_color)),
            ]))
            .block(Block::default().borders(Borders::ALL)),
            header,
        );

        let lines: Vec<Line> = self
            .lines
            .iter()
            .map(|(warning, line)| {
                Line::from(Span::styled(
                    line.as_str(),
                    Style::default().fg(if *warning {
                        Color::Yellow
                    } else {
                        Color::White
                    }),
                ))
            })
            .collect();
        let visible_height = logs.height.saturating_sub(2) as usize;
        let max_scroll = self.lines.len().saturating_sub(visible_height) as u16;
        frame.render_widget(
            Paragraph::new(lines)
                .scroll((self.scroll.min(max_scroll), 0))
                .block(
                    Block::default()
                        .title(format!(" {} ", text.log_title()))
                        .borders(Borders::ALL),
                ),
            logs,
        );

        if let Some((message, _)) = &self.confirmation {
            frame.render_widget(
                Paragraph::new(message.as_str())
                    .style(Style::default().fg(Color::Yellow))
                    .block(Block::default().borders(Borders::ALL)),
                prompt,
            );
        }

        let help = if self.confirmation.is_some() {
            text.help_confirm()
        } else if self.done {
            text.help_log_return()
        } else {
            text.help_running()
        };
        frame.render_widget(
            Paragraph::new(help).block(Block::default().borders(Borders::ALL)),
            footer,
        );
    }
}

fn render_list<'a, I>(
    frame: &mut ratatui::Frame,
    area: ratatui::layout::Rect,
    items: I,
    selected: usize,
    title: &str,
) where
    I: IntoIterator,
    I::Item: Into<ListItem<'a>>,
{
    let mut state = ListState::default().with_selected(Some(selected));
    frame.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▶ ")
            .highlight_style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
            .block(
                Block::default()
                    .title(format!(" {title} "))
                    .borders(Borders::ALL),
            ),
        area,
        &mut state,
    );
}

fn backup_label(path: &std::path::Path) -> String {
    let raw = path.file_name().unwrap_or_default().to_string_lossy();
    let Ok(value) = raw.parse::<i64>() else {
        return raw.into_owned();
    };
    let milliseconds = if raw.len() >= 13 {
        value
    } else {
        value.saturating_mul(1_000)
    };
    Local
        .timestamp_millis_opt(milliseconds)
        .single()
        .map(|time| time.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| raw.into_owned())
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let [vertical] = Layout::vertical([Constraint::Percentage(percent_y)])
        .flex(ratatui::layout::Flex::Center)
        .areas(area);
    let [horizontal] = Layout::horizontal([Constraint::Percentage(percent_x)])
        .flex(ratatui::layout::Flex::Center)
        .areas(vertical);
    horizontal
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;
    use std::sync::mpsc;

    #[test]
    fn renders_language_and_instance_screens() {
        let backend = TestBackend::new(100, 25);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut app = App::new(
            Language::En,
            false,
            vec![PathBuf::from(r"D:\SteamLibrary\Korabli")],
            Vec::new(),
            Vec::new(),
        );
        terminal.draw(|frame| app.draw(frame)).unwrap();
        assert!(rendered(&terminal).contains("Choose language"));

        app.screen = Screen::Convert;
        app.selected = 0;
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let output = rendered(&terminal);
        assert!(output.contains("Mir Korabley"));
        assert!(output.contains("D:\\SteamLibrary\\Korabli"));
    }

    #[test]
    fn skips_language_screen_when_configured() {
        let app = App::new(Language::Ru, true, Vec::new(), Vec::new(), Vec::new());
        assert!(app.screen == Screen::Action);
        assert_eq!(app.language, Language::Ru);
    }

    #[test]
    fn merges_detected_and_persisted_paths_without_duplicates() {
        let detected = vec![PathBuf::from(r"D:\Games\Korabli")];
        let persisted = vec![
            PathBuf::from(r"d:\games\KORABLI"),
            PathBuf::from(r"E:\Archived\Korabli"),
        ];
        assert_eq!(
            merge_paths(&detected, &persisted),
            [
                PathBuf::from(r"D:\Games\Korabli"),
                PathBuf::from(r"E:\Archived\Korabli")
            ]
        );
    }

    #[test]
    fn renders_live_log_and_completion_state() {
        let (sender, receiver) = mpsc::channel();
        sender
            .send(LogEvent::Info("Downloading platform64.dll".into()))
            .unwrap();
        sender.send(LogEvent::Done(Ok(()))).unwrap();

        let mut app = LogApp::new(Language::En, receiver);
        app.drain_events();
        let backend = TestBackend::new(100, 20);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let output = rendered(&terminal);
        assert!(output.contains("Downloading platform64.dll"));
        assert!(output.contains("Operation completed successfully"));
    }

    #[test]
    fn renders_exit_confirmation_instead_of_exiting_immediately() {
        let mut app = App::new(Language::En, true, Vec::new(), Vec::new(), Vec::new());
        app.screen = Screen::ExitConfirm;
        let backend = TestBackend::new(100, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let output = rendered(&terminal);
        assert!(output.contains("Exit the application?"));
        assert!(output.contains("Enter: Exit"));
    }

    #[test]
    fn renders_centered_about_page_with_version_and_repository() {
        let mut app = App::new(Language::En, true, Vec::new(), Vec::new(), Vec::new());
        app.screen = Screen::About;
        let backend = TestBackend::new(100, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let output = rendered(&terminal);
        assert!(output.contains(env!("CARGO_PKG_VERSION")));
        assert!(output.contains("LocalizedKorabli/ship-steam2gc"));
        assert!(output.contains("GNU AGPL v3.0"));
        assert!(output.contains("Esc: Return to actions"));
    }

    #[test]
    fn formats_backup_timestamps_for_people() {
        let modern = backup_label(&PathBuf::from("1784455268000"));
        let legacy = backup_label(&PathBuf::from("1784455268"));
        assert_eq!(modern.len(), 19);
        assert_eq!(legacy.len(), 19);
        assert!(modern.contains('-') && modern.contains(':'));
        assert!(legacy.contains('-') && legacy.contains(':'));
    }

    fn rendered(terminal: &Terminal<ratatui::backend::TestBackend>) -> String {
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }
}
