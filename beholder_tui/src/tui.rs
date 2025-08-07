use anyhow::Result;
use beholder_lib::model::BatchJobExecution;
use beholder_lib::repository::SpringBatchReader;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend}, layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, List, ListItem, Paragraph, Row, Table, Tabs},
    Frame,
    Terminal,
};
use std::{
    io,
    time::{Duration, Instant},
};
use tokio::time::interval;

#[derive(Clone, Copy)]
enum TabIndex {
    Running = 0,
    Latest = 1,
    Failed = 2,
    Statistics = 3,
}

pub struct AppContext {
    db: SpringBatchReader,
    running_jobs: Vec<BatchJobExecution>,
    latest_jobs: Vec<BatchJobExecution>,
    failed_jobs: Vec<BatchJobExecution>,
    job_names: Vec<String>,
    selected_tab: TabIndex,
    last_refresh: Instant,
    refresh_interval: Duration,
    status_message: String,
}

impl AppContext {
    pub fn new(db: SpringBatchReader) -> Self {
        Self {
            db,
            running_jobs: Vec::new(),
            latest_jobs: Vec::new(),
            failed_jobs: Vec::new(),
            job_names: Vec::new(),
            selected_tab: TabIndex::Running,
            last_refresh: Instant::now(),
            refresh_interval: Duration::from_secs(60), // 1 minute
            status_message: "Starting...".to_string(),
        }
    }

    pub async fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> Result<()> {
        let mut interval = interval(Duration::from_secs(60)); // Check for events every 60 seconds

        // Initial data load
        self.refresh_data().await?;

        loop {
            tokio::select! {
                _ = interval.tick() => {
                    // Check if we need to refresh data
                    if self.last_refresh.elapsed() >= self.refresh_interval {
                        self.refresh_data().await?;
                    }

                    // Handle input events
                    if event::poll(Duration::from_millis(0))? {
                        if let Event::Key(key) = event::read()? {
                            if key.kind == KeyEventKind::Press {
                                match key.code {
                                    KeyCode::Char('q') | KeyCode::Esc => {
                                        return Ok(());
                                    }
                                    KeyCode::Char('r') => {
                                        self.refresh_data().await?;
                                    }
                                    KeyCode::Right | KeyCode::Tab => {
                                        self.next_tab();
                                    }
                                    KeyCode::Left | KeyCode::BackTab => {
                                        self.previous_tab();
                                    }
                                    KeyCode::Char('1') => self.selected_tab = TabIndex::Running,
                                    KeyCode::Char('2') => self.selected_tab = TabIndex::Latest,
                                    KeyCode::Char('3') => self.selected_tab = TabIndex::Failed,
                                    KeyCode::Char('4') => self.selected_tab = TabIndex::Statistics,
                                    _ => {}
                                }
                            }
                        }
                    }

                    terminal.draw(|f| self.draw(f))?;
                }
            }
        }
    }

    async fn refresh_data(&mut self) -> Result<()> {
        self.status_message = "Refreshing data...".to_string();

        // Fetch running jobs
        match self.db.get_running_job_executions().await {
            Ok(jobs) => {
                self.running_jobs = jobs;
            }
            Err(e) => {
                self.status_message = format!("Error fetching running jobs: {e}");
            }
        }

        // Fetch latest jobs
        match self.db.get_latest_job_executions(20).await {
            Ok(jobs) => {
                self.latest_jobs = jobs;
            }
            Err(e) => {
                self.status_message = format!("Error fetching the latest jobs: {e}");
            }
        }

        // Fetch failed jobs
        match self.db.get_failed_job_executions(Some(20)).await {
            Ok(jobs) => {
                self.failed_jobs = jobs;
            }
            Err(e) => {
                self.status_message = format!("Error fetching failed jobs: {e}");
            }
        }

        // Fetch job names
        match self.db.get_all_job_names().await {
            Ok(names) => {
                self.job_names = names;
            }
            Err(e) => {
                self.status_message = format!("Error fetching job names: {e}");
            }
        }

        self.last_refresh = Instant::now();
        self.status_message = format!("Last updated: {}", chrono::Local::now().format("%H:%M:%S"));
        Ok(())
    }

