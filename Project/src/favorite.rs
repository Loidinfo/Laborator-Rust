use crate::models::Location;
use std::fs;
use std::io::{ErrorKind, Write};

const FILE_PATH: &str = "favorites.json";
const TEMP_PATH: &str = "favorites.json.tmp";

pub fn save(locations: &[Location]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(locations)
        .map_err(|e| format!("Serialization error: {}", e))?;

    let mut file =
        fs::File::create(TEMP_PATH).map_err(|e| format!("Temporary file error: {}", e))?;

    file.write_all(json.as_bytes())
        .map_err(|e| format!("File writing error: {}", e))?;

    file.sync_all()
        .map_err(|e| format!("File synchronization error: {}", e))?;

    drop(file);

    fs::rename(TEMP_PATH, FILE_PATH).map_err(|e| format!("File replacement error: {}", e))?;

    Ok(())
}

pub fn load() -> Result<Vec<Location>, String> {
    match fs::read_to_string(FILE_PATH) {
        Ok(data) => {
            let locations = serde_json::from_str::<Vec<Location>>(&data)
                .map_err(|e| format!("Deserialization error: {}", e))?;

            if locations.iter().any(|location| !location.is_valid()) {
                return Err(String::from("Invalid location in favorites.json."));
            }

            Ok(locations)
        }

        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),

        Err(e) => Err(format!("File reading error: {}", e)),
    }
}
