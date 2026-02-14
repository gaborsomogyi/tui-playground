"""
Weather Dashboard - A Textual TUI application.

Displays current weather data for selected cities using the Open-Meteo API.
"""

import httpx

from textual import on, work
from textual.app import App, ComposeResult
from textual.containers import Container, Horizontal, Vertical, VerticalScroll
from textual.widgets import Footer, Header, Label, LoadingIndicator, Select, Static


# ---------------------------------------------------------------------------
# City data: name -> (latitude, longitude)
# ---------------------------------------------------------------------------
CITIES: dict[str, tuple[float, float]] = {
    "Barcelona": (41.39, 2.17),
    "London": (51.51, -0.13),
    "Tokyo": (35.68, 139.69),
    "New York": (40.71, -74.01),
    "Sydney": (-33.87, 151.21),
    "Berlin": (52.52, 13.41),
}

OPEN_METEO_URL = "https://api.open-meteo.com/v1/forecast"


# ---------------------------------------------------------------------------
# Custom widgets
# ---------------------------------------------------------------------------
class WeatherCard(Static):
    """A styled card that shows a single weather metric."""

    def __init__(self, title: str, value: str = "--", unit: str = "", **kwargs) -> None:
        super().__init__(**kwargs)
        self._title = title
        self._value = value
        self._unit = unit

    def compose(self) -> ComposeResult:
        yield Label(self._title, classes="card-title")
        yield Label(f"{self._value} {self._unit}", id=f"val-{self.id}" if self.id else None, classes="card-value")

    def set_value(self, value: str, unit: str = "") -> None:
        self._value = value
        self._unit = unit
        val_label = self.query_one(".card-value", Label)
        val_label.update(f"{value} {unit}")


class WeatherPanel(Static):
    """Container that holds the three weather metric cards."""

    def compose(self) -> ComposeResult:
        with Horizontal(id="cards"):
            yield WeatherCard("Temperature", id="temp-card", classes="weather-card")
            yield WeatherCard("Wind Speed", id="wind-card", classes="weather-card")
            yield WeatherCard("Humidity", id="humidity-card", classes="weather-card")

    def display_weather(self, data: dict) -> None:
        current = data.get("current", {})
        units = data.get("current_units", {})

        temp = current.get("temperature_2m", "--")
        temp_unit = units.get("temperature_2m", "")
        wind = current.get("wind_speed_10m", "--")
        wind_unit = units.get("wind_speed_10m", "")
        humidity = current.get("relative_humidity_2m", "--")
        humidity_unit = units.get("relative_humidity_2m", "")

        self.query_one("#temp-card", WeatherCard).set_value(str(temp), temp_unit)
        self.query_one("#wind-card", WeatherCard).set_value(str(wind), wind_unit)
        self.query_one("#humidity-card", WeatherCard).set_value(str(humidity), humidity_unit)

    def clear_weather(self) -> None:
        self.query_one("#temp-card", WeatherCard).set_value("--")
        self.query_one("#wind-card", WeatherCard).set_value("--")
        self.query_one("#humidity-card", WeatherCard).set_value("--")


