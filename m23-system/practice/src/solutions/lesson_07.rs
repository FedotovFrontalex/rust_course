//! Эталонные решения задач урока 23.7. «Демоны и службы».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

/// Задача 1. Кто демонизирует.
pub fn daemonizer(platform: &str, has_systemd: bool) -> &'static str {
    match (platform, has_systemd) {
        ("wasm", _) => "платформа не описана",
        ("windows", _) => "SCM управляет жизненным циклом",
        (_, true) => "systemd: сервис на переднем плане",
        (_, false) => "fork вручную + pid-файл",
        _ => "платформа не описана",
    }
}

/// Задача 2. Политика перезапуска.
pub fn restart_policy(exit_code: i32) -> &'static str {
    if exit_code == 0 {
        "чистый выход: не перезапускать"
    } else {
        "Restart=on-failure: перезапуск"
    }
}

/// Задача 3. Проверка привилегий.
pub fn privilege_ok(user: &str, writes_root: bool) -> bool {
    user != "root" && !writes_root
}

/// Задача 4. Команда управления.
pub fn systemctl_command(action: &str, unit: &str) -> String {
    match action {
        "start" | "stop" | "status" => format!("systemctl {action} {unit}"),
        "follow logs" => format!("journalctl -u {unit} -f"),
        _ => String::from("действие не описано"),
    }
}

/// Задача 5 со звёздочкой. Проблемы unit-файла.
pub fn unit_problems(has_user: bool, has_restart: bool, writes_root_dirs: bool) -> Vec<String> {
    let mut problems = Vec::new();
    if !has_user {
        problems.push(String::from("нет User=..."));
    }
    if !has_restart {
        problems.push(String::from("нет Restart=..."));
    }
    if writes_root_dirs {
        problems.push(String::from("пишет в системные каталоги"));
    }
    problems
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
