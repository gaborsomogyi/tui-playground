import React, { useState, useEffect, useCallback } from "react";
import { render, Box, Text, useApp, useInput } from "ink";
import SelectInput from "ink-select-input";
import Spinner from "ink-spinner";

// ── City data ────────────────────────────────────────────────────────────────

interface City {
  label: string;
  value: string;
  latitude: number;
  longitude: number;
}

const CITIES: City[] = [
  { label: "Barcelona", value: "barcelona", latitude: 41.39, longitude: 2.17 },
  { label: "London", value: "london", latitude: 51.51, longitude: -0.13 },
  { label: "Tokyo", value: "tokyo", latitude: 35.68, longitude: 139.69 },
  { label: "New York", value: "new_york", latitude: 40.71, longitude: -74.01 },
  { label: "Sydney", value: "sydney", latitude: -33.87, longitude: 151.21 },
  { label: "Berlin", value: "berlin", latitude: 52.52, longitude: 13.41 },
];

// ── Weather types ────────────────────────────────────────────────────────────

interface WeatherData {
  temperature: number;
  temperatureUnit: string;
  windSpeed: number;
  windSpeedUnit: string;
  humidity: number;
  humidityUnit: string;
  time: string;
}

// ── Fetch helper ─────────────────────────────────────────────────────────────

async function fetchWeather(
  latitude: number,
  longitude: number
): Promise<WeatherData> {
  const url = `https://api.open-meteo.com/v1/forecast?latitude=${latitude}&longitude=${longitude}&current=temperature_2m,wind_speed_10m,relative_humidity_2m&timezone=auto`;
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`API error: ${res.status} ${res.statusText}`);
  }
  const json = await res.json();
  const current = json.current;
  const units = json.current_units;
  return {
    temperature: current.temperature_2m,
    temperatureUnit: units.temperature_2m,
    windSpeed: current.wind_speed_10m,
    windSpeedUnit: units.wind_speed_10m,
    humidity: current.relative_humidity_2m,
    humidityUnit: units.relative_humidity_2m,
    time: current.time,
  };
}

// ── Temperature color ────────────────────────────────────────────────────────

function tempColor(temp: number): string {
  if (temp <= 0) return "cyan";
  if (temp <= 10) return "blue";
  if (temp <= 20) return "green";
  if (temp <= 30) return "yellow";
  return "red";
}

// ── Weather icon (ASCII) ─────────────────────────────────────────────────────

function weatherIcon(temp: number): string {
  if (temp <= 0) return "***";
  if (temp <= 15) return "~~~";
  if (temp <= 25) return " ~ ";
  return " o ";
}

// ── Components ───────────────────────────────────────────────────────────────

function Header() {
  return (
    <Box
      borderStyle="double"
      borderColor="cyan"
      paddingX={2}
      justifyContent="center"
    >
      <Text bold color="cyan">
        Weather Dashboard
      </Text>
    </Box>
  );
}

function CitySelector({
  onSelect,
}: {
  onSelect: (city: City) => void;
}) {
  const items = CITIES.map((c) => ({ label: c.label, value: c.value }));

  const handleSelect = useCallback(
    (item: { label: string; value: string }) => {
      const city = CITIES.find((c) => c.value === item.value);
      if (city) onSelect(city);
    },
    [onSelect]
  );

  return (
    <Box flexDirection="column" paddingX={1}>
      <Box marginBottom={1}>
        <Text bold color="yellow">
          Select a city:
        </Text>
      </Box>
      <SelectInput items={items} onSelect={handleSelect} />
      <Box marginTop={1}>
        <Text dimColor>Use arrow keys to navigate, Enter to select, q to quit</Text>
      </Box>
    </Box>
  );
}

function LoadingView({ cityName }: { cityName: string }) {
  return (
    <Box
      flexDirection="column"
      alignItems="center"
      paddingY={1}
      paddingX={2}
    >
      <Box>
        <Text color="green">
          <Spinner type="dots" />
        </Text>
        <Text>
          {" "}
          Fetching weather for <Text bold color="yellow">{cityName}</Text>...
        </Text>
      </Box>
    </Box>
  );
}

function ErrorView({
  message,
  onBack,
}: {
  message: string;
  onBack: () => void;
}) {
  useInput((_input, key) => {
    if (key.escape || _input === "b") {
      onBack();
    }
  });

  return (
    <Box
      flexDirection="column"
      borderStyle="round"
      borderColor="red"
      paddingX={2}
      paddingY={1}
    >
      <Text bold color="red">
        Error
      </Text>
      <Text color="red">{message}</Text>
      <Box marginTop={1}>
        <Text dimColor>Press b or Esc to go back</Text>
      </Box>
    </Box>
  );
}

