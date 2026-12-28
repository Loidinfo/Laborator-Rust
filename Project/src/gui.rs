use crate::api;
use crate::favorite;
use crate::models::{AirQualityResponse, GeocodingResponse, Location, WeatherResponse};
use crate::weather;

use eframe::egui;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

// Application theme

fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();

    visuals.panel_fill = egui::Color32::from_rgb(23, 35, 51);
    visuals.window_fill = egui::Color32::from_rgb(23, 35, 51);

    visuals.extreme_bg_color = egui::Color32::from_rgb(30, 45, 65);

    visuals.faint_bg_color = egui::Color32::from_rgb(38, 62, 89);

    visuals.override_text_color = Some(egui::Color32::from_rgb(235, 240, 250));

    visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(48, 75, 107);

    visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(59, 100, 150);

    visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(37, 99, 235);

    visuals.selection.bg_fill = egui::Color32::from_rgb(37, 99, 235);

    visuals.selection.stroke.color = egui::Color32::WHITE;

    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals(visuals);
}

// Application structure

#[derive(Default)]
struct WeatherApp {
    city: String,
    message: String,

    locations: Vec<Location>,
    search_receiver: Option<mpsc::Receiver<Result<GeocodingResponse, String>>>,
    selected_location: Option<usize>,

    weather_data: Option<WeatherResponse>,
    weather_receiver: Option<mpsc::Receiver<Result<WeatherResponse, String>>>,

    air_quality_data: Option<AirQualityResponse>,
    air_quality_receiver: Option<mpsc::Receiver<Result<AirQualityResponse, String>>>,
    air_quality_message: String,

    favorites: Vec<Location>,
    favorites_message: String,
    favorites_load_failed: bool,
}

// Weather icons

fn weather_icon(ui: &mut egui::Ui, code: Option<u8>, size: f32) {
    let (response, painter) = ui.allocate_painter(egui::vec2(size, size), egui::Sense::hover());

    let point = |x: f32, y: f32| {
        egui::pos2(
            response.rect.left() + x * size,
            response.rect.top() + y * size,
        )
    };

    let yellow = egui::Color32::from_rgb(255, 210, 70);
    let cloud_color = egui::Color32::from_rgb(170, 185, 205);
    let rain_color = egui::Color32::from_rgb(100, 180, 255);
    let snow_color = egui::Color32::from_rgb(220, 240, 255);

    let draw_sun = |x: f32, y: f32, radius: f32| {
        painter.circle_filled(point(x, y), radius * size, yellow);

        for i in 0..8 {
            let angle = i as f32 * std::f32::consts::TAU / 8.0;

            let start = radius * 1.3;
            let end = radius * 1.8;

            painter.line_segment(
                [
                    point(x + angle.cos() * start, y + angle.sin() * start),
                    point(x + angle.cos() * end, y + angle.sin() * end),
                ],
                egui::Stroke::new(2.0, yellow),
            );
        }
    };

    let draw_cloud = || {
        painter.circle_filled(point(0.29, 0.48), size * 0.16, cloud_color);

        painter.circle_filled(point(0.48, 0.35), size * 0.23, cloud_color);

        painter.circle_filled(point(0.72, 0.47), size * 0.18, cloud_color);

        painter.line_segment(
            [point(0.27, 0.53), point(0.73, 0.53)],
            egui::Stroke::new(size * 0.18, cloud_color),
        );
    };

    let draw_rain = || {
        for x in [0.30, 0.50, 0.70] {
            painter.line_segment(
                [point(x, 0.72), point(x - 0.06, 0.88)],
                egui::Stroke::new(2.5, rain_color),
            );
        }
    };

    let draw_snow = || {
        for x in [0.30, 0.50, 0.70] {
            painter.line_segment(
                [point(x - 0.05, 0.78), point(x + 0.05, 0.78)],
                egui::Stroke::new(2.0, snow_color),
            );

            painter.line_segment(
                [point(x, 0.73), point(x, 0.83)],
                egui::Stroke::new(2.0, snow_color),
            );

            painter.line_segment(
                [point(x - 0.04, 0.74), point(x + 0.04, 0.82)],
                egui::Stroke::new(2.0, snow_color),
            );
        }
    };

    match code {
        Some(0) => {
            draw_sun(0.5, 0.5, 0.23);
        }

        Some(1 | 2) => {
            draw_sun(0.28, 0.25, 0.14);
            draw_cloud();
        }

        Some(3) => {
            draw_cloud();
        }

        Some(45 | 48) => {
            draw_cloud();

            for y in [0.70, 0.80, 0.90] {
                painter.line_segment(
                    [point(0.15, y), point(0.85, y)],
                    egui::Stroke::new(2.5, cloud_color),
                );
            }
        }

        Some(51 | 53 | 55 | 56 | 57 | 61 | 63 | 65 | 66 | 67 | 80..=82) => {
            draw_cloud();
            draw_rain();
        }

        Some(71 | 73 | 75 | 77 | 85 | 86) => {
            draw_cloud();
            draw_snow();
        }

        Some(95 | 96 | 97 | 99) => {
            draw_cloud();

            painter.line_segment(
                [point(0.53, 0.62), point(0.40, 0.77)],
                egui::Stroke::new(3.5, yellow),
            );

            painter.line_segment(
                [point(0.40, 0.77), point(0.58, 0.77)],
                egui::Stroke::new(3.5, yellow),
            );

            painter.line_segment(
                [point(0.58, 0.77), point(0.44, 0.94)],
                egui::Stroke::new(3.5, yellow),
            );
        }

        _ => {
            painter.text(
                response.rect.center(),
                egui::Align2::CENTER_CENTER,
                "?",
                egui::FontId::proportional(size * 0.6),
                cloud_color,
            );
        }
    }
}

