# TUI Weather Dashboard

A terminal-based weather dashboard built with [Ratatui](https://ratatui.rs/) and Rust. It fetches live weather data from the free [Open-Meteo API](https://open-meteo.com/) and displays temperature, wind speed, and humidity in a styled, interactive interface.

## Features

- Interactive city selector with 6 cities: Barcelona, London, Tokyo, New York, Sydney, Berlin
- Live weather data fetched from Open-Meteo (no API key required)
- Color-coded weather cards with descriptive labels (e.g. "Warm", "Light wind", "Comfortable humidity")
- Vim-style and arrow key navigation

## How to Run

```
cargo run
```

## Controls

| Key          | Action                          |
|--------------|---------------------------------|
| Up / k       | Move selection up               |
| Down / j     | Move selection down             |
| Enter        | Fetch weather for selected city |
| q / Esc      | Quit                            |

## Dependencies

- **ratatui** - Terminal UI framework
- **crossterm** - Cross-platform terminal manipulation
- **reqwest** (blocking) - HTTP client for API calls
- **serde / serde_json** - JSON deserialization
