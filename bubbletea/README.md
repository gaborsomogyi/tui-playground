# Weather Dashboard TUI

A terminal-based weather dashboard built with [Bubbletea](https://github.com/charmbracelet/bubbletea), [Bubbles](https://github.com/charmbracelet/bubbles), and [Lip Gloss](https://github.com/charmbracelet/lipgloss).

Select a city from the list and fetch its current weather data (temperature, wind speed, humidity) from the [Open-Meteo API](https://open-meteo.com/) -- no API key required.

## How to run

```bash
go run .
```

## Controls

| Key          | Action                        |
|--------------|-------------------------------|
| `up` / `k`   | Move cursor up               |
| `down` / `j` | Move cursor down             |
| `enter`      | Fetch weather for selected city |
| `q`          | Quit                         |

## Cities

Barcelona, London, Tokyo, New York, Sydney, Berlin.