impl WeatherApp {
    // Constructor

    fn new() -> Self {
        match favorite::load() {
            Ok(locations) => Self {
                favorites: locations,
                ..Self::default()
            },

            Err(e) => Self {
                favorites_message: format!("Loading failed: {}", e),
                favorites_load_failed: true,
                ..Self::default()
            },
        }
    }

    // Loading status

    fn is_loading(&self) -> bool {
        self.search_receiver.is_some()
            || self.weather_receiver.is_some()
            || self.air_quality_receiver.is_some()
    }

    // Search locations

    fn start_search(&mut self) {
        if self.is_loading() {
            return;
        }

        let city = self.city.trim().to_string();

        if city.is_empty() {
            self.message = String::from("Please enter a city name.");
            return;
        }

        self.locations.clear();
        self.selected_location = None;

        self.weather_data = None;
        self.air_quality_data = None;
        self.air_quality_message.clear();

        self.message = format!("Searching for: {}", city);

        let (sender, receiver) = mpsc::channel();

        let result = thread::Builder::new().spawn(move || {
            let result = match api::search_location(&city) {
                Ok(data) => serde_json::from_str::<GeocodingResponse>(&data)
                    .map_err(|e| format!("JSON error: {}", e)),

                Err(e) => Err(api::error_message("Geocoding API", &e)),
            };

            if let Err(e) = sender.send(result) {
                eprintln!("Channel error: {}", e);
            }
        });

        match result {
            Ok(_) => {
                self.search_receiver = Some(receiver);
            }

            Err(e) => {
                self.message = format!("Thread error: {}", e);
            }
        }
    }

    fn receive_locations(&mut self) {
        if let Some(receiver) = &self.search_receiver {
            match receiver.try_recv() {
                Ok(Ok(response)) => {
                    match response.results {
                        Some(mut locations) => {
                            locations.retain(Location::is_valid);
                            self.locations = locations;
                        }

                        None => self.locations.clear(),
                    }

                    if self.locations.is_empty() {
                        self.message = String::from("No locations found.");
                    } else {
                        self.message = format!("Found {} locations.", self.locations.len());
                    }

                    self.search_receiver = None;
                }

                Ok(Err(e)) => {
                    self.message = e;
                    self.search_receiver = None;
                }

                Err(mpsc::TryRecvError::Empty) => {}

                Err(mpsc::TryRecvError::Disconnected) => {
                    self.message = String::from("Connection to worker lost.");

                    self.search_receiver = None;
                }
            }
        }
    }

    // Weather data

