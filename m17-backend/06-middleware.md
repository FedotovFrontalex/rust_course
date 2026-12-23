# 17.6. Промежуточное ПО в Axum

**Модуль:** 17. Бэкенд на Rust · **Урок 6 из 8**  
**Предыдущий урок:** [17.5. Аутентификация и авторизация](05-auth.md) · **Следующий:** [17.7. Наблюдаемость](07-observability.md)

## Цель урока

После этого урока вы сможете:

- надевать готовые слои `tower-http` на приложение `axum`: таймаут, сжатие, предел тела;
- писать своё промежуточное ПО функцией `middleware::from_fn`;
- объяснять, почему порядок слоёв важен и где ошибки слоя превращаются в ответы.

## Теория

### Готовые слои `tower-http`

Промежуточное ПО в `axum` — это слои `tower` (уроки 16.5 и 16.6): каждый слой оборачивает службу и решает, что сделать с запросом до обработчика и с ответом после. Крейт `tower-http` поставляет набор готовых обёрток; версии сверены с crates.io: `tower-http` 0.7.1, у него умолчаний нет — каждую возможность включают отдельно:

| Слой | Возможность | Что делает |
|---|---|---|
| `TimeoutLayer` | `timeout` | прерывает запрос по сроку |
| `CompressionLayer` | `compression-gzip` и другие | сжимает ответы по заголовку клиента |
| `RequestBodyLimitLayer` | `limit` | ограничивает размер тела запроса |
| `CorsLayer` | `cors` | заголовки CORS из урока 17.5 |
| `TraceLayer` | `trace` | события трассировки вокруг каждого запроса |
| `RequestLayers`, `SetHeader` | прочие | заголовки, перенаправления, паники |

Слои навешиваются методом `.layer(..)` на маршрутизатор или маршрут:

```rust,ignore
let app = Router::new()
    .route("/", get(index))
    .layer(
        tower::ServiceBuilder::new()
            .layer(TraceLayer::new_for_http())
            .layer(TimeoutLayer::with_status_code(
                StatusCode::REQUEST_TIMEOUT,
                Duration::from_secs(5),
            ))
            .layer(RequestBodyLimitLayer::new(64 * 1024)),
    );
```

Блок помечен `ignore`: это фрагмент функции; полный проект — в примере 1.

- `ServiceBuilder` собирает слои в конвейер «сверху вниз»: верхний слой видит запрос первым;
- `TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, срок)` — срок и статус ответа (`408`); конструктор `TimeoutLayer::new(срок)` устарел и отвечает тем же кодом — с `tower-http` 0.7 статус задают явно;
- ответ `408` формирует сам слой: в старых версиях `tower-http` для этого требовался `HandleErrorLayer`;
- предел тела — та же защита из урока 16.2, только готовая: слой оборачивает тело ограниченным читателем, и обработчик, который читает тело, получает `413`; обработчик, тело не читающий, превышения не заметит.

### Своё промежуточное ПО функцией

Для логики, которой нет в `tower-http`, есть `middleware::from_fn` — слой из обычной асинхронной функции:

```rust,ignore
async fn request_id(headers: HeaderMap, request: Request, next: Next) -> Response {
    let id = headers
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("нет");
    let mut response = next.run(request).await;
    response.headers_mut().insert("x-request-id", id.parse().expect("заголовок из ASCII"));
    response
}
```

Блок помечен `ignore`: это фрагмент функции.

Правила функции-слоя из документации: быть `async fn`, брать ноль или несколько экстракторов головных частей, ровно один экстрактор тела (`Request`) предпоследним, и `Next` последним; возвращать `IntoResponse`. Проверка заголовка и отказ `401` до вызова `next.run(..)` — это и есть авторизация из урока 17.5 в форме слоя.

