use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, Paragraph, Wrap},
};
use std::time::{Duration, Instant};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal: ratatui::Terminal<ratatui::prelude::CrosstermBackend<std::io::Stdout>> =
        ratatui::init();
    let result: std::result::Result<(), color_eyre::eyre::Error> = App::new().run(terminal);
    ratatui::restore();
    result
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState {
    MainMenu,
    TimerRunning,
    DelaySelection,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DelayOption {
    OneMinute,
    TwoMinutes,
    FiveMinutes,
    NoDelay,
}

impl DelayOption {
    fn duration(&self) -> Duration {
        match self {
            DelayOption::OneMinute => Duration::from_secs(60),
            DelayOption::TwoMinutes => Duration::from_secs(120),
            DelayOption::FiveMinutes => Duration::from_secs(300),
            DelayOption::NoDelay => Duration::from_secs(0),
        }
    }

    fn label(&self) -> &'static str {
        match self {
            DelayOption::OneMinute => "1 minute",
            DelayOption::TwoMinutes => "2 minutes",
            DelayOption::FiveMinutes => "5 minutes",
            DelayOption::NoDelay => "No delay",
        }
    }
}

/// The main application which holds the state and logic of the application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    running: bool,
    /// Current application state
    state: AppState,
    /// Default timer duration in minutes
    default_duration_minutes: u64,
    /// Current timer duration in seconds
    timer_duration: Duration,
    /// Timer start time
    timer_start: Option<Instant>,
    /// Remaining time in seconds
    remaining_seconds: u64,
    /// Selected delay option
    selected_delay: Option<DelayOption>,
    /// Delay selection index
    delay_selection_index: usize,
}

impl Default for App {
    fn default() -> Self {
        Self {
            running: true,
            state: AppState::MainMenu,
            default_duration_minutes: 15,
            timer_duration: Duration::from_secs(15 * 60), // 15 minutes default
            timer_start: None,
            remaining_seconds: 15 * 60,
            selected_delay: None,
            delay_selection_index: 0,
        }
    }
}

impl App {
    /// Construct a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        self.running = true;
        while self.running {
            terminal.draw(|frame: &mut Frame<'_>| self.render(frame))?;
            self.handle_crossterm_events()?;
            self.update_timer();
        }
        Ok(())
    }

    /// Update timer state
    fn update_timer(&mut self) {
        if let Some(start_time) = self.timer_start {
            let elapsed = start_time.elapsed();
            if elapsed >= self.timer_duration {
                // Timer finished
                self.timer_start = None;
                self.state = AppState::DelaySelection;
            } else {
                self.remaining_seconds = (self.timer_duration.as_secs() - elapsed.as_secs()).max(0);
            }
        }
    }

    /// Start the timer
    fn start_timer(&mut self) {
        self.timer_duration = Duration::from_secs(self.default_duration_minutes * 60);
        self.remaining_seconds = self.timer_duration.as_secs();
        self.timer_start = Some(Instant::now());
        self.state = AppState::TimerRunning;
    }

    /// Stop the timer
    fn stop_timer(&mut self) {
        self.timer_start = None;
        self.state = AppState::MainMenu;
    }

    /// Apply delay and restart timer
    fn apply_delay(&mut self, delay: DelayOption) {
        if delay == DelayOption::NoDelay {
            self.state = AppState::MainMenu;
            return;
        }

        self.timer_duration = delay.duration();
        self.remaining_seconds = self.timer_duration.as_secs();
        self.timer_start = Some(Instant::now());
        self.state = AppState::TimerRunning;
        self.selected_delay = Some(delay);
    }

    /// Renders the user interface.
    fn render(&mut self, frame: &mut Frame) {
        match self.state {
            AppState::MainMenu => self.render_main_menu(frame),
            AppState::TimerRunning => self.render_timer(frame),
            AppState::DelaySelection => self.render_delay_selection(frame),
            AppState::Settings => self.render_settings(frame),
        }
    }

