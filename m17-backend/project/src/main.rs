//! Запуск сервера задач с трассировкой и корректным завершением.

use std::sync::Arc;

use tasks_api::MemoryStore;
use tokio::signal;

#[tokio::main]
async fn main() {
    let store = Arc::new(MemoryStore::default());
    let app = tasks_api::build_router(Arc::clone(&store));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("порт свободен");
    println!("слушаю 127.0.0.1:3000");
    axum::serve(listener, app)
        .with_graceful_shutdown(signal::ctrl_c())
        .await
        .expect("сервер завершился");
    println!("остановлен");
}
