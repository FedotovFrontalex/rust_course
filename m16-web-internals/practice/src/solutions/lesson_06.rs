//! Эталонные решения задач урока 16.6. «Собственный мини-фреймворк».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

use http::Method;
use hyper::StatusCode;

/// Задача 1. Совпадают ли шаблон и путь по кускам.
pub fn matches(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    pattern.len() == path.len()
        && pattern
            .iter()
            .zip(&path)
            .all(|(part, real)| part.starts_with(':') || part == real)
}

/// Задача 2. Параметры пути парами «имя, значение».
pub fn extract_params(pattern: &str, path: &str) -> Option<Vec<(String, String)>> {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    if pattern.len() != path.len() {
        return None;
    }
    let mut params = Vec::new();
    for (part, real) in pattern.iter().zip(&path) {
        if let Some(name) = part.strip_prefix(':') {
            params.push((String::from(name), String::from(*real)));
        } else if part != real {
            return None;
        }
    }
    Some(params)
}

/// Ошибки деления (задача 3).
#[derive(Debug, PartialEq)]
pub enum DivideError {
    /// Делитель равен нулю.
    DivideByZero,
    /// Результат не помещается в тип.
    TooLarge,
}

/// Задача 3. Деление с проверкой: частное, умноженное на два.
pub fn divide(a: u32, b: u32) -> Result<u32, DivideError> {
    let quotient = a.checked_div(b).ok_or(DivideError::DivideByZero)?;
    quotient.checked_mul(2).ok_or(DivideError::TooLarge)
}

/// Задача 3. Код состояния для ошибки обработчика.
pub fn status_for(error: &DivideError) -> StatusCode {
    match error {
        DivideError::DivideByZero => StatusCode::BAD_REQUEST,
        DivideError::TooLarge => StatusCode::UNPROCESSABLE_ENTITY,
    }
}

/// Маршрут без обработчика (задача 4).
#[derive(Debug)]
pub struct Route {
    /// Разрешённый метод.
    pub method: Method,
    /// Шаблон пути.
    pub pattern: String,
}

/// Решение маршрутизатора (задача 4).
#[derive(Debug, PartialEq)]
pub enum Decision {
    /// Найден маршрут по индексу.
    Handle(usize),
    /// Путь есть, метод чужой.
    WrongMethod,
    /// Пути нет.
    NotFound,
}

/// Задача 4. Решение маршрутизатора без обработчиков.
pub fn decide(routes: &[Route], method: &Method, path: &str) -> Decision {
    let mut wrong_method = false;
    for (index, route) in routes.iter().enumerate() {
        if !matches(&route.pattern, path) {
            continue;
        }
        if route.method == *method {
            return Decision::Handle(index);
        }
        wrong_method = true;
    }
    if wrong_method {
        Decision::WrongMethod
    } else {
        Decision::NotFound
    }
}

/// Результат диспетчера с параметрами (задача 5).
#[derive(Debug, PartialEq)]
pub enum Dispatch {
    /// Маршрут найден; параметры пути при нём.
    Handle(Vec<(String, String)>),
    /// Путь есть, метод чужой.
    WrongMethod,
    /// Пути нет.
    NoRoute,
}

/// Задача 5 со звёздочкой. Диспетчер с параметрами пути.
pub fn dispatch(routes: &[Route], method: &Method, path: &str) -> Dispatch {
    let mut wrong_method = false;
    for route in routes {
        let Some(params) = extract_params(&route.pattern, path) else {
            continue;
        };
        if route.method == *method {
            return Dispatch::Handle(params);
        }
        wrong_method = true;
    }
    if wrong_method {
        Dispatch::WrongMethod
    } else {
        Dispatch::NoRoute
    }
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
