//! Чистая логика конвертации: без сети и DOM (урок 17.8).

#[derive(Debug, PartialEq)]
pub enum Unit {
    Celsius,
    Fahrenheit,
    Kilometer,
    Mile,
}

#[derive(Debug, PartialEq)]
pub enum ConvertError {
    UnknownUnit { name: String },
    IncompatibleUnits,
}

fn parse_unit(name: &str) -> Result<Unit, ConvertError> {
    match name {
        "celsius" => Ok(Unit::Celsius),
        "fahrenheit" => Ok(Unit::Fahrenheit),
        "km" => Ok(Unit::Kilometer),
        "mile" => Ok(Unit::Mile),
        _ => Err(ConvertError::UnknownUnit {
            name: String::from(name),
        }),
    }
}

/// Конвертация внутри одной системы единиц; разные семьи — ошибка.
pub fn convert(value: f64, from: &str, to: &str) -> Result<f64, ConvertError> {
    let from = parse_unit(from)?;
    let to = parse_unit(to)?;
    match (from, to) {
        (Unit::Celsius, Unit::Fahrenheit) => Ok(value * 1.8 + 32.0),
        (Unit::Fahrenheit, Unit::Celsius) => Ok((value - 32.0) / 1.8),
        (Unit::Kilometer, Unit::Mile) => Ok(value * 0.621_371),
        (Unit::Mile, Unit::Kilometer) => Ok(value / 0.621_371),
        _ => Err(ConvertError::IncompatibleUnits),
    }
}

/// Текст ошибки для пользователя — как `#[error("..")]` (урок 20.6).
pub fn error_text(error: &ConvertError) -> String {
    match error {
        ConvertError::UnknownUnit { name } => {
            format!("неизвестная единица: {name}")
        }
        ConvertError::IncompatibleUnits => String::from("единицы из разных систем"),
    }
}

#[cfg(test)]
#[path = "../tests/units_tests.rs"]
mod tests;
