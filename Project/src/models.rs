use serde::{Deserialize, Serialize};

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

#[derive(Deserialize, Serialize, Clone)]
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

impl Location {
    pub fn is_valid(&self) -> bool {
        !self.name.trim().is_empty()
            && (-90.0..=90.0).contains(&self.latitude)
            && (-180.0..=180.0).contains(&self.longitude)
    }
}

impl WeatherResponse {
    pub fn validate(&self) -> Result<(), String> {
        let daily = &self.daily;

        if daily.time.len() != 7 {
            return Err(String::from("Invalid number of forecast days."));
        }

        if daily.temperature_max.len() != daily.time.len()
            || daily.temperature_min.len() != daily.time.len()
            || daily.weather_code.len() != daily.time.len()
        {
            return Err(String::from("Invalid forecast data lengths."));
        }

        if self.current.time.trim().is_empty() {
            return Err(String::from("Invalid weather observation time."));
        }

        Ok(())
    }
}

impl AirQualityResponse {
    pub fn validate(&self) -> Result<(), String> {
        if self.current.time.trim().is_empty() {
            return Err(String::from("Invalid air quality observation time."));
        }

        if let Some(value) = self.current.pm2_5
            && value < 0.0
        {
            return Err(String::from("Invalid PM2.5 value."));
        }

        if let Some(value) = self.current.pm10
            && value < 0.0
        {
            return Err(String::from("Invalid PM10 value."));
        }

        Ok(())
    }
}
