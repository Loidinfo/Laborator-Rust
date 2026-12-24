use serde::Deserialize;

#[derive(Deserialize)]
pub struct CurrentWheather {
    pub temperature: f64,
    pub humidity: Option<u32>,
}
