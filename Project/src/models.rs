use serde::Deserialize;

#[derive(Deserialize)]
pub struct CurrentWeather {
    #[serde(rename = "temperature_2m")]
    pub temperature: f64,

    #[serde(rename = "relative_humidity_2m")]
    pub humidity: Option<u32>,

    pub apparent_temperature: Option<f64>,

    #[serde(rename = "wind_speed_10m")]
    pub wind_speed: Option<f64>,

    pub weather_code: Option<u8>,

    pub time: String,
}

#[derive(Deserialize)]
pub struct WeatherResponse {
    pub current: CurrentWeather,
    pub daily: DailyForecast,
}

#[derive(Deserialize, Clone)]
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

#[derive(Deserialize)]
pub struct DailyForecast {
    pub time: Vec<String>,

    #[serde(rename = "temperature_2m_max")]
    pub temperature_max: Vec<Option<f64>>,

    #[serde(rename = "temperature_2m_min")]
    pub temperature_min: Vec<Option<f64>>,

    pub weather_code: Vec<Option<u8>>,
}

#[derive(Deserialize)]
pub struct AirQuality {
    pub time: String,
    pub european_aqi: Option<u32>,
    pub pm2_5: Option<f64>,
    pub pm10: Option<f64>,
}

#[derive(Deserialize)]
pub struct AirQualityResponse {
    pub current: AirQuality,
}
