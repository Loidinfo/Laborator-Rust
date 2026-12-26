use eframe::egui;
#[derive(Default)]
struct WeatherApp {
    city: String,
    message: String,
}

impl eframe::App for WeatherApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Weather Dashboard");

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.label("City:");

                let response = ui.text_edit_singleline(&mut self.city);

                let enter_pressed =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if ui.button("Search").clicked() || enter_pressed {
                    if self.city.trim().is_empty() {
                        self.message = String::from("Please enter a city name.");
                    } else {
                        self.message = format!("Searching for: {}", self.city.trim());
                    }
                }
            });

            ui.separator();

            ui.label(&self.message);

            ui.add_space(15.0);

            ui.group(|ui| {
                ui.heading("Current Weather");

                ui.label("Temperature: -- °C");
                ui.label("Humidity: -- %");
                ui.label("Feels like: -- °C");
                ui.label("Wind speed: -- km/h");
                ui.label("Weather: Not available");
                ui.label("Local time: --");
            });

            ui.add_space(15.0);

            ui.group(|ui| {
                ui.heading("7 Day Forecast");

                for day in 1..=7 {
                    ui.label(format!("Day {}: Not available", day));
                }
            });

            ui.add_space(15.0);

            ui.group(|ui| {
                ui.heading("Air Quality");

                ui.label("European AQI: --");
                ui.label("Air quality: Not available");
                ui.label("PM2.5: -- µg/m³");
                ui.label("PM10: -- µg/m³");
            });
        });
    }
}
pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Weather Dashboard",
        options,
        Box::new(|_cc| Ok(Box::new(WeatherApp::default()))),
    )
}
