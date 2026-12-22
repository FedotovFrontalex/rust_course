//! Конфигурация из окружения: хост и порт с умолчаниями.

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    BadPort { value: String },
}

#[derive(Debug, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

impl Config {
    /// Конфигурация из пар «ключ-значение» — как переменные окружения.
    pub fn from_pairs(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let mut host = String::from("127.0.0.1");
        let mut port = 8080;
        for (key, value) in pairs {
            match *key {
                "HOST" => host = String::from(*value),
                "PORT" => {
                    let parsed = value
                        .parse::<u16>()
                        .map_err(|_| ConfigError::BadPort {
                            value: String::from(*value),
                        })?;
                    port = parsed;
                }
                _ => {}
            }
        }
        Ok(Config { host, port })
    }

    /// Адрес для привязки слушателя.
    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