    fn start_weather(&mut self, latitude: f64, longitude: f64) {
        if self.weather_receiver.is_some() {
            return;
        }

        self.weather_data = None;
        self.message = String::from("Loading weather data...");

        let (sender, receiver) = mpsc::channel();

        let result = thread::Builder::new().spawn(move || {
            let result = match api::fetch_weather(latitude, longitude) {
                Ok(data) => serde_json::from_str::<WeatherResponse>(&data)
                    .map_err(|e| format!("JSON error: {}", e))
                    .and_then(|response| {
                        response.validate()?;
                        Ok(response)
                    }),

                Err(e) => Err(api::error_message("Weather API", &e)),
            };

            if let Err(e) = sender.send(result) {
                eprintln!("Channel error: {}", e);
            }
        });

        match result {
            Ok(_) => {
                self.weather_receiver = Some(receiver);
            }

            Err(e) => {
                self.message = format!("Thread error: {}", e);
            }
        }
    }

    fn receive_weather(&mut self) {
        if let Some(receiver) = &self.weather_receiver {
            match receiver.try_recv() {
                Ok(Ok(response)) => {
                    self.weather_data = Some(response);
                    self.message = String::from("Weather data loaded.");
                    self.weather_receiver = None;
                }

                Ok(Err(e)) => {
                    self.message = e;
                    self.weather_receiver = None;
                }

                Err(mpsc::TryRecvError::Empty) => {}

                Err(mpsc::TryRecvError::Disconnected) => {
                    self.message = String::from("Connection to worker lost.");

                    self.weather_receiver = None;
                }
            }
        }
    }

    // Air quality data

    fn start_air_quality(&mut self, latitude: f64, longitude: f64) {
        if self.air_quality_receiver.is_some() {
            return;
        }

        self.air_quality_data = None;

        self.air_quality_message = String::from("Loading air quality data...");

        let (sender, receiver) = mpsc::channel();

        let result = thread::Builder::new().spawn(move || {
            let result = match api::fetch_air_quality(latitude, longitude) {
                Ok(data) => serde_json::from_str::<AirQualityResponse>(&data)
                    .map_err(|e| format!("JSON error: {}", e))
                    .and_then(|response| {
                        response.validate()?;
                        Ok(response)
                    }),

                Err(e) => Err(api::error_message("Air Quality API", &e)),
            };

            if let Err(e) = sender.send(result) {
                eprintln!("Channel error: {}", e);
            }
        });

        match result {
            Ok(_) => {
                self.air_quality_receiver = Some(receiver);
            }

            Err(e) => {
                self.air_quality_message = format!("Thread error: {}", e);
            }
        }
    }

    fn receive_air_quality(&mut self) {
        if let Some(receiver) = &self.air_quality_receiver {
            match receiver.try_recv() {
                Ok(Ok(response)) => {
                    self.air_quality_data = Some(response);

                    self.air_quality_message = String::from("Air quality data loaded.");

                    self.air_quality_receiver = None;
                }

                Ok(Err(e)) => {
                    self.air_quality_message = e;
                    self.air_quality_receiver = None;
                }

                Err(mpsc::TryRecvError::Empty) => {}

                Err(mpsc::TryRecvError::Disconnected) => {
                    self.air_quality_message = String::from("Connection to worker lost.");

                    self.air_quality_receiver = None;
                }
            }
        }
    }

    // Save favorites

    fn save_favorites(&mut self, updated: Vec<Location>, message: String) {
        match favorite::save(&updated) {
            Ok(()) => {
                self.favorites = updated;
                self.favorites_message = message;
            }

            Err(e) => {
                self.favorites_message = format!("Saving failed: {}", e);
            }
        }
    }

    // Add favorite

    fn add_favorite(&mut self) {
        if self.favorites_load_failed {
            self.favorites_message =
                String::from("Fix the favorites JSON file and restart the application.");

            return;
        }

        let selected = self
            .selected_location
            .and_then(|index| self.locations.get(index));

        match selected {
            Some(location) => {
                if self
                    .favorites
                    .iter()
                    .any(|favorite| favorite.id == location.id)
                {
                    self.favorites_message = String::from("Location is already in favorites.");
                } else {
                    let mut updated = self.favorites.clone();

                    updated.push(location.clone());

                    let message = format!("{} added to favorites.", location.name);

                    self.save_favorites(updated, message);
                }
            }

            None => {
                self.favorites_message = String::from("Please select a location first.");
            }
        }
    }

    // Remove favorite

    fn remove_favorite(&mut self, id: u32) {
        if self.favorites_load_failed {
            self.favorites_message =
                String::from("Fix the favorites JSON file and restart the application.");

            return;
        }

        if let Some(index) = self.favorites.iter().position(|location| location.id == id) {
            let mut updated = self.favorites.clone();

            let removed = updated.remove(index);

            let message = format!("{} removed from favorites.", removed.name);

            self.save_favorites(updated, message);
        } else {
            self.favorites_message = String::from("Location not found in favorites.");
        }
    }

