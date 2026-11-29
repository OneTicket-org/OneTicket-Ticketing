use axum::http::HeaderValue;

pub struct Config {
    pub port: u16,
    /// The exact origins whose pages may call this service, with credentials.
    pub cors_origins: Vec<HeaderValue>,
}

impl Config {
    pub fn from_env() -> Result<Config, String> {
        let port = match std::env::var("TICKETING_PORT") {
            Ok(raw) => raw
                .parse::<u16>()
                .map_err(|_| format!("TICKETING_PORT is not a valid port: {raw:?}"))?,
            Err(_) => 8085,
        };
        let raw = std::env::var("TICKETING_CORS_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:5173".to_string());
        let mut cors_origins = Vec::new();
        for origin in raw.split(',').map(str::trim).filter(|o| !o.is_empty()) {
            if origin == "*" {
                return Err("TICKETING_CORS_ORIGINS cannot be * with credentials".to_string());
            }
            let value = origin
                .parse::<HeaderValue>()
                .map_err(|_| format!("TICKETING_CORS_ORIGINS has an invalid origin: {origin:?}"))?;
            cors_origins.push(value);
        }
        if cors_origins.is_empty() {
            return Err("TICKETING_CORS_ORIGINS is empty".to_string());
        }
        Ok(Config { port, cors_origins })
    }
}