    fn render_main_menu(&self, frame: &mut Frame) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(8),
                Constraint::Length(6),
                Constraint::Length(4),
                Constraint::Min(0),
            ])
            .split(area);

        // Title with subtle styling
        let title = Line::from(vec![
            Span::styled("🚭", Style::default().fg(Color::Red)),
            Span::raw(" "),
            Span::styled(
                "Smoking Delay",
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(title)
                .alignment(Alignment::Center)
                .block(Block::default()),
            chunks[0],
        );

        // Subtitle
        let subtitle = Line::from("Take control of your smoking habits")
            .fg(Color::Gray)
            .alignment(Alignment::Center);
        frame.render_widget(
            Paragraph::new(subtitle)
                .alignment(Alignment::Center)
                .block(Block::default()),
            chunks[0],
        );

        // Main content area with subtle border
        let content_block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray));

        // Instructions with clean formatting
        let instructions = vec![
            Line::from(vec![
                Span::styled("Default delay: ", Style::default().fg(Color::Gray)),
                Span::styled(
                    format!("{} minutes", self.default_duration_minutes),
                    Style::default().fg(Color::Cyan),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Press ", Style::default().fg(Color::Gray)),
                Span::styled(
                    "s",
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" to start timer", Style::default().fg(Color::Gray)),
            ]),
            Line::from(vec![
                Span::styled("Press ", Style::default().fg(Color::Gray)),
                Span::styled(
                    "c",
                    Style::default()
                        .fg(Color::Blue)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" to configure settings", Style::default().fg(Color::Gray)),
            ]),
            Line::from(vec![
                Span::styled("Press ", Style::default().fg(Color::Gray)),
                Span::styled(
                    "q",
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                ),
                Span::styled(" to quit", Style::default().fg(Color::Gray)),
            ]),
        ];
        frame.render_widget(
            Paragraph::new(instructions)
                .block(content_block)
                .wrap(Wrap { trim: true }),
            chunks[1],
        );

        // Status with minimal styling
        let status_text = if self.timer_start.is_some() {
            "Timer is running..."
        } else {
            "Ready to start"
        };
        let status_color = if self.timer_start.is_some() {
            Color::Green
        } else {
            Color::Gray
        };

        let status = Line::from(vec![
            Span::styled("Status: ", Style::default().fg(Color::Gray)),
            Span::styled(status_text, Style::default().fg(status_color)),
        ]);
        frame.render_widget(
            Paragraph::new(status)
                .alignment(Alignment::Center)
                .block(Block::default()),
            chunks[2],
        );
    }

    fn render_timer(&self, frame: &mut Frame) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(6),
                Constraint::Length(8),
                Constraint::Length(6),
                Constraint::Min(0),
            ])
            .split(area);

        // Title with clean styling
        let title = Line::from(vec![
            Span::styled("⏰", Style::default().fg(Color::Green)),
            Span::raw(" "),
            Span::styled(
                "Timer Running",
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(title)
                .alignment(Alignment::Center)
                .block(Block::default()),
            chunks[0],
        );

        // Timer display with large, prominent text
        let minutes = self.remaining_seconds / 60;
        let seconds = self.remaining_seconds % 60;
        let time_text = format!("{:02}:{:02}", minutes, seconds);

        let progress = if self.timer_duration.as_secs() > 0 {
            (self.timer_duration.as_secs() - self.remaining_seconds) as f64
                / self.timer_duration.as_secs() as f64
        } else {
            0.0
        };

        // Large timer display
        let timer_display = Line::from(vec![Span::styled(
            time_text,
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )]);
        frame.render_widget(
            Paragraph::new(timer_display)
                .alignment(Alignment::Center)
                .block(Block::default()),
            chunks[1],
        );

        // Progress bar with subtle styling
        let gauge = Gauge::default()
            .block(Block::default().borders(Borders::NONE))
            .gauge_style(Style::default().fg(Color::Green))
            .ratio(progress)
            .label("");

        frame.render_widget(gauge, chunks[1]);

        // Controls with minimal styling
        let controls = vec![Line::from(vec![
            Span::styled("Press ", Style::default().fg(Color::Gray)),
            Span::styled(
                "s",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" to stop", Style::default().fg(Color::Gray)),
            Span::raw(" • "),
            Span::styled(
                "q",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" to quit", Style::default().fg(Color::Gray)),
        ])];
        frame.render_widget(
            Paragraph::new(controls)
                .alignment(Alignment::Center)
                .block(Block::default()),
            chunks[2],
        );
    }

    fn render_delay_selection(&self, frame: &mut Frame) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(6),
                Constraint::Length(10),
                Constraint::Min(0),
            ])
            .split(area);

        // Title with celebration styling
        let title = Line::from(vec![
            Span::styled("🎉", Style::default().fg(Color::Yellow)),
            Span::raw(" "),
            Span::styled(
                "Timer Finished!",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(title)
                .alignment(Alignment::Center)
                .block(Block::default()),
            chunks[0],
        );

        // Subtitle
        let subtitle = Line::from("Choose your next delay")
            .fg(Color::Gray)
            .alignment(Alignment::Center);
        frame.render_widget(
            Paragraph::new(subtitle)
                .alignment(Alignment::Center)
                .block(Block::default()),
            chunks[0],
        );

        // Delay options with clean list styling
        let delay_options = vec![
            DelayOption::OneMinute,
            DelayOption::TwoMinutes,
            DelayOption::FiveMinutes,
            DelayOption::NoDelay,
        ];

        let items: Vec<ListItem> = delay_options
            .iter()
            .enumerate()
            .map(|(i, option)| {
                let is_selected = i == self.delay_selection_index;
                let prefix = if is_selected { "▶ " } else { "  " };
                let style = if is_selected {
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Gray)
                };
                ListItem::new(format!("{}{}", prefix, option.label())).style(style)
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray)),
            )
            .highlight_style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            );

        frame.render_widget(list, chunks[1]);
    }

    fn render_settings(&self, frame: &mut Frame) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(6),
                Constraint::Length(8),
                Constraint::Min(0),
            ])
            .split(area);

        // Title with clean styling
        let title = Line::from(vec![
            Span::styled("⚙️", Style::default().fg(Color::Blue)),
            Span::raw(" "),
            Span::styled(
                "Settings",
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(title)
                .alignment(Alignment::Center)
                .block(Block::default()),
            chunks[0],
        );

        // Settings content with subtle border
        let settings_block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray));

        let settings_text = vec![
            Line::from(vec![
                Span::styled("Default timer duration: ", Style::default().fg(Color::Gray)),
                Span::styled(
                    format!("{} minutes", self.default_duration_minutes),
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Press ", Style::default().fg(Color::Gray)),
                Span::styled(
                    "+/-",
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" to adjust duration", Style::default().fg(Color::Gray)),
            ]),
            Line::from(vec![
                Span::styled("Press ", Style::default().fg(Color::Gray)),
                Span::styled(
                    "Enter",
                    Style::default()
                        .fg(Color::Blue)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" to save and return", Style::default().fg(Color::Gray)),
            ]),
            Line::from(vec![
                Span::styled("Press ", Style::default().fg(Color::Gray)),
                Span::styled(
                    "Esc",
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                ),
                Span::styled(" to cancel", Style::default().fg(Color::Gray)),
            ]),
        ];
        frame.render_widget(
            Paragraph::new(settings_text)
                .block(settings_block)
                .wrap(Wrap { trim: true }),
            chunks[1],
        );
    }

    /// Reads the crossterm events and updates the state of [`App`].
    fn handle_crossterm_events(&mut self) -> Result<()> {
        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => self.on_key_event(key),
                Event::Mouse(_) => {}
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    fn on_key_event(&mut self, key: KeyEvent) {
        match self.state {
            AppState::MainMenu => self.handle_main_menu_keys(key),
            AppState::TimerRunning => self.handle_timer_keys(key),
            AppState::DelaySelection => self.handle_delay_selection_keys(key),
            AppState::Settings => self.handle_settings_keys(key),
        }
    }

    fn handle_main_menu_keys(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit(),
            KeyCode::Char('s') => self.start_timer(),
            KeyCode::Char('c') => self.state = AppState::Settings,
            _ => {}
        }
    }

    fn handle_timer_keys(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit(),
            KeyCode::Char('s') => self.stop_timer(),
            _ => {}
        }
    }

    fn handle_delay_selection_keys(&mut self, key: KeyEvent) {
        let delay_options = vec![
            DelayOption::OneMinute,
            DelayOption::TwoMinutes,
            DelayOption::FiveMinutes,
            DelayOption::NoDelay,
        ];

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit(),
            KeyCode::Up => {
                self.delay_selection_index = if self.delay_selection_index == 0 {
                    delay_options.len() - 1
                } else {
                    self.delay_selection_index - 1
                };
            }
            KeyCode::Down => {
                self.delay_selection_index = (self.delay_selection_index + 1) % delay_options.len();
            }
            KeyCode::Enter => {
                if let Some(selected_option) = delay_options.get(self.delay_selection_index) {
                    self.apply_delay(*selected_option);
                }
            }
            KeyCode::Char('1') => self.apply_delay(DelayOption::OneMinute),
            KeyCode::Char('2') => self.apply_delay(DelayOption::TwoMinutes),
            KeyCode::Char('5') => self.apply_delay(DelayOption::FiveMinutes),
            KeyCode::Char('n') => self.apply_delay(DelayOption::NoDelay),
            _ => {}
        }
    }

    fn handle_settings_keys(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.state = AppState::MainMenu,
            KeyCode::Enter => self.state = AppState::MainMenu,
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.default_duration_minutes = (self.default_duration_minutes + 1).min(60);
            }
            KeyCode::Char('-') => {
                self.default_duration_minutes =
                    self.default_duration_minutes.saturating_sub(1).max(1);
            }
            _ => {}
        }
    }

    /// Set running to false to quit the application.
    fn quit(&mut self) {
        self.running = false;
    }
}
