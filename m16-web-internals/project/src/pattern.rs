//! Шаблоны путей и параметры.

/// Параметры пути: пары «имя, значение» из кусков с двоеточием.
pub type Params = Vec<(String, String)>;

/// Шаблон и путь совпадают по кускам; кусок с двоеточием — любой.
pub fn matches(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    pattern.len() == path.len()
        && pattern
            .iter()
            .zip(&path)
            .all(|(part, real)| part.starts_with(':') || part == real)
}

/// Параметры пути: куски шаблона с двоеточием собирают пары «имя, значение».
pub fn extract_params(pattern: &str, path: &str) -> Option<Params> {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    if pattern.len() != path.len() {
        return None;
    }
    let mut params = Vec::new();
    for (part, real) in pattern.iter().zip(&path) {
        if let Some(name) = part.strip_prefix(':') {
            params.push((String::from(*name), String::from(*real)));
        } else if part != real {
            return None;
        }
    }
    Some(params)
}
