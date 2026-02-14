use std::io;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame, Terminal,
};
use serde::Deserialize;

// ---------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct City {
    name: &'static str,
    latitude: f64,
    longitude: f64,
}

const CITIES: &[City] = &[
    City { name: "Barcelona", latitude: 41.39, longitude: 2.17 },
    City { name: "London",    latitude: 51.51, longitude: -0.13 },
    City { name: "Tokyo",     latitude: 35.68, longitude: 139.69 },
    City { name: "New York",  latitude: 40.71, longitude: -74.01 },
    City { name: "Sydney",    latitude: -33.87, longitude: 151.21 },
    City { name: "Berlin",    latitude: 52.52, longitude: 13.41 },
];

/// Matches the relevant subset of the Open-Meteo JSON response.
#[derive(Debug, Deserialize)]
struct ApiResponse {
    current: CurrentWeather,
}

#[derive(Debug, Deserialize)]
struct CurrentWeather {
    temperature_2m: f64,
    wind_speed_10m: f64,
    relative_humidity_2m: f64,
}

/// Locally-stored weather snapshot for a city.
#[derive(Debug, Clone)]
struct WeatherData {
    city: String,
    temperature: f64,
    wind_speed: f64,
    humidity: f64,
}

// ---------------------------------------------------------------------------
// Application state
// ---------------------------------------------------------------------------

