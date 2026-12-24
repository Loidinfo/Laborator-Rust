mod api;

fn main() {
    match api::fetch_weather() {
        Ok(data) => {
            println!("{}", data);
        }
        Err(e) => {
            eprintln!("API error: {}", e);
        }
    }
}