    fn next_tab(&mut self) {
        self.selected_tab = match self.selected_tab {
            TabIndex::Running => TabIndex::Latest,
            TabIndex::Latest => TabIndex::Failed,
            TabIndex::Failed => TabIndex::Statistics,
            TabIndex::Statistics => TabIndex::Running,
        };
    }

    fn previous_tab(&mut self) {
        self.selected_tab = match self.selected_tab {
            TabIndex::Running => TabIndex::Statistics,
            TabIndex::Latest => TabIndex::Running,
            TabIndex::Failed => TabIndex::Latest,
            TabIndex::Statistics => TabIndex::Failed,
        };
    }

    fn draw(&self, f: &mut Frame) {
        let layout_sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header
                Constraint::Min(0),    // Main content
                Constraint::Length(3), // Footer
            ])
            .split(f.area());

        // Header with tabs
        self.draw_header(f, layout_sections[0]);

        // Main content based on the selected tab
        match self.selected_tab {
            TabIndex::Running => self.draw_running_jobs(f, layout_sections[1]),
            TabIndex::Latest => self.draw_latest_jobs(f, layout_sections[1]),
            TabIndex::Failed => self.draw_failed_jobs(f, layout_sections[1]),
            TabIndex::Statistics => self.draw_statistics(f, layout_sections[1]),
        }

        // Footer with status and controls
        self.draw_footer(f, layout_sections[2]);
    }

    fn draw_header(&self, f: &mut Frame, area: Rect) {
        let titles = vec!["Running", "Latest", "Failed", "Statistics"];
        let tabs = Tabs::new(titles)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Spring Batch Monitor"),
            )
            .select(self.selected_tab as usize)
            .style(Style::default().fg(Color::Cyan))
            .highlight_style(
                Style::default()
                    .add_modifier(Modifier::BOLD)
                    .bg(Color::Blue),
            );
        f.render_widget(tabs, area);
    }

    fn draw_running_jobs(&self, f: &mut Frame, area: Rect) {
        if self.running_jobs.is_empty() {
            let paragraph = Paragraph::new("No running jobs found")
                .block(Block::default().borders(Borders::ALL).title("Running Jobs"))
                .style(Style::default().fg(Color::Yellow));
            f.render_widget(paragraph, area);
            return;
        }

        let rows: Vec<Row> = self
            .running_jobs
            .iter()
            .map(|job| {
                let duration = job
                    .start_time
                    .map(|start| {
                        let now = chrono::Utc::now().naive_utc();
                        let duration = now.signed_duration_since(start);
                        format!(
                            "{}m {}s",
                            duration.num_minutes(),
                            duration.num_seconds() % 60
                        )
                    })
                    .unwrap_or_else(|| "N/A".to_string());

                Row::new(vec![
                    job.job_execution_id.to_string(),
                    job.job_instance_id.to_string(),
                    job.status
                        .as_ref()
                        .unwrap_or(&"UNKNOWN".to_string())
                        .clone(),
                    job.start_time
                        .map(|t| t.format("%H:%M:%S").to_string())
                        .unwrap_or_else(|| "N/A".to_string()),
                    duration,
                ])
            })
            .collect();

        let table = Table::new(
            rows,
            &[
                Constraint::Length(10),
                Constraint::Length(12),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(10),
            ],
        )
            .header(
                Row::new(vec![
                    "Job ID",
                    "Instance ID",
                    "Status",
                    "Started",
                    "Duration",
                ])
                    .style(Style::default().add_modifier(Modifier::BOLD)),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!("Running Jobs ({})", self.running_jobs.len())),
            )
            .style(Style::default().fg(Color::Green));

        f.render_widget(table, area);
    }

    fn draw_latest_jobs(&self, f: &mut Frame, area: Rect) {
        let items: Vec<ListItem> = self
            .latest_jobs
            .iter()
            .map(|job| {
                let status_color = match job.status.as_deref() {
                    Some("COMPLETED") => Color::Green,
                    Some("FAILED") => Color::Red,
                    Some("STARTED") | Some("STARTING") => Color::Yellow,
                    _ => Color::White,
                };

                let line = Line::from(vec![
                    Span::styled(
                        format!("[{}] ", job.job_execution_id),
                        Style::default().fg(Color::Cyan),
                    ),
                    Span::styled(
                        job.status.as_deref().unwrap_or("UNKNOWN"),
                        Style::default()
                            .fg(status_color)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" - "),
                    Span::styled(
                        job.create_time.format("%Y-%m-%d %H:%M:%S").to_string(),
                        Style::default().fg(Color::Gray),
                    ),
                ]);

                ListItem::new(line)
            })
            .collect();

        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!("Latest Jobs ({})", self.latest_jobs.len())),
        );

        f.render_widget(list, area);
    }

    fn draw_failed_jobs(&self, f: &mut Frame, area: Rect) {
        let items: Vec<ListItem> = self
            .failed_jobs
            .iter()
            .map(|job| {
                let mut spans = vec![
                    Span::styled(
                        format!("[{}] ", job.job_execution_id),
                        Style::default().fg(Color::Cyan),
                    ),
                    Span::styled(
                        "FAILED",
                        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" - "),
                    Span::styled(
                        job.create_time.format("%Y-%m-%d %H:%M:%S").to_string(),
                        Style::default().fg(Color::Gray),
                    ),
                ];

                if let Some(exit_message) = &job.exit_message {
                    if !exit_message.is_empty() {
                        spans.push(Span::raw(" - "));
                        spans.push(Span::styled(
                            exit_message.chars().take(50).collect::<String>(),
                            Style::default().fg(Color::Red),
                        ));
                    }
                }

                ListItem::new(Line::from(spans))
            })
            .collect();

        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!("Failed Jobs ({})", self.failed_jobs.len())),
        );

        f.render_widget(list, area);
    }

    fn draw_statistics(&self, f: &mut Frame, area: Rect) {
        let mut text = Vec::new();

        text.push(Line::from(vec![
            Span::styled("Job Names: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(self.job_names.len().to_string()),
        ]));

        text.push(Line::from(""));

        text.push(Line::from(vec![
            Span::styled(
                "Running Jobs: ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(self.running_jobs.len().to_string()),
        ]));

        text.push(Line::from(vec![
            Span::styled(
                "Recent Jobs: ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(self.latest_jobs.len().to_string()),
        ]));

        text.push(Line::from(vec![
            Span::styled(
                "Failed Jobs: ",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw(self.failed_jobs.len().to_string()),
        ]));

        text.push(Line::from(""));
        text.push(Line::from("Available Job Names:"));

        for (i, job_name) in self.job_names.iter().enumerate() {
            if i < 10 {
                // Limit to first 10 job names
                text.push(Line::from(vec![
                    Span::raw("  • "),
                    Span::styled(job_name, Style::default().fg(Color::Green)),
                ]));
            }
        }

        if self.job_names.len() > 10 {
            text.push(Line::from(vec![
                Span::raw("  ... and "),
                Span::raw((self.job_names.len() - 10).to_string()),
                Span::raw(" more"),
            ]));
        }

        let paragraph = Paragraph::new(Text::from(text))
            .block(Block::default().borders(Borders::ALL).title("Statistics"));

        f.render_widget(paragraph, area);
    }

    fn draw_footer(&self, f: &mut Frame, area: Rect) {
        let text = vec![
            Line::from(vec![
                Span::styled("Controls: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw("Tab/←→: Switch tabs | "),
                Span::raw("R: Refresh | "),
                Span::raw("Q/Esc: Quit | "),
                Span::raw("1-4: Quick tab switch"),
            ]),
            Line::from(vec![
                Span::styled("Status: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(&self.status_message),
            ]),
        ];

        let paragraph = Paragraph::new(text).block(Block::default().borders(Borders::ALL));

        f.render_widget(paragraph, area);
    }
}

pub async fn run_tui(db: SpringBatchReader) -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run it
    let mut app = AppContext::new(db);
    let res = app.run(&mut terminal).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    res
}
