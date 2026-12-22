//! Номер версии: выбор по последствиям изменения (урок 19.1).

#[derive(Debug, PartialEq)]
pub enum VersionError {
    BadNumber,
}

/// Новая версия: ломающее — мажор, дополнение — минор, исправление — патч.
pub fn next_version(current: &str, breaking: bool, features: bool) -> Result<String, VersionError> {
    let parts: Vec<u32> = current
        .split('.')
        .map(|chunk| chunk.parse::<u32>().map_err(|_| VersionError::BadNumber))
        .collect::<Result<Vec<u32>, VersionError>>()?;
    if parts.len() != 3 {
        return Err(VersionError::BadNumber);
    }
    if breaking {
        Ok(format!("{}.0.0", parts[0] + 1))
    } else if features {
        Ok(format!("{}.{}.0", parts[0], parts[1] + 1))
    } else {
        Ok(format!("{}.{}.{}", parts[0], parts[1], parts[2] + 1))
    }
}

/// Тег релиза: `v` и номер версии.
pub fn tag_for(version: &str) -> String {
    format!("v{version}")
}
