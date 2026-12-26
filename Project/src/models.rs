use serde::Deserialize;

#[derive(Deserialize)]
pub struct CurrentWeather {
    #[serde(rename = "temperature_2m")]
    pub temperature: f64,

    #[serde(rename = "relative_humidity_2m")]
    pub humidity: Option<u32>,
}

#[derive(Deserialize)]
pub struct WeatherResponse {
    pub current: CurrentWeather,
}

#[derive(Deserialize)]
pub struct Location {
    pub id: u32,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub country: Option<String>,
}

#[derive(Deserialize)]
pub struct GeocodingResponse {
    pub results: Option<Vec<Location>>,
}
