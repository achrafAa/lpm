use anyhow::Result;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame, Terminal,
};
use std::io::{self, stdout};
use std::time::Instant;

pub struct InstallProgress {
    package_name: String,
    current_step: InstallStep,
    download_progress: Option<DownloadProgress>,
    start_time: Instant,
}

#[derive(Clone)]
pub enum InstallStep {
    Downloading,
    Verifying,
    Extracting,
    CreatingSymlinks,
    Recording,
    Complete,
}

struct DownloadProgress {
    bytes_downloaded: u64,
    total_bytes: Option<u64>,
    speed: f64,
}

impl InstallProgress {
    pub fn new(package_name: String) -> Self {
        Self {
            package_name,
            current_step: InstallStep::Downloading,
            download_progress: None,
            start_time: Instant::now(),
        }
    }

    pub fn set_step(&mut self, step: InstallStep) {
        self.current_step = step;
    }

    pub fn update_download(&mut self, bytes_downloaded: u64, total_bytes: Option<u64>) {
        let elapsed = self.start_time.elapsed().as_secs_f64();
        let speed = if elapsed > 0.0 {
            bytes_downloaded as f64 / elapsed
        } else {
            0.0
        };

        self.download_progress = Some(DownloadProgress {
            bytes_downloaded,
            total_bytes,
            speed,
        });
    }

    pub fn render(&self, f: &mut Frame) {
        let chunks = Layout::default()
            .constraints([
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(0),
            ])
            .split(f.size());

        let title = Paragraph::new(format!("Installing: {}", self.package_name))
            .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("LPM Package Manager"),
            );
        f.render_widget(title, chunks[0]);

        let step_text = match &self.current_step {
            InstallStep::Downloading => {
                if let Some(dl) = &self.download_progress {
                    let total_str = dl.total_bytes.map_or("?".to_string(), |b| format_size(b));
                    let downloaded_str = format_size(dl.bytes_downloaded);
                    let speed_str = format_speed(dl.speed);
                    format!("Downloading: {} / {} ({})", downloaded_str, total_str, speed_str)
                } else {
                    "Downloading...".to_string()
                }
            }
            InstallStep::Verifying => "Verifying checksum...".to_string(),
            InstallStep::Extracting => "Extracting archive...".to_string(),
            InstallStep::CreatingSymlinks => "Creating symlinks...".to_string(),
            InstallStep::Recording => "Recording installation...".to_string(),
            InstallStep::Complete => "Installation complete!".to_string(),
        };

        let progress_value = match &self.current_step {
            InstallStep::Downloading => {
                if let Some(dl) = &self.download_progress {
                    if let Some(total) = dl.total_bytes {
                        (dl.bytes_downloaded as f64 / total as f64 * 100.0) as u16
                    } else {
                        0
                    }
                } else {
                    0
                }
            }
            InstallStep::Verifying => 20,
            InstallStep::Extracting => 40,
            InstallStep::CreatingSymlinks => 60,
            InstallStep::Recording => 80,
            InstallStep::Complete => 100,
        };

        let progress = Gauge::default()
            .block(Block::default().borders(Borders::ALL).title(step_text))
            .gauge_style(Style::default().fg(Color::Green))
            .percent(progress_value);
        f.render_widget(progress, chunks[1]);
    }
}

fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;

    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }

    if unit_idx == 0 {
        format!("{} {}", bytes, UNITS[0])
    } else {
        format!("{:.2} {}", size, UNITS[unit_idx])
    }
}

fn format_speed(bytes_per_sec: f64) -> String {
    format!("{}/s", format_size(bytes_per_sec as u64))
}

pub struct TuiContext {
    terminal: Option<Terminal<CrosstermBackend<io::Stdout>>>,
}

impl TuiContext {
    pub fn new(use_tui: bool) -> Result<Self> {
        let terminal = if use_tui {
            crossterm::terminal::enable_raw_mode()?;
            let mut stdout = stdout();
            crossterm::execute!(stdout, crossterm::terminal::EnterAlternateScreen)?;
            Some(Terminal::new(CrosstermBackend::new(stdout))?)
        } else {
            None
        };

        Ok(Self { terminal })
    }

    pub fn render<F>(&mut self, f: F) -> Result<()>
    where
        F: FnOnce(&mut Frame<'_>),
    {
        if let Some(ref mut terminal) = self.terminal {
            terminal.draw(f)?;
        }
        Ok(())
    }
}

impl Drop for TuiContext {
    fn drop(&mut self) {
        if let Some(ref mut terminal) = self.terminal {
            let _ = terminal.show_cursor();
            let _ = crossterm::terminal::disable_raw_mode();
            let _ = crossterm::execute!(
                terminal.backend_mut(),
                crossterm::terminal::LeaveAlternateScreen
            );
        }
    }
}

pub fn should_use_tui(quiet: bool) -> bool {
    !quiet && atty::is(atty::Stream::Stdout)
}