> **Частая ошибка.** Перепутать порядок слоёв: журнал, обёрнутый вокруг таймаута, увидит срывы срока как `500`, а таймаут вокруг журнала — только медленные запросы. Правило: безопасность и лимиты — ближе к запросу, наблюдаемость — выше.

## Примеры

Крейты: `tower-http` 0.7.1 с возможностями `timeout`, `limit`, `trace` и `tower` с `util`. Команда установки показана один раз.

### Пример 1. Три слоя на маршрутизаторе

```console
$ cargo add tower-http --features timeout,limit,trace
$ cargo add tower --features util
```

```rust,ignore
use std::time::Duration;

use axum::http::{Request, StatusCode};
use axum::middleware::{self, Next};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::get;
use axum::{Router, extract::Request};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

async fn slow() -> &'static str {
    tokio::time::sleep(Duration::from_secs(30)).await;
    "дошёл"
}

async fn index() -> &'static str {
    "быстрый ответ"
}

async fn add_marker(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert("x-served-by", "minifw".parse().expect("ASCII"));
    response
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route("/slow", get(slow))
        .layer(
            tower::ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(TimeoutLayer::with_status_code(
                    StatusCode::REQUEST_TIMEOUT,
                    Duration::from_secs(2),
                ))
                .layer(RequestBodyLimitLayer::new(64 * 1024))
                .layer(middleware::from_fn(add_marker)),
        );

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("слушаю 127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
```

```console
$ cargo run
слушаю 127.0.0.1:3000

$ curl -i http://127.0.0.1:3000/
HTTP/1.1 200 OK
x-served-by: minifw

быстрый ответ
$ curl -i http://127.0.0.1:3000/slow
HTTP/1.1 408 Request Timeout

```

Разберите по строкам:

- `TraceLayer::new_for_http()` — события трассировки на каждый запрос: начало, окончание, код (урок 15.3);
- `TimeoutLayer::with_status_code(.., 2 секунды)` — `/slow` спит тридцать секунд и получает `408 Request Timeout`, а соединение не занято полминуты;
- `RequestBodyLimitLayer::new(64 КБ)` — больше предела: читающий тело получает `413 Payload Too Large`;
- `middleware::from_fn(add_marker)` — свой слой: дописывает заголовок ответа после `next.run(..)`;
- порядок `ServiceBuilder`: трассировка видит и таймауты, и превышения предела;
- `408` на `/slow` — ответ слоя; текста обработчика там нет, потому что он не успел выполниться.

## Практика

Задачи — в файле `practice/src/lesson_06.rs`. Проверка — из папки `m17-backend/practice`: `cargo test lesson_06`. В `Cargo.toml` практикума появился `tower-http` с возможностями `timeout`, `limit` и `trace`. Сеть не открывается: слои проверяются `oneshot` на запросах из памяти. Задача 5 — со звёздочкой.

### Задача 1. Слой таймаута

Напишите `slow_router() -> Router` — маршрут `/slow`, который спит пять секунд; и `fast_router() -> Router` — маршрут `/` с мгновенным ответом. Обе функции возвращают маршрутизатор без слоёв.

**Ожидаемый результат:** каждый вызов `/slow` через `oneshot` занимает больше пяти секунд, `/` — мгновенно.

**Подсказка:** `tokio::time::sleep` в обработчике; тесты `#[tokio::test]` идут с настоящим временем.

### Задача 2. Таймаут как слой

Напишите `with_timeout(app: Router) -> Router`: обёртка `TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_millis(100))`.

**Ожидаемый результат:** `with_timeout(slow_router())` на `/slow` отвечает статусом ошибки; `with_timeout(fast_router())` отвечает `200`.

**Подсказка:** `app.layer(TimeoutLayer::with_status_code(..))` — так маршрутизатор остаётся маршрутизатором; статус и текст слоя — в тесте сравните только статус.

### Задача 3. Слой предела тела

Напишите `with_limit(app: Router) -> Router` — обёртка `RequestBodyLimitLayer::new(64)`.

