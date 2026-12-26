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
