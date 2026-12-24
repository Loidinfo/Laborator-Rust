use reqwest::blocking::Client;
use std::time::Duration;

pub fn fetch_weather() -> Result<String, reqwest::Error> {
    let url = "https://api.open-meteo.com/v1/forecast?latitude=47.16&longitude=27.58&current=temperature_2m,relative_humidity_2m";

    let client = Client::builder().timeout(Duration::from_secs(10)).build()?;

    let response = client.get(url).send()?;
    let response = response.error_for_status()?;

    let body = response.text()?;

    Ok(body)
}