**Ожидаемый результат:** у маршрута с обработчиком, читающим тело, запрос в 100 байт получает `413`, короткое тело — `200` и тот же текст.

**Подсказка:** `Body::from(vec![0u8; 100])` собирает тело; предел срабатывает при чтении — обработчик с экстрактором `String` читает тело целиком.

### Задача 4. Слой-функция

Напишите функцию-слой `add_header(request: Request, next: Next) -> Response`: после `next.run` вставляет в ответ заголовок `x-marker: ok`. И `with_marker(app: Router) -> Router` — обёртка `middleware::from_fn(add_header)`.

**Ожидаемый результат:** ответ маршрутизатора содержит заголовок `x-marker` со значением `ok`.

**Подсказка:** `response.headers_mut().insert("x-marker", "ok".parse().expect("ASCII"))`.

### Задача 5 со звёздочкой. Слой-счётчик

Напишите слой-функцию `count(request: Request, next: Next) -> Response` и обёртку `counted(app: Router, counter: Arc<AtomicUsize>) -> Router`: счётчик из состояния растёт с каждым запросом.

**Ожидаемый результат:** два запроса через `oneshot` дают `counter == 2`; замыкание захватывает `Arc`, состояние общее.

**Подсказка:** `middleware::from_fn` не берёт `State` — состояние приходит замыканием, как в фабриках урока 16.6; в замыкании нужен `Arc::clone` до `move`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что такое промежуточное ПО в `axum`?

а) отдельная программа перед сервером  
б) слои `tower` вокруг службы: запрос до обработчика, ответ после  
в) заголовки ответа  
г) тип базы данных

**2.** Что делает `TimeoutLayer`?

а) шифрует соединение  
б) прерывает запрос по сроку — клиент получает ошибку слоя  
в) ограничивает тело  
г) сортирует маршруты

**3.** Что произойдёт при теле больше предела `RequestBodyLimitLayer`?

а) обработчик прочитает часть  
б) читающий тело обработчик получит ошибку, а клиент — `413`  
в) соединение закроется без ответа  
г) слой подождёт, пока тело поместится

**4.** Какой порядок слоёв в `ServiceBuilder`?

а) сверху вниз: первый слой видит запрос первым  
б) снизу вверх  
в) случайно  
г) порядок не важен

**5.** Каким требованиям должна отвечать функция для `middleware::from_fn`?

а) быть `async fn` с экстракторами головных частей, одним экстрактором тела и `Next` последним  
б) быть обычной синхронной функцией  
в) принимать только `StatusCode`  
г) возвращать `String`

**6.** Какой слой ставит заголовки CORS?

а) `TraceLayer`  
б) `CorsLayer` из `tower-http`  
в) `TimeoutLayer`  
г) никакой — CORS делает браузер

**7.** Слой журнала вокруг слоя таймаута увидит срывы срока как…

а) обычные ответы с кодом  
б) ошибки нижнего слоя  
в) ничего: таймаут их скрывает  
г) медленные запросы

**8.** Чем слой-функция отличается от слоя-типа из урока 16.5?

а) ничем  
б) удобством: обычная функция без отдельной структуры и реализаций типажа  
в) работает только на HTTP/2  
г) не умеет ошибки

**9.** Предел тела — где эта же защита была раньше?

а) в уроке 16.2 — чтение с ограничением  
б) в уроке 15.1  
в) в lesson 13.6  
г) нигде

