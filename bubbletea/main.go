package main

import (
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"strings"
	"time"

	"github.com/charmbracelet/bubbles/spinner"
	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
)

// ---------------------------------------------------------------------------
// City data
// ---------------------------------------------------------------------------

type city struct {
	Name      string
	Latitude  float64
	Longitude float64
}

var cities = []city{
	{Name: "Barcelona", Latitude: 41.39, Longitude: 2.17},
	{Name: "London", Latitude: 51.51, Longitude: -0.13},
	{Name: "Tokyo", Latitude: 35.68, Longitude: 139.69},
	{Name: "New York", Latitude: 40.71, Longitude: -74.01},
	{Name: "Sydney", Latitude: -33.87, Longitude: 151.21},
	{Name: "Berlin", Latitude: 52.52, Longitude: 13.41},
}

// ---------------------------------------------------------------------------
// Open-Meteo API types
// ---------------------------------------------------------------------------

type currentUnits struct {
	Temperature string `json:"temperature_2m"`
	WindSpeed   string `json:"wind_speed_10m"`
	Humidity    string `json:"relative_humidity_2m"`
}

type currentWeather struct {
	Temperature float64 `json:"temperature_2m"`
	WindSpeed   float64 `json:"wind_speed_10m"`
	Humidity    float64 `json:"relative_humidity_2m"`
	Time        string  `json:"time"`
}

type apiResponse struct {
	CurrentUnits currentUnits   `json:"current_units"`
	Current      currentWeather `json:"current"`
	Timezone     string         `json:"timezone"`
}

// ---------------------------------------------------------------------------
// Weather data (parsed result)
// ---------------------------------------------------------------------------

type weatherData struct {
	CityName    string
	Temperature float64
	TempUnit    string
	WindSpeed   float64
	WindUnit    string
	Humidity    float64
	HumidUnit   string
	Timezone    string
	Time        string
}

// ---------------------------------------------------------------------------
// Bubbletea messages
// ---------------------------------------------------------------------------

type weatherMsg struct {
	data weatherData
}

type weatherErrMsg struct {
	err error
}

// ---------------------------------------------------------------------------
// Fetch weather command
// ---------------------------------------------------------------------------

func fetchWeather(c city) tea.Cmd {
	return func() tea.Msg {
		url := fmt.Sprintf(
			"https://api.open-meteo.com/v1/forecast?latitude=%.2f&longitude=%.2f&current=temperature_2m,wind_speed_10m,relative_humidity_2m&timezone=auto",
			c.Latitude, c.Longitude,
		)

		client := &http.Client{Timeout: 10 * time.Second}
		resp, err := client.Get(url)
		if err != nil {
			return weatherErrMsg{err: fmt.Errorf("request failed: %w", err)}
		}
		defer resp.Body.Close()

		body, err := io.ReadAll(resp.Body)
		if err != nil {
			return weatherErrMsg{err: fmt.Errorf("reading body: %w", err)}
		}

		if resp.StatusCode != http.StatusOK {
			return weatherErrMsg{err: fmt.Errorf("API returned status %d: %s", resp.StatusCode, string(body))}
		}

		var apiResp apiResponse
		if err := json.Unmarshal(body, &apiResp); err != nil {
			return weatherErrMsg{err: fmt.Errorf("decoding JSON: %w", err)}
		}

		return weatherMsg{
			data: weatherData{
				CityName:    c.Name,
				Temperature: apiResp.Current.Temperature,
				TempUnit:    apiResp.CurrentUnits.Temperature,
				WindSpeed:   apiResp.Current.WindSpeed,
				WindUnit:    apiResp.CurrentUnits.WindSpeed,
				Humidity:    apiResp.Current.Humidity,
				HumidUnit:   apiResp.CurrentUnits.Humidity,
				Timezone:    apiResp.Timezone,
				Time:        apiResp.Current.Time,
			},
		}
	}
}

// ---------------------------------------------------------------------------
// Styles
// ---------------------------------------------------------------------------

var (
	titleStyle = lipgloss.NewStyle().
			Bold(true).
			Foreground(lipgloss.Color("#FAFAFA")).
			Background(lipgloss.Color("#7D56F4")).
			Padding(0, 2).
			MarginBottom(1)

	selectedCityStyle = lipgloss.NewStyle().
				Foreground(lipgloss.Color("#7D56F4")).
				Bold(true)

	normalCityStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("#DDDDDD"))

	cursorStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("#7D56F4")).
			Bold(true)

	weatherPanelStyle = lipgloss.NewStyle().
				Border(lipgloss.RoundedBorder()).
				BorderForeground(lipgloss.Color("#7D56F4")).
				Padding(1, 3).
				MarginLeft(2).
				Width(44)

	weatherTitleStyle = lipgloss.NewStyle().
				Bold(true).
				Foreground(lipgloss.Color("#FF79C6")).
				MarginBottom(1)

	weatherLabelStyle = lipgloss.NewStyle().
				Foreground(lipgloss.Color("#8BE9FD")).
				Bold(true).
				Width(14)

	weatherValueStyle = lipgloss.NewStyle().
				Foreground(lipgloss.Color("#F8F8F2"))

	errorStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("#FF5555")).
			Bold(true)

	helpStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("#6272A4")).
			MarginTop(1)

	spinnerStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("#BD93F9"))

	sidebarStyle = lipgloss.NewStyle().
			Width(24)

	layoutStyle = lipgloss.NewStyle().
			Padding(1, 2)
)

