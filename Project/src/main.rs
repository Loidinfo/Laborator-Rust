mod models;

use models::CurrentWheather;

fn main() {
    let json = r#"{
        "temperature": 10.5,
        "humidity": 75
    }"#;

    let result = serde_json::from_str::<CurrentWheather>(json);

    match result {
        Ok(weather) => {
            println!("Temperature: {}°C", weather.temperature);

            match weather.humidity {
                Some(value) => println!("Humidity: {}%", value),
                None => println!("Humidity: Not available"),
            }
        }
        Err(e) => {
            eprintln!("Failed to parse JSON: {}", e);
        }
    }
}