    // Open favorite

    fn open_favorite(&mut self, id: u32) {
        if self.is_loading() {
            self.favorites_message = String::from("Please wait until loading finishes.");

            return;
        }

        let selected = self
            .favorites
            .iter()
            .find(|location| location.id == id)
            .cloned();

        match selected {
            Some(location) => {
                let latitude = location.latitude;
                let longitude = location.longitude;

                self.city = location.name.clone();

                self.favorites_message = format!("Opened favorite: {}", location.name);

                self.locations.clear();
                self.locations.push(location);

                self.selected_location = Some(0);

                self.start_weather(latitude, longitude);
                self.start_air_quality(latitude, longitude);
            }

            None => {
                self.favorites_message = String::from("Favorite location not found.");
            }
        }
    }

    // Search bar

    fn show_search_bar(&mut self, ui: &mut egui::Ui) {
        let loading = self.is_loading();

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("City:").size(16.0).strong());

            let response = ui.add_enabled(!loading, egui::TextEdit::singleline(&mut self.city));

            let enter_pressed =
                response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

            let search_clicked = ui
                .add_enabled(
                    !loading,
                    egui::Button::new(
                        egui::RichText::new("Search")
                            .size(16.0)
                            .strong()
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(37, 99, 235))
                    .corner_radius(8),
                )
                .clicked();

            if !loading && (search_clicked || enter_pressed) {
                self.start_search();
            }

