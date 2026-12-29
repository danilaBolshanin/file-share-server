use std::fmt;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub cors_origin: String,
    pub runtime: RuntimeConfig,
}

#[derive(Clone)]
pub struct RuntimeConfig {
    pub jwt_secret: String,
    pub jwt_maxage: i64,
}

impl fmt::Debug for RuntimeConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RuntimeConfig")
            .field("jwt_secret", &"<redacted>")
            .field("jwt_maxage", &self.jwt_maxage)
            .finish()
    }
}

impl Config {
    pub fn init() -> Result<Self, String> {
        let database_url =
            std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL must be set".to_string())?;
        let jwt_secret = std::env::var("JWT_SECRET_KEY")
            .map_err(|_| "JWT_SECRET_KEY must be set".to_string())?;
        let jwt_maxage = std::env::var("JWT_MAXAGE")
            .map_err(|_| "JWT_MAXAGE must be set".to_string())?
            .parse::<i64>()
            .map_err(|e| format!("JWT_MAXAGE must be a valid integer: {e}"))?;
        let port = std::env::var("APP_PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .map_err(|e| format!("APP_PORT must be a valid port: {e}"))?;
        let cors_origin =
            std::env::var("CORS_ORIGIN").unwrap_or_else(|_| "http://localhost:3000".to_string());

        Ok(Self {
            database_url,
            port,
            cors_origin,
            runtime: RuntimeConfig {
                jwt_secret,
                jwt_maxage,
            },
        })
    }
}