function WeatherDisplay({
  city,
  weather,
  onBack,
}: {
  city: City;
  weather: WeatherData;
  onBack: () => void;
}) {
  useInput((_input, key) => {
    if (key.escape || _input === "b") {
      onBack();
    }
  });

  const tColor = tempColor(weather.temperature);
  const icon = weatherIcon(weather.temperature);

  return (
    <Box flexDirection="column" paddingX={1}>
      {/* City name header */}
      <Box
        borderStyle="round"
        borderColor="magenta"
        paddingX={2}
        justifyContent="center"
        marginBottom={1}
      >
        <Text bold color="magenta">
          {city.label}
        </Text>
      </Box>

      {/* Weather cards row */}
      <Box flexDirection="row" gap={1}>
        {/* Temperature */}
        <Box
          flexDirection="column"
          borderStyle="round"
          borderColor={tColor}
          paddingX={2}
          paddingY={1}
          minWidth={22}
          alignItems="center"
        >
          <Text dimColor>Temperature</Text>
          <Text bold color={tColor}>
            {icon}
          </Text>
          <Text bold color={tColor}>
            {weather.temperature}
            {weather.temperatureUnit}
          </Text>
        </Box>

        {/* Wind Speed */}
        <Box
          flexDirection="column"
          borderStyle="round"
          borderColor="blue"
          paddingX={2}
          paddingY={1}
          minWidth={22}
          alignItems="center"
        >
          <Text dimColor>Wind Speed</Text>
          <Text bold color="blue">
            {"~->"}
          </Text>
          <Text bold color="blue">
            {weather.windSpeed} {weather.windSpeedUnit}
          </Text>
        </Box>

        {/* Humidity */}
        <Box
          flexDirection="column"
          borderStyle="round"
          borderColor="greenBright"
          paddingX={2}
          paddingY={1}
          minWidth={22}
          alignItems="center"
        >
          <Text dimColor>Humidity</Text>
          <Text bold color="greenBright">
            {":::"}
          </Text>
          <Text bold color="greenBright">
            {weather.humidity}
            {weather.humidityUnit}
          </Text>
        </Box>
      </Box>

      {/* Last updated */}
      <Box marginTop={1} paddingX={1}>
        <Text dimColor>
          Last updated: {weather.time.replace("T", " ")}
        </Text>
      </Box>

      {/* Controls */}
      <Box marginTop={1} paddingX={1}>
        <Text dimColor>Press </Text>
        <Text color="yellow" bold>
          b
        </Text>
        <Text dimColor> or </Text>
        <Text color="yellow" bold>
          Esc
        </Text>
        <Text dimColor> to select another city</Text>
      </Box>
    </Box>
  );
}

// ── App ──────────────────────────────────────────────────────────────────────

type Screen =
  | { kind: "select" }
  | { kind: "loading"; city: City }
  | { kind: "weather"; city: City; weather: WeatherData }
  | { kind: "error"; message: string };

function App() {
  const { exit } = useApp();
  const [screen, setScreen] = useState<Screen>({ kind: "select" });

  // Quit on q when on the select screen
  useInput((input, _key) => {
    if (input === "q" && screen.kind === "select") {
      exit();
    }
  });

  // Fetch weather when entering loading state
  useEffect(() => {
    if (screen.kind !== "loading") return;
    let cancelled = false;
    const city = screen.city;

    fetchWeather(city.latitude, city.longitude)
      .then((weather) => {
        if (!cancelled) {
          setScreen({ kind: "weather", city, weather });
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          const msg = err instanceof Error ? err.message : String(err);
          setScreen({ kind: "error", message: msg });
        }
      });

    return () => {
      cancelled = true;
    };
  }, [screen.kind === "loading" ? screen.city.value : null]);

  const handleCitySelect = useCallback((city: City) => {
    setScreen({ kind: "loading", city });
  }, []);

  const handleBack = useCallback(() => {
    setScreen({ kind: "select" });
  }, []);

  return (
    <Box flexDirection="column" paddingY={1}>
      <Header />
      <Box marginTop={1}>
        {screen.kind === "select" && (
          <CitySelector onSelect={handleCitySelect} />
        )}
        {screen.kind === "loading" && (
          <LoadingView cityName={screen.city.label} />
        )}
        {screen.kind === "weather" && (
          <WeatherDisplay
            city={screen.city}
            weather={screen.weather}
            onBack={handleBack}
          />
        )}
        {screen.kind === "error" && (
          <ErrorView message={screen.message} onBack={handleBack} />
        )}
      </Box>
    </Box>
  );
}

// ── Entry point ──────────────────────────────────────────────────────────────

render(<App />);