# ---------------------------------------------------------------------------
# Main application
# ---------------------------------------------------------------------------
class WeatherDashboard(App):
    """A weather dashboard TUI built with Textual."""

    TITLE = "Weather Dashboard"
    SUB_TITLE = "Powered by Open-Meteo"

    CSS = """
    Screen {
        background: $surface;
    }

    #main-container {
        width: 100%;
        height: 100%;
        padding: 1 2;
    }

    #selector-area {
        height: auto;
        width: 100%;
        margin-bottom: 1;
    }

    #city-select {
        width: 40;
    }

    #city-label {
        margin: 1 0 0 0;
        color: $text-muted;
        text-style: bold;
    }

    #status-bar {
        height: 3;
        width: 100%;
        content-align: center middle;
        margin: 1 0;
    }

    #status-message {
        text-align: center;
        width: 100%;
        color: $text-muted;
        text-style: italic;
    }

    #weather-panel {
        height: auto;
        width: 100%;
    }

    #cards {
        height: auto;
        width: 100%;
        align: center middle;
    }

    .weather-card {
        width: 1fr;
        height: auto;
        min-height: 7;
        margin: 0 1;
        padding: 1 2;
        border: tall $primary;
        background: $panel;
        content-align: center middle;
    }

    .weather-card:hover {
        border: tall $secondary;
        background: $panel-lighten-1;
    }

    .card-title {
        text-align: center;
        width: 100%;
        color: $text-muted;
        text-style: bold;
        margin-bottom: 1;
    }

    .card-value {
        text-align: center;
        width: 100%;
        color: $text;
        text-style: bold;
    }

    #temp-card .card-value {
        color: $error;
    }

    #wind-card .card-value {
        color: $primary;
    }

    #humidity-card .card-value {
        color: $success;
    }

    LoadingIndicator {
        height: 3;
    }

    #detail-area {
        height: auto;
        width: 100%;
        margin-top: 1;
        padding: 1 2;
        border: round $accent;
        background: $panel;
    }

    #detail-title {
        text-style: bold;
        color: $accent;
        margin-bottom: 1;
    }

    #detail-text {
        color: $text;
    }
    """

    BINDINGS = [
        ("q", "quit", "Quit"),
        ("r", "refresh", "Refresh"),
        ("d", "toggle_dark", "Dark/Light"),
        ("1", "select_city(0)", "Barcelona"),
        ("2", "select_city(1)", "London"),
        ("3", "select_city(2)", "Tokyo"),
        ("4", "select_city(3)", "New York"),
        ("5", "select_city(4)", "Sydney"),
        ("6", "select_city(5)", "Berlin"),
    ]

    def __init__(self) -> None:
        super().__init__()
        self._current_city: str | None = None

    def compose(self) -> ComposeResult:
        yield Header(show_clock=True)
        with Vertical(id="main-container"):
            with Horizontal(id="selector-area"):
                yield Label("City:", id="city-label")
                yield Select(
                    [(name, name) for name in CITIES],
                    prompt="Choose a city",
                    id="city-select",
                )
            with Container(id="status-bar"):
                yield Label("Select a city to view weather data", id="status-message")
            yield WeatherPanel(id="weather-panel")
            with Vertical(id="detail-area"):
                yield Label("Location Details", id="detail-title")
                yield Label("No city selected.", id="detail-text")
        yield Footer()

    # ------------------------------------------------------------------
    # Event handlers
    # ------------------------------------------------------------------

    @on(Select.Changed, "#city-select")
    def on_city_changed(self, event: Select.Changed) -> None:
        """Handle city selection change."""
        if event.value is not None and event.value != Select.BLANK:
            city = str(event.value)
            self._current_city = city
            self.fetch_weather(city)
        else:
            self._current_city = None
            self.query_one("#weather-panel", WeatherPanel).clear_weather()
            self.query_one("#status-message", Label).update(
                "Select a city to view weather data"
            )
            self.query_one("#detail-text", Label).update("No city selected.")

    def action_refresh(self) -> None:
        """Refresh weather data for the current city."""
        if self._current_city:
            self.fetch_weather(self._current_city)

    def action_select_city(self, index: int) -> None:
        """Select a city by number key."""
        city_names = list(CITIES.keys())
        if 0 <= index < len(city_names):
            city = city_names[index]
            self.query_one("#city-select", Select).value = city

    # ------------------------------------------------------------------
    # Data fetching
    # ------------------------------------------------------------------

    @work(exclusive=True)
    async def fetch_weather(self, city: str) -> None:
        """Fetch weather data from Open-Meteo for the given city."""
        status = self.query_one("#status-message", Label)
        panel = self.query_one("#weather-panel", WeatherPanel)
        detail = self.query_one("#detail-text", Label)

        status.update(f"Fetching weather for {city}...")
        panel.loading = True

        lat, lon = CITIES[city]

        try:
            async with httpx.AsyncClient() as client:
                response = await client.get(
                    OPEN_METEO_URL,
                    params={
                        "latitude": lat,
                        "longitude": lon,
                        "current": "temperature_2m,wind_speed_10m,relative_humidity_2m",
                        "timezone": "auto",
                    },
                    timeout=10.0,
                )
                response.raise_for_status()
                data = response.json()
        except httpx.HTTPStatusError as exc:
            panel.loading = False
            status.update(f"HTTP error: {exc.response.status_code}")
            panel.clear_weather()
            detail.update(f"Failed to fetch data for {city}.")
            return
        except (httpx.RequestError, httpx.TimeoutException) as exc:
            panel.loading = False
            status.update(f"Network error: {exc}")
            panel.clear_weather()
            detail.update(f"Could not reach the weather service. Check your connection.")
            return

        panel.loading = False
        panel.display_weather(data)

        tz = data.get("timezone", "unknown")
        elevation = data.get("elevation", "?")
        current_time = data.get("current", {}).get("time", "?")

        status.update(f"Weather for {city} (updated: {current_time})")
        detail.update(
            f"Lat: {lat}  Lon: {lon}  |  Timezone: {tz}  |  Elevation: {elevation}m"
        )


# ---------------------------------------------------------------------------
# Entry point
# ---------------------------------------------------------------------------
if __name__ == "__main__":
    app = WeatherDashboard()
    app.run()