struct App {
    list_state: ListState,
    weather: Option<WeatherData>,
    status: String,
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            list_state,
            weather: None,
            status: String::from("Press Enter to fetch weather for the selected city."),
            should_quit: false,
        }
    }

    fn selected_index(&self) -> usize {
        self.list_state.selected().unwrap_or(0)
    }

    fn next_city(&mut self) {
        let i = match self.list_state.selected() {
            Some(i) => {
                if i >= CITIES.len() - 1 { 0 } else { i + 1 }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    fn previous_city(&mut self) {
        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 { CITIES.len() - 1 } else { i - 1 }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    fn fetch_weather(&mut self) {
        let city = &CITIES[self.selected_index()];
        self.status = format!("Fetching weather for {}...", city.name);

        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,wind_speed_10m,relative_humidity_2m&timezone=auto",
            city.latitude, city.longitude
        );

        match reqwest::blocking::get(&url) {
            Ok(resp) => match resp.json::<ApiResponse>() {
                Ok(data) => {
                    self.weather = Some(WeatherData {
                        city: city.name.to_string(),
                        temperature: data.current.temperature_2m,
                        wind_speed: data.current.wind_speed_10m,
                        humidity: data.current.relative_humidity_2m,
                    });
                    self.status = format!("Weather loaded for {}.", city.name);
                }
                Err(e) => {
                    self.status = format!("JSON parse error: {e}");
                }
            },
            Err(e) => {
                self.status = format!("Network error: {e}");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// UI rendering
// ---------------------------------------------------------------------------

fn ui(frame: &mut Frame, app: &mut App) {
    // Outer layout: a narrow top bar for the title, the main area, and a
    // bottom status bar.
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // title
            Constraint::Min(0),    // body
            Constraint::Length(3), // status / help
        ])
        .split(frame.area());

    // -- Title bar ----------------------------------------------------------
    let title = Paragraph::new(Line::from(vec![
        Span::styled("  Weather Dashboard  ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan))
            .title(" TUI Weather ")
            .title_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
    );
    frame.render_widget(title, outer[0]);

    // -- Body: city list on the left, weather cards on the right ------------
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(outer[1]);

    render_city_list(frame, app, body[0]);
    render_weather_panel(frame, app, body[1]);

    // -- Status bar ---------------------------------------------------------
    let help_text = Line::from(vec![
        Span::styled(" [Up/Down] ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw("Select city  "),
        Span::styled("[Enter] ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw("Fetch  "),
        Span::styled("[q] ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw("Quit  "),
        Span::styled("| ", Style::default().fg(Color::DarkGray)),
        Span::styled(&app.status, Style::default().fg(Color::Green)),
    ]);
    let status_bar = Paragraph::new(help_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .title(" Controls ")
            .title_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(status_bar, outer[2]);
}

fn render_city_list(frame: &mut Frame, app: &mut App, area: Rect) {
    let items: Vec<ListItem> = CITIES
        .iter()
        .enumerate()
        .map(|(i, city)| {
            let style = if Some(i) == app.list_state.selected() {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(Line::from(Span::styled(
                format!("  {}  ", city.name),
                style,
            )))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Magenta))
                .title(" Cities ")
                .title_style(Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
        )
        .highlight_style(Style::default()) // we handle highlight manually
        .highlight_symbol(">> ");

    frame.render_stateful_widget(list, area, &mut app.list_state);
}

fn render_weather_panel(frame: &mut Frame, app: &App, area: Rect) {
    match &app.weather {
        Some(w) => {
            // Split right panel into three equal cards.
            let cards = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Ratio(1, 3),
                    Constraint::Ratio(1, 3),
                    Constraint::Ratio(1, 3),
                ])
                .split(area);

            // -- Temperature card -------------------------------------------
            let temp_title = format!(" {} - Temperature ", w.city);
            let temp_block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Red))
                .title(temp_title)
                .title_style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD));

            let temp_color = if w.temperature >= 30.0 {
                Color::Red
            } else if w.temperature >= 15.0 {
                Color::Yellow
            } else {
                Color::Blue
            };

            let temp_text = Text::from(vec![
                Line::from(""),
                Line::from(Span::styled(
                    format!("  {:.1} C", w.temperature),
                    Style::default().fg(temp_color).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    format!("  {}", temperature_label(w.temperature)),
                    Style::default().fg(temp_color),
                )),
            ]);

            frame.render_widget(Paragraph::new(temp_text).block(temp_block).wrap(Wrap { trim: false }), cards[0]);

            // -- Wind card --------------------------------------------------
            let wind_block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Green))
                .title(" Wind Speed ")
                .title_style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD));

            let wind_color = if w.wind_speed >= 40.0 {
                Color::Red
            } else if w.wind_speed >= 20.0 {
                Color::Yellow
            } else {
                Color::Green
            };

            let wind_text = Text::from(vec![
                Line::from(""),
                Line::from(Span::styled(
                    format!("  {:.1} km/h", w.wind_speed),
                    Style::default().fg(wind_color).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    format!("  {}", wind_label(w.wind_speed)),
                    Style::default().fg(wind_color),
                )),
            ]);

            frame.render_widget(Paragraph::new(wind_text).block(wind_block).wrap(Wrap { trim: false }), cards[1]);

            // -- Humidity card ----------------------------------------------
            let hum_block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .title(" Humidity ")
                .title_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD));

            let hum_color = if w.humidity >= 80.0 {
                Color::Blue
            } else if w.humidity >= 40.0 {
                Color::Cyan
            } else {
                Color::Yellow
            };

            let hum_text = Text::from(vec![
                Line::from(""),
                Line::from(Span::styled(
                    format!("  {:.0}%", w.humidity),
                    Style::default().fg(hum_color).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    format!("  {}", humidity_label(w.humidity)),
                    Style::default().fg(hum_color),
                )),
            ]);

            frame.render_widget(Paragraph::new(hum_text).block(hum_block).wrap(Wrap { trim: false }), cards[2]);
        }
        None => {
            let placeholder = Paragraph::new(Text::from(vec![
                Line::from(""),
                Line::from(""),
                Line::from(Span::styled(
                    "  Select a city and press Enter to fetch weather data.",
                    Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC),
                )),
            ]))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray))
                    .title(" Weather ")
                    .title_style(Style::default().fg(Color::DarkGray)),
            );
            frame.render_widget(placeholder, area);
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn temperature_label(t: f64) -> &'static str {
    if t >= 35.0 {
        "Very Hot"
    } else if t >= 25.0 {
        "Warm"
    } else if t >= 15.0 {
        "Mild"
    } else if t >= 5.0 {
        "Cool"
    } else {
        "Cold"
    }
}

fn wind_label(w: f64) -> &'static str {
    if w >= 60.0 {
        "Storm"
    } else if w >= 40.0 {
        "Strong"
    } else if w >= 20.0 {
        "Moderate"
    } else if w >= 5.0 {
        "Light"
    } else {
        "Calm"
    }
}

fn humidity_label(h: f64) -> &'static str {
    if h >= 80.0 {
        "Very Humid"
    } else if h >= 60.0 {
        "Humid"
    } else if h >= 40.0 {
        "Comfortable"
    } else {
        "Dry"
    }
}

// ---------------------------------------------------------------------------
// Main / event loop
// ---------------------------------------------------------------------------

fn main() -> io::Result<()> {
    // Set up terminal
    enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;
    let backend = ratatui::backend::CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    // Main loop
    loop {
        terminal.draw(|frame| ui(frame, &mut app))?;

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => {
                            app.should_quit = true;
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            app.next_city();
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            app.previous_city();
                        }
                        KeyCode::Enter => {
                            app.fetch_weather();
                        }
                        _ => {}
                    }
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}
