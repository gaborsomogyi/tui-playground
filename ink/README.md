# Ink Weather Dashboard

A terminal-based weather dashboard built with [Ink](https://github.com/vadimdemedes/ink) (React for the terminal). Fetches real-time weather data from the [Open-Meteo API](https://open-meteo.com/) and displays temperature, wind speed, and humidity for cities around the world.

## How to run

```bash
npm install
npx tsx app.tsx
```

## Controls

| Key | Action |
|---|---|
| Up/Down arrows | Navigate city list |
| Enter | Select a city |
| b / Esc | Go back to city selector |
| q | Quit (from city selector screen) |

## Cities

Barcelona, London, Tokyo, New York, Sydney, Berlin.

## Features

- City selector with arrow-key navigation
- Live weather data fetched from Open-Meteo (no API key needed)
- Color-coded temperature display (cyan/blue/green/yellow/red)
- Loading spinner while fetching data
- Styled cards with borders for each weather metric
- Error handling with retry capability