// ---------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------

type model struct {
	cursor  int
	loading bool
	spinner spinner.Model
	weather *weatherData
	err     error
}

func initialModel() model {
	s := spinner.New()
	s.Spinner = spinner.Dot
	s.Style = spinnerStyle
	return model{
		spinner: s,
	}
}

// ---------------------------------------------------------------------------
// Bubbletea interface
// ---------------------------------------------------------------------------

func (m model) Init() tea.Cmd {
	return m.spinner.Tick
}

func (m model) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {

	case tea.KeyMsg:
		switch msg.String() {
		case "q", "ctrl+c":
			return m, tea.Quit

		case "up", "k":
			if m.cursor > 0 {
				m.cursor--
			}

		case "down", "j":
			if m.cursor < len(cities)-1 {
				m.cursor++
			}

		case "enter":
			if !m.loading {
				m.loading = true
				m.weather = nil
				m.err = nil
				return m, fetchWeather(cities[m.cursor])
			}
		}

	case weatherMsg:
		m.loading = false
		m.weather = &msg.data
		return m, nil

	case weatherErrMsg:
		m.loading = false
		m.err = msg.err
		return m, nil

	case spinner.TickMsg:
		var cmd tea.Cmd
		m.spinner, cmd = m.spinner.Update(msg)
		return m, cmd
	}

	return m, nil
}

func (m model) View() string {
	var b strings.Builder

	// Title
	b.WriteString(titleStyle.Render("Weather Dashboard"))
	b.WriteString("\n\n")

	// Build the city list (left sidebar)
	var cityList strings.Builder
	for i, c := range cities {
		cursor := "  "
		style := normalCityStyle
		if i == m.cursor {
			cursor = cursorStyle.Render("> ")
			style = selectedCityStyle
		}
		cityList.WriteString(fmt.Sprintf("%s%s\n", cursor, style.Render(c.Name)))
	}
	sidebar := sidebarStyle.Render(cityList.String())

	// Build the right panel (weather / loading / placeholder)
	var panel string
	if m.loading {
		panel = weatherPanelStyle.Render(
			fmt.Sprintf("%s Fetching weather for %s...", m.spinner.View(), cities[m.cursor].Name),
		)
	} else if m.err != nil {
		panel = weatherPanelStyle.Render(
			errorStyle.Render(fmt.Sprintf("Error: %s", m.err.Error())),
		)
	} else if m.weather != nil {
		panel = weatherPanelStyle.Render(renderWeather(*m.weather))
	} else {
		panel = weatherPanelStyle.Copy().
			Foreground(lipgloss.Color("#6272A4")).
			Render("Press Enter to fetch weather\nfor the selected city.")
	}

	// Join sidebar and panel horizontally
	content := lipgloss.JoinHorizontal(lipgloss.Top, sidebar, panel)
	b.WriteString(content)

	// Help bar
	b.WriteString("\n")
	b.WriteString(helpStyle.Render("up/down: navigate | enter: fetch | q: quit"))

	return layoutStyle.Render(b.String())
}

func renderWeather(w weatherData) string {
	var b strings.Builder

	b.WriteString(weatherTitleStyle.Render(fmt.Sprintf("Weather in %s", w.CityName)))
	b.WriteString("\n\n")

	// Temperature
	b.WriteString(weatherLabelStyle.Render("Temperature"))
	b.WriteString(weatherValueStyle.Render(fmt.Sprintf("%.1f %s", w.Temperature, w.TempUnit)))
	b.WriteString("\n")

	// Wind speed
	b.WriteString(weatherLabelStyle.Render("Wind Speed"))
	b.WriteString(weatherValueStyle.Render(fmt.Sprintf("%.1f %s", w.WindSpeed, w.WindUnit)))
	b.WriteString("\n")

	// Humidity
	b.WriteString(weatherLabelStyle.Render("Humidity"))
	b.WriteString(weatherValueStyle.Render(fmt.Sprintf("%.0f %s", w.Humidity, w.HumidUnit)))
	b.WriteString("\n\n")

	// Timezone and observation time
	timeLabel := lipgloss.NewStyle().Foreground(lipgloss.Color("#6272A4")).Italic(true)
	b.WriteString(timeLabel.Render(fmt.Sprintf("Timezone: %s", w.Timezone)))
	b.WriteString("\n")
	b.WriteString(timeLabel.Render(fmt.Sprintf("Observed: %s", w.Time)))

	return b.String()
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

func main() {
	p := tea.NewProgram(initialModel())
	if _, err := p.Run(); err != nil {
		fmt.Printf("Error running program: %v\n", err)
	}
}