            if self.is_loading() {
                ui.spinner();
                ui.label("Loading...");
            }
        });

        ui.separator();
        ui.label(&self.message);
    }

    // Search results

    fn show_search_results(&mut self, ui: &mut egui::Ui) {
        if self.locations.is_empty() {
            return;
        }

        ui.heading("Search results");

        let loading = self.is_loading();
        let mut selected_coordinates = None;

        for (index, location) in self.locations.iter().enumerate() {
            let country = match &location.country {
                Some(value) => value.as_str(),
                None => "N/A",
            };

            let text = format!(
                "{}, {} ({}, {})",
                location.name, country, location.latitude, location.longitude
            );

            if ui
                .add_enabled(
                    !loading,
                    egui::Button::selectable(self.selected_location == Some(index), text),
                )
                .clicked()
            {
                self.selected_location = Some(index);

                selected_coordinates = Some((location.latitude, location.longitude));
            }
        }

        if let Some((latitude, longitude)) = selected_coordinates {
            self.start_weather(latitude, longitude);
            self.start_air_quality(latitude, longitude);
        }

        ui.separator();
    }

    // Current weather panel

    fn show_current_weather(&self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgb(38, 62, 89))
            .corner_radius(12)
            .show(ui, |ui| {
                ui.set_width(320.0);

                ui.vertical(|ui| {
                    ui.set_min_height(250.0);

                    ui.heading(egui::RichText::new("Current Weather").size(24.0).strong());

                    if let Some(location) = self
                        .selected_location
                        .and_then(|index| self.locations.get(index))
                    {
                        ui.label(egui::RichText::new(&location.name).size(26.0).strong());
                    }

                    ui.add_space(8.0);

                    match &self.weather_data {
                        Some(data) => {
                            let current = &data.current;

                            ui.horizontal(|ui| {
                                weather_icon(ui, current.weather_code, 70.0);

                                ui.label(
                                    egui::RichText::new(format!("{:.1} °C", current.temperature))
                                        .size(48.0)
                                        .strong()
                                        .color(egui::Color32::from_rgb(128, 196, 255)),
                                );
                            });

                            match current.weather_code {
                                Some(code) => {
                                    ui.label(
                                        egui::RichText::new(weather::weather_description(code))
                                            .size(20.0)
                                            .strong(),
                                    );
                                }

                                None => {
                                    ui.label("Weather: Not available");
                                }
                            }

                            ui.separator();

                            match current.humidity {
                                Some(value) => {
                                    ui.label(format!("Humidity: {} %", value));
                                }

                                None => {
                                    ui.label("Humidity: Not available");
                                }
                            }

                            match current.apparent_temperature {
                                Some(value) => {
                                    ui.label(format!("Feels like: {} °C", value));
                                }

                                None => {
                                    ui.label("Feels like: Not available");
                                }
                            }

                            match current.wind_speed {
                                Some(value) => {
                                    ui.label(format!("Wind speed: {} km/h", value));
                                }

                                None => {
                                    ui.label("Wind speed: Not available");
                                }
                            }

                            ui.label(format!("Local time: {}", current.time));
                        }

                        None => {
                            ui.label("Temperature: -- °C");
                            ui.label("Humidity: -- %");
                            ui.label("Feels like: -- °C");
                            ui.label("Wind speed: -- km/h");
                            ui.label("Weather: Not available");
                            ui.label("Local time: --");
                        }
                    }
                });
            });
    }

    // Air quality panel

    fn show_air_quality(&self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgb(35, 63, 64))
            .corner_radius(12)
            .show(ui, |ui| {
                ui.set_width(320.0);

                ui.vertical(|ui| {
                    ui.set_min_height(250.0);

                    ui.heading(egui::RichText::new("Air Quality").size(24.0).strong());

                    if !self.air_quality_message.is_empty() {
                        ui.label(&self.air_quality_message);
                    }

                    ui.add_space(8.0);

                    match &self.air_quality_data {
                        Some(data) => {
                            let current = &data.current;

                            match current.european_aqi {
                                Some(value) => {
                                    let color = weather::air_quality_color(value);

                                    ui.label("European AQI");

                                    ui.label(
                                        egui::RichText::new(value.to_string())
                                            .size(48.0)
                                            .strong()
                                            .color(color),
                                    );

                                    ui.label(
                                        egui::RichText::new(weather::air_quality_description(
                                            value,
                                        ))
                                        .size(22.0)
                                        .strong()
                                        .color(color),
                                    );
                                }

                                None => {
                                    ui.label("European AQI: Not available");
                                    ui.label("Air quality: Not available");
                                }
                            }

                            ui.separator();

                            match current.pm2_5 {
                                Some(value) => {
                                    ui.label(format!("PM2.5: {} µg/m³", value));
                                }

                                None => {
                                    ui.label("PM2.5: Not available");
                                }
                            }

                            match current.pm10 {
                                Some(value) => {
                                    ui.label(format!("PM10: {} µg/m³", value));
                                }

                                None => {
                                    ui.label("PM10: Not available");
                                }
                            }

                            ui.label(format!("Local time: {}", current.time));
                        }

                        None => {
                            ui.label("European AQI: --");
                            ui.label("Air quality: Not available");
                            ui.label("PM2.5: -- µg/m³");
                            ui.label("PM10: -- µg/m³");
                            ui.label("Local time: --");
                        }
                    }
                });
            });
    }

    // Favorites panel

    fn show_favorites(&mut self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgb(48, 61, 85))
            .corner_radius(12)
            .show(ui, |ui| {
                ui.set_width(320.0);

                ui.vertical(|ui| {
                    ui.set_min_height(250.0);

                    ui.heading(egui::RichText::new("Favorites").size(24.0).strong());

                    ui.add_space(10.0);

                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("★ Add favorite")
                                    .color(egui::Color32::from_rgb(255, 230, 120))
                                    .strong(),
                            )
                            .fill(egui::Color32::from_rgb(65, 85, 120))
                            .corner_radius(8),
                        )
                        .clicked()
                    {
                        self.add_favorite();
                    }

                    ui.label(&self.favorites_message);
                    ui.separator();

                    let mut remove_id = None;
                    let mut open_id = None;
                    let loading = self.is_loading();

                    egui::ScrollArea::vertical()
                        .id_salt("favorites_list")
                        .max_height(160.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if self.favorites.is_empty() {
                                ui.label("No favorite locations.");
                            } else {
                                for location in &self.favorites {
                                    let country = match &location.country {
                                        Some(value) => value.as_str(),
                                        None => "N/A",
                                    };

                                    ui.push_id(location.id, |ui| {
                                        ui.horizontal(|ui| {
                                            let text = egui::RichText::new(format!(
                                                "★ {}, {}",
                                                location.name, country
                                            ))
                                            .size(15.0)
                                            .color(egui::Color32::from_rgb(255, 210, 70));

                                            let response = ui
                                                .add_enabled_ui(!loading, |ui| {
                                                    ui.add_sized(
                                                        [210.0, 28.0],
                                                        egui::Button::new(text)
                                                            .truncate()
                                                            .fill(egui::Color32::from_rgb(
                                                                55, 73, 105,
                                                            ))
                                                            .corner_radius(6),
                                                    )
                                                })
                                                .inner;

                                            let response = response.on_hover_text(format!(
                                                "{}, {}\nLatitude: {}\nLongitude: {}",
                                                location.name,
                                                country,
                                                location.latitude,
                                                location.longitude
                                            ));

                                            if response.clicked() {
                                                open_id = Some(location.id);
                                            }

                                            if ui
                                                .add_sized(
                                                    [65.0, 28.0],
                                                    egui::Button::new("Remove")
                                                        .fill(egui::Color32::from_rgb(135, 55, 65))
                                                        .corner_radius(6),
                                                )
                                                .clicked()
                                            {
                                                remove_id = Some(location.id);
                                            }
                                        });
                                    });
                                }
                            }
                        });

                    if let Some(id) = open_id {
                        self.open_favorite(id);
                    }

                    if let Some(id) = remove_id {
                        self.remove_favorite(id);
                    }

                    ui.separator();

                    ui.label(format!("Favorite locations: {}", self.favorites.len()));
                });
            });
    }

    // Seven-day forecast panel

    fn show_forecast(&self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgb(31, 48, 69))
            .corner_radius(12)
            .show(ui, |ui| {
                ui.heading(egui::RichText::new("7 Day Forecast").size(24.0).strong());

                ui.add_space(10.0);

                match &self.weather_data {
                    Some(data) => {
                        let daily = &data.daily;

                        ui.horizontal_wrapped(|ui| {
                            for (index, date) in daily.time.iter().enumerate() {
                                egui::Frame::group(ui.style())
                                    .fill(egui::Color32::from_rgb(48, 75, 107))
                                    .corner_radius(10)
                                    .show(ui, |ui| {
                                        ui.set_width(150.0);

                                        ui.vertical_centered(|ui| {
                                            ui.label(egui::RichText::new(date).size(18.0).strong());

                                            ui.add_space(5.0);

                                            let code = match daily.weather_code.get(index) {
                                                Some(Some(value)) => Some(*value),
                                                _ => None,
                                            };

                                            weather_icon(ui, code, 55.0);

                                            match daily.temperature_max.get(index) {
                                                Some(Some(value)) => {
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "Max: {:.1} °C",
                                                            value
                                                        ))
                                                        .size(22.0)
                                                        .color(egui::Color32::from_rgb(
                                                            255, 186, 130,
                                                        )),
                                                    );
                                                }

                                                _ => {
                                                    ui.label("Max: N/A");
                                                }
                                            }

                                            match daily.temperature_min.get(index) {
                                                Some(Some(value)) => {
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "Min: {:.1} °C",
                                                            value
                                                        ))
                                                        .size(18.0)
                                                        .color(egui::Color32::from_rgb(
                                                            128, 196, 255,
                                                        )),
                                                    );
                                                }

                                                _ => {
                                                    ui.label("Min: N/A");
                                                }
                                            }

                                            ui.add_space(5.0);

                                            match code {
                                                Some(value) => {
                                                    ui.label(weather::weather_description(value));
                                                }

                                                None => {
                                                    ui.label("Weather: N/A");
                                                }
                                            }
                                        });
                                    });
                            }
                        });
                    }

                    None => {
                        ui.label("Select a location to view the forecast.");
                    }
                }
            });
    }
}

// Graphical user interface

impl eframe::App for WeatherApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.receive_locations();
        self.receive_weather();
        self.receive_air_quality();

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading(
                    egui::RichText::new("Weather Dashboard")
                        .size(32.0)
                        .strong()
                        .color(egui::Color32::from_rgb(128, 196, 255)),
                );

                ui.add_space(15.0);

                self.show_search_bar(ui);
                self.show_search_results(ui);

                ui.add_space(15.0);

                ui.horizontal_wrapped(|ui| {
                    self.show_current_weather(ui);

                    ui.add_space(15.0);

                    self.show_air_quality(ui);

                    ui.add_space(15.0);

                    self.show_favorites(ui);
                });

                ui.add_space(15.0);

                self.show_forecast(ui);

                ui.add_space(15.0);
            });
        });

        if self.is_loading() {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
    }
}

// Start the graphical application

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Weather Dashboard",
        options,
        Box::new(|cc| {
            apply_theme(&cc.egui_ctx);

            Ok(Box::new(WeatherApp::new()))
        }),
    )
}
