//! Запуск сервиса: конфигурация из окружения и план остановки.

fn main() {
    let host = std::env::var("HOST").unwrap_or_else(|_| String::from("127.0.0.1"));
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(8080);

    println!("слушаем {host}:{port}");
    println!("остановка: SIGTERM -> дренаж соединений (уроки 17.7 и 19.6)");
}
