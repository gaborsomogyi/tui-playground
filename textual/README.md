# Weather Dashboard TUI

A terminal-based weather dashboard built with [Textual](https://textual.textualize.io/). It fetches live weather data from the [Open-Meteo API](https://open-meteo.com/) (free, no API key required) and displays temperature, wind speed, and humidity for selected cities.

## Setup

```bash
pip install -r requirements.txt
```

## How to Run

```bash
python3 app.py
```

## Controls

| Key       | Action                          |
|-----------|---------------------------------|
| `1`-`6`   | Quick-select a city (Barcelona, London, Tokyo, New York, Sydney, Berlin) |
| `r`       | Refresh weather data            |
| `d`       | Toggle dark/light mode          |
| `q`       | Quit                            |
| `Tab`     | Navigate between widgets        |
| `Enter`   | Open/confirm the city selector  |
| Mouse     | Click to select cities and interact with the UI |

## Features

- City selector dropdown with 6 major cities
- Live weather data (temperature, wind speed, humidity) in styled panels
- Loading indicator while fetching data
- Error handling for network failures
- Keyboard shortcuts for quick city selection
- Dark/light mode toggle
- Full keyboard navigation and mouse support
- Location details (coordinates, timezone, elevation)

## Cities

Barcelona, London, Tokyo, New York, Sydney, Berlin

## API

Uses the Open-Meteo forecast API, which is free and requires no authentication.
