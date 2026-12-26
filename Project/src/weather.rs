pub fn weather_description(code: u8) -> &'static str {
    match code {
        0 => "Clear sky",
        1 => "Mostly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51 | 53 | 55 => "Drizzle",
        56 | 57 => "Freezing drizzle",
        61 => "Light rain",
        63 => "Moderate rain",
        65 => "Heavy rain",
        66 | 67 => "Freezing rain",
        71 => "Light snowfall",
        73 => "Moderate snowfall",
        75 => "Heavy snowfall",
        77 => "Snow grains",
        80..=82 => "Rain showers",
        85 | 86 => "Snow showers",
        95 | 97 => "Thunderstorm",
        96 | 99 => "Thunderstorm with hail",
        _ => "Unknown weather condition",
    }
}

pub fn air_quality_description(aqi: u32) -> &'static str {
    match aqi {
        0..=20 => "Good",
        21..=40 => "Fair",
        41..=60 => "Moderate",
        61..=80 => "Poor",
        81..=100 => "Very poor",
        _ => "Extremely poor",
    }
}

pub fn air_quality_color(aqi: u32) -> eframe::egui::Color32 {
    use eframe::egui::Color32;

    match aqi {
        0..=20 => Color32::from_rgb(80, 200, 120),
        21..=40 => Color32::from_rgb(163, 217, 119),
        41..=60 => Color32::from_rgb(234, 204, 81),
        61..=80 => Color32::from_rgb(255, 170, 100),
        81..=100 => Color32::from_rgb(239, 100, 100),
        _ => Color32::from_rgb(176, 132, 232),
    }
}
