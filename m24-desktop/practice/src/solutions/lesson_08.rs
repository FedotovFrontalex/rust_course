//! Эталонные решения задач урока 24.8. «Сборка и распространение».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_08`.

/// Задача 1. Инсталлятор по платформе.
pub fn installer_for(platform: &str) -> &'static str {
    match platform {
        "windows" => "MSI или NSIS",
        "macos" => "DMG",
        "linux" => "deb или AppImage",
        _ => "платформа не описана",
    }
}

/// Задача 2. Метаданные совпадают.
pub fn metadata_ok(cargo_version: &str, platform_version: &str) -> bool {
    cargo_version == platform_version
}

/// Задача 3. Проверка подписи.
pub fn signature_verdict(signed: bool, publisher_known: bool) -> &'static str {
    match (signed, publisher_known) {
        (true, true) => "доверие ОС",
        (true, false) => "подпись есть: издатель неизвестен",
        (false, _) => "SmartScreen предупредит",
    }
}

/// Задача 4. Канал обновлений.
pub fn update_channel(current: &str, latest: &str) -> String {
    if current == latest {
        String::from("обновлений нет")
    } else {
        format!("доступно обновление: {latest}")
    }
}

/// Задача 5 со звёздочкой. Готовность релиза.
pub fn release_readiness(tests_ok: bool, signed: bool, metadata_ok: bool) -> Vec<String> {
    let mut problems = Vec::new();
    if !tests_ok {
        problems.push(String::from("тесты не пройдены"));
    }
    if !signed {
        problems.push(String::from("нет подписи"));
    }
    if !metadata_ok {
        problems.push(String::from("метаданные расходятся"));
    }
    if problems.is_empty() {
        problems.push(String::from("готово к релизу"));
    }
    problems
}

#[cfg(test)]
#[path = "../lesson_08_tests.rs"]
mod tests;
