//! Эталонные решения задач урока 23.1. «Взаимодействие с ОС».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1. Описание слоя.
pub fn layer_description(layer: &str) -> &'static str {
    match layer {
        "std" => "std::os: безопасно, по умолчанию",
        "libc" => "libc: небезопасные FFI-объявления",
        "nix" => "nix: безопасная POSIX-специфика",
        "rustix" => "rustix: безопасная POSIX-специфика",
        _ => "слой не описан",
    }
}

/// Задача 2. Доступен ли тип без ОС.
pub fn available_without_os(kind: &str) -> bool {
    matches!(kind, "Option" | "Result" | "slice")
}

/// Задача 3. Дескриптор платформы.
pub fn descriptor_kind(os: &str) -> &'static str {
    match os {
        "linux" | "macos" => "fd: число",
        "windows" => "HANDLE: указатель-подобный",
        _ => "платформа не описана",
    }
}

/// Задача 4. Запуск процесса по платформе.
pub fn process_launch(os: &str) -> &'static str {
    match os {
        "linux" | "macos" => "fork + exec",
        "windows" => "CreateProcess",
        _ => "платформа не описана",
    }
}

/// Задача 5 со звёздочкой. Батчинг записи.
pub fn write_call_count(total_bytes: usize, buffer_size: usize) -> usize {
    if buffer_size == 0 {
        return 0;
    }
    total_bytes.div_ceil(buffer_size)
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
