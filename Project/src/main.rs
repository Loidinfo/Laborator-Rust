use std::io;
mod api;
mod favorite;
mod gui;
mod models;
mod weather;
use models::{AirQualityResponse, GeocodingResponse, WeatherResponse};

fn run_cli() {
    println!("Enter a city name to search for locations:");

    let mut city = String::new();

    match io::stdin().read_line(&mut city) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("Input error: {}", e);
            return;
        }
    }

    let city = city.trim();

    if city.is_empty() {
        println!("City name cannot be empty.");
        return;
    }

    match api::search_location(city) {
        Ok(data) => {
            let result = serde_json::from_str::<GeocodingResponse>(&data).map(|mut response| {
                if let Some(locations) = &mut response.results {
                    locations.retain(models::Location::is_valid);
                }

                response
            });

            match result {
                Ok(response) => match response.results {
                    Some(locations) if !locations.is_empty() => {
                        for (index, location) in locations.iter().enumerate() {
                            println!("location number: {}:", index + 1);
                            println!("ID: {}", location.id);
                            println!("Name: {}", location.name);
                            println!("Latitude: {}", location.latitude);
                            println!("Longitude: {}", location.longitude);

                            match &location.country {
                                Some(country) => println!("Country: {}", country),
                                None => println!("Country: N/A"),
                            }

                            println!("--------------------");
                        }
                        println!("select location:");
                        let mut choice = String::new();
                        match io::stdin().read_line(&mut choice) {
                            Ok(_) => {}
                            Err(e) => {
                                eprintln!("Input error: {}", e);
                                return;
                            }
                        }

                        let choice = match choice.trim().parse::<usize>() {
                            Ok(number) => number,
                            Err(e) => {
                                eprintln!("Invalid number: {}", e);
                                return;
                            }
                        };

                        if choice == 0 || choice > locations.len() {
                            println!("Invalid choice. Please select a valid location number.");
                            return;
                        }

                        let selected = &locations[choice - 1];

                        println!("Selected Location: {}", selected.name);
                        println!("Latitude: {}", selected.latitude);
                        println!("Longitude: {}", selected.longitude);

                        match api::fetch_weather(selected.latitude, selected.longitude) {
                            Ok(data) => {
                                let result = serde_json::from_str::<WeatherResponse>(&data)
                                    .map_err(|e| format!("JSON error: {}", e))
                                    .and_then(|response| {
                                        response.validate()?;
                                        Ok(response)
                                    });

                                match result {
                                    Ok(response) => {
                                        println!("Temperature: {}°C", response.current.temperature);

                                        match response.current.humidity {
                                            Some(value) => println!("Humidity: {}%", value),
                                            None => println!("Humidity: Not available"),
                                        }

                                        match response.current.apparent_temperature {
                                            Some(value) => println!("Feels like: {}°C", value),
                                            None => println!("Feels like: Not available"),
                                        }

                                        match response.current.wind_speed {
                                            Some(value) => println!("Wind speed: {} km/h", value),
                                            None => println!("Wind speed: Not available"),
                                        }

                                        match response.current.weather_code {
                                            Some(code) => {
                                                println!(
                                                    "Weather: {}",
                                                    weather::weather_description(code)
                                                );
                                            }
                                            None => println!("Weather: Not available"),
                                        }

                                        println!("Local time: {}", response.current.time);
                                        println!("\n----- 7 DAY FORECAST -----");

                                        let daily = &response.daily;

                                        for (index, date) in daily.time.iter().enumerate() {
                                            println!("Date: {}", date);

                                            match daily.temperature_max.get(index) {
                                                Some(Some(value)) => {
                                                    println!("Max temperature: {}°C", value)
                                                }
                                                _ => println!("Max temperature: Not available"),
                                            }

                                            match daily.temperature_min.get(index) {
                                                Some(Some(value)) => {
                                                    println!("Min temperature: {}°C", value)
                                                }
                                                _ => println!("Min temperature: Not available"),
                                            }

                                            match daily.weather_code.get(index) {
                                                Some(Some(code)) => {
                                                    println!(
                                                        "Weather: {}",
                                                        weather::weather_description(*code)
                                                    );
                                                }
                                                _ => println!("Weather: Not available"),
                                            }

                                            println!("--------------------------");
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("Weather JSON error: {}", e);
                                    }
                                }
                            }
                            Err(e) => {
                                eprintln!("Weather API error: {}", e);
                            }
                        }
                        match api::fetch_air_quality(selected.latitude, selected.longitude) {
                            Ok(data) => {
                                let result = serde_json::from_str::<AirQualityResponse>(&data)
                                    .map_err(|e| format!("JSON error: {}", e))
                                    .and_then(|response| {
                                        response.validate()?;
                                        Ok(response)
                                    });

                                match result {
                                    Ok(response) => {
                                        println!("\n----- AIR QUALITY -----");

                                        match response.current.european_aqi {
                                            Some(value) => {
                                                println!("European AQI: {}", value);
                                                println!(
                                                    "Air quality: {}",
                                                    weather::air_quality_description(value)
                                                );
                                            }
                                            None => println!("AQI: Not available"),
                                        }
                                        match response.current.pm2_5 {
                                            Some(value) => println!("PM2.5: {} µg/m³", value),
                                            None => println!("PM2.5: Not available"),
                                        }

                                        match response.current.pm10 {
                                            Some(value) => println!("PM10: {} µg/m³", value),
                                            None => println!("PM10: Not available"),
                                        }

                                        println!("Local time: {}", response.current.time);
                                    }
                                    Err(e) => {
                                        eprintln!("Air quality JSON error: {}", e);
                                    }
                                }
                            }
                            Err(e) => {
                                eprintln!("Air quality API error: {}", e);
                            }
                        }
                    }
                    Some(_) | None => {
                        println!("No locations found.");
                    }
                },
                Err(e) => {
                    eprintln!("Failed to parse JSON: {}", e);
                }
            }
        }
        Err(e) => {
            eprintln!("API error: {}", e);
        }
    }
}

fn main() {
    if std::env::args().any(|arg| arg == "--cli") {
        run_cli();
    } else {
        match gui::run() {
            Ok(()) => {}
            Err(e) => {
                eprintln!("GUI error: {}", e);
            }
        }
    }
}
