use reqwest::blocking::Client;
use std::time::Duration;

pub fn fetch_weather(latitude: f64, longitude: f64) -> Result<String, reqwest::Error> {
    let url = "https://api.open-meteo.com/v1/forecast";

    let client = Client::builder().timeout(Duration::from_secs(10)).build()?;

    let response = client
        .get(url)
        .query(&[
            ("latitude", latitude.to_string()),
            ("longitude", longitude.to_string()),
            (
                "current",
                String::from("temperature_2m,relative_humidity_2m,apparent_temperature,wind_speed_10m,weather_code"),
            ),
            ("timezone", String::from("auto")),
            (
                "daily",
                String::from("temperature_2m_max,temperature_2m_min,weather_code"),
            ),
            ("forecast_days", String::from("7")),
        ])
        .send()?;

    let response = response.error_for_status()?;

    let body = response.text()?;
    Ok(body)
}

pub fn search_location(city: &str) -> Result<String, reqwest::Error> {
    let url = "https://geocoding-api.open-meteo.com/v1/search";

    let client = Client::builder().timeout(Duration::from_secs(10)).build()?;

    let response = client
        .get(url)
        .query(&[
            ("name", city),
            ("count", "5"),
            ("language", "ro"),
            ("format", "json"),
        ])
        .send()?;
    let response = response.error_for_status()?;

    let body = response.text()?;

    Ok(body)
}

pub fn fetch_air_quality(latitude: f64, longitude: f64) -> Result<String, reqwest::Error> {
    let url = "https://air-quality-api.open-meteo.com/v1/air-quality";

    let client = Client::builder().timeout(Duration::from_secs(10)).build()?;

    let response = client
        .get(url)
        .query(&[
            ("latitude", latitude.to_string()),
            ("longitude", longitude.to_string()),
            ("current", String::from("european_aqi,pm2_5,pm10")),
            ("timezone", String::from("auto")),
        ])
        .send()?;

    let response = response.error_for_status()?;

    let body = response.text()?;

    Ok(body)
}

pub fn error_message(service: &str, error: &reqwest::Error) -> String {
    if error.is_timeout() {
        format!("{}: Request timed out. Please try again.", service)
    } else if error.is_connect() {
        format!(
            "{}: Connection failed. Check your internet connection.",
            service
        )
    } else if let Some(status) = error.status() {
        format!("{}: HTTP error {}.", service, status.as_u16())
    } else {
        format!("{}: {}", service, error)
    }
}