**10.** Открытый вопрос. Для сервиса задач нужны: журнал запросов, таймаут пять секунд, предел тела один мегабайт и заголовок `x-version` в каждом ответе. Опишите конвейер слоёв в порядке `ServiceBuilder`, что видит каждый слой и что вернётся клиенту при медленном запросе, превышении тела и обычном успехе.

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `.layer(TraceLayer::new_for_http())` | события трассировки на запрос |
| `.layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, срок))` | прерывание запроса по сроку |
| `.layer(RequestBodyLimitLayer::new(n))` | `413` при превышении тела |
| `.layer(CorsLayer::very_permissive())` | заголовки CORS |
| `middleware::from_fn(функция)` | слой из обычной функции |
| `next.run(request).await` | передача запроса дальше по конвейеру |
| `ServiceBuilder::new().layer(..)..` | конвейер «сверху вниз» |
| порядок слоёв | лимиты и безопасность — ближе к запросу |

### Что вы теперь умеете

- [ ] надевать готовые слои `tower-http` на приложение `axum`;
- [ ] писать своё промежуточное ПО функцией `middleware::from_fn`;
- [ ] объяснять порядок слоёв и видеть его эффект в ответах;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Слои в `axum` | [middleware](https://docs.rs/axum/latest/axum/middleware/index.html) · [`from_fn`](https://docs.rs/axum/latest/axum/middleware/fn.from_fn.html) |
| Готовые слои | [`tower-http`](https://docs.rs/tower-http/latest/tower_http/) · [`TimeoutLayer`](https://docs.rs/tower-http/latest/tower_http/timeout/struct.TimeoutLayer.html) · [`TraceLayer`](https://docs.rs/tower-http/latest/tower_http/trace/struct.TraceLayer.html) |
| Пределы и CORS | [`RequestBodyLimitLayer`](https://docs.rs/tower-http/latest/tower_http/limit/struct.RequestBodyLimitLayer.html) · [`CorsLayer`](https://docs.rs/tower-http/latest/tower_http/cors/struct.CorsLayer.html) |
| Конвейер слоёв | [`ServiceBuilder`](https://docs.rs/tower/latest/tower/struct.ServiceBuilder.html) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — слои `tower` оборачивают службу: запрос идёт через конвейер до обработчика, ответ — обратно.

**2.** б) — срок превышен — слой возвращает ошибку, соединение не занято; код для клиента формирует слой.

**3.** б) — слой оборачивает тело ограниченным читателем: чтение сверх предела даёт ошибку, и ответ — `413 Payload Too Large`; обработчик, который тело не читает, превышения не заметит.

**4.** а) — `ServiceBuilder` собирает конвейер сверху вниз: первый добавленный слой видит запрос первым и ответ последним.

**5.** а) — правила из документации `from_fn`: `async fn`, экстракторы головных частей, ровно один экстрактор тела предпоследним, `Next` последним, возврат `IntoResponse`.

**6.** б) — `CorsLayer` расставляет заголовки `Access-Control-Allow-*` из урока 17.5.

**7.** б) — журнал снаружи видит ошибку таймаут-слоя как её результат: поэтому наблюдаемость ставят выше лимитов.

**8.** б) — слой-функция — удобство `axum`: без структуры и двух реализаций типажа; внутри это тот же слой `tower`.

**9.** а) — в уроке 16.2 сервер читал голову с пределом и тело с проверкой; `RequestBodyLimitLayer` — та же защита в готовом виде.

**10.** Развёрнутый ответ. Конвейер `ServiceBuilder::new().layer(TraceLayer..).layer(TimeoutLayer::with_status_code(.., 5 сек)).layer(RequestBodyLimitLayer::new(1 МиБ)).layer(маркер-слой)`: трассировка — самая внешняя и видит всё; таймаут под ней останавливает медленные запросы до предела тела; предел отсекает гигантские тела; маркер дописывает `x-version` каждому ответу. Медленный запрос: обработчик не успел — клиент получает ошибку таймаута, трассировка печатает длительность, маркер не сработал, потому что ответ создал слой. Превышение тела: `413` от слоя предела, трассировка видит, обработчик не вызван. Обычный успех: `200`, тело обработчика, `x-version` от маркера, события трассировки в журнале. Порядок здесь сознательный: сначала измерить всё, затем ограничить, затем дописать.

</details>
