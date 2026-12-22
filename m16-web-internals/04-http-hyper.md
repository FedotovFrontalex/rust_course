# 16.4. Библиотеки `http` и `hyper`

**Модуль:** 16. Веб изнутри · **Урок 4 из 8**  
**Предыдущий урок:** [16.3. От потоков к событиям](03-events.md) · **Следующий:** [16.5. Абстракция `Service` из Tower](05-tower.md)

## Цель урока

После этого урока вы сможете:

- объяснять, зачем протокол HTTP разделён на два крейта — данные и движок;
- собирать и разбирать сообщения типами `Request` и `Response` из крейта `http`;
- работать с телами: `Incoming`, `Full<Bytes>`, `Empty` и помощники `http-body-util`;
- поднимать сервер на `hyper` через `service_fn` и `serve_connection` — на HTTP/1.1 и HTTP/2;
- понимать, где в этом месте живёт `reqwest` из урока 15.5.

## Теория

### Данные и движок

В прошлом уроке наш сервер сам нарезал байты на сообщения. Теперь эту работу отдадут библиотекам — но не одной, а двум, и разделение между ними принципиальное:

| Крейт | Слой | Что содержит |
|---|---|---|
| `http` | данные | `Request`, `Response`, `Method`, `StatusCode`, `Uri`, `HeaderMap`, `Version` — и ничего про сеть |
| `hyper` | движок | HTTP/1.1 и HTTP/2 поверх любого соединения: разбор, keep-alive, мультиплексирование |
| `http-body-util` | помощники | обёртки над телами: собрать в байты, ограничить, обернуть |
| `hyper-util` | клей | мосты с Tokio (`TokioIo`) и готовые клиенты |

Крейт `http` знает только структуру сообщения: заголовки, статус, тело-как-параметр. Крейт `hyper` знает только соединения и байты. Один и тот же `Request` можно отправить хоть по TCP, хоть по памяти — и наоборот, движок передаёт наружу сообщения, не зная, что вы с ними сделаете. Поэтому в `Cargo.toml` четыре строки, и каждая отвечает за своё.

`hyper` по умолчанию не включает ничего — возможности `http1`, `http2`, `server` и `client` включают по потребности. Сам документация называет `hyper` «конструктором для библиотек»: если нужен удобный клиент — возьмите `reqwest` (урок 15.5), он устроен поверх `hyper`.

### Типы `Request` и `Response`

Сообщение — голова плюс тело, и тело — параметр типа:

```rust,ignore
pub struct Request<T> { /* method, uri, version, headers, extensions */ body: T }
pub struct Response<T> { /* status, version, headers, extensions */ body: T }
```

Блок помечен `ignore`: это упрощённая форма структур крейта `http`.

Части головы:

- `Method` — константы `Method::GET`, `POST`, `DELETE`; тип не строка, сравнение дёшево;
- `Uri` — путь с запросом; метод `path()` отдаёт путь без параметров;
- `Version` — `HTTP_10`, `HTTP_11`, `HTTP_2`, `HTTP_3`;
- `HeaderMap` — заголовки; имена нечувствительны к регистру, одно имя может стоять много раз (`get` даёт первое, `get_all` — все);
- `StatusCode` — константы `StatusCode::OK`, `NOT_FOUND`; метод `canonical_reason()` возвращает подпись, о которой говорили в уроке 16.1.

Конструкторы собирают сообщение частями: `Request::get("…")` сразу задаёт метод и цель, дальше на строителе — заголовки и тело; `Response::new(тело)` собирает ответ с телом и статусом по умолчанию (`200`), полный вариант — `Response::builder()`.

### Тело — это тоже тип

Тело сообщения в HTTP — не строка, а поток кусков: сервер может начать отвечать раньше, чем досчитал весь ответ. Крейт `hyper` выражает это типажом `Body`, и у каждого сообщения свой тип тела:

| Тело | Когда встречается |
|---|---|
| `body::Incoming` | сервер получил запрос; тело читается кусками из сети |
| `Full<Bytes>` | все байты уже есть в памяти — тесты, простые ответы |
| `Empty` | тела нет вовсе |

Помощники `http-body-util` переводят одно в другое: `BodyExt::collect(тело).await?` собирает поток в `Collected`, у которого `to_bytes()` даёт все байты разом; `Limited::new(тело, предел)` — тот самый «ограничение размера тела» из урока 16.2, только готовый: больше предела — ошибка, и сервер успевает ответить, не съев память.

### Сервер: `service_fn` и `serve_connection`

Обработчик запроса — обычная асинхронная функция:

```rust,ignore
async fn hello(req: Request<Incoming>) -> Result<Response<Full<Bytes>>, Infallible> {
    Ok(Response::new(Full::from("hello from hyper")))
}
```

Блок помечен `ignore`: это фрагмент функции; полный проект — в примере 1.

Функцию превращают в службу и привязывают к соединению:

```rust,ignore
let service = service_fn(hello);
http1::Builder::new()
    .serve_connection(io, service)
    .await?;
```

Блок помечен `ignore`: это фрагмент функции; `io` — обёрнутое соединение, `service` — служба.

- `service_fn` — обёртка: из «функция запрос → ответ» делает то, что ожидает движок; в уроке 16.5 мы увидим, что это реализация типажа `Service`;
- `TokioIo::new(сокет tokio)` — мост: `hyper` работает с типажами `Read` и `Write`, а Tokio даёт свои `AsyncRead` и `AsyncWrite`; обёртка переводит одно в другое;
- `serve_connection(io, service).await` — движок сам читает байты, нарезает сообщения (всё, что мы делали руками в уроках 16.1–16.2), вызывает вашу функцию на каждый запрос и держит keep-alive — несколько запросов по одному соединению;
- `Infallible` в ошибке обработчика: ваша функция не падает — ошибки сети обрабатывает движок вокруг.

Схема сервера не изменилась с урока 16.2: принять соединение, отдать потоку. Разница одна: потоку больше не нужен ваш парсер — только служба.

### HTTP/2 и клиент

**HTTP/2.** Ваш обработчик не знает о версии протокола: он видит `Request` и `Response`. Версию выбирает движок — `http2::Builder::new().serve_connection(..)` для соединений, согласованных заранее, или мост `hyper-util` с возможностью `server-auto`, который сам различает HTTP/1.1 и HTTP/2 по рукопожатию. Клиенты переключаются на HTTP/2 заголовком `alt-svc` из урока 16.1.

**Клиент.** На нижнем уровне у `hyper` есть модуль `client::conn` — та же пара «движок и служба», но с отправкой. Пул соединений и повторное использование берут в `hyper-util`:

```rust,ignore
let client = Client::builder(TokioExecutor::new()).build_http();
let response = client.get(Uri::from_static("http://127.0.0.1:7878/")).await?;
```

Блок помечен `ignore`: это фрагмент функции; у `Client::builder` в примере из документации ещё `pool_timer` и таймауты пула.

Клиент дешево клонируется и переиспользует соединения — то же, за что мы хвалили `reqwest::Client` в уроке 15.5. `reqwest` — это именно такой клиент с удобствами: TLS, JSON, повторы. Разница между «клиент на `hyper`» и «клиент на `reqwest`» — только в том, сколько деталей вы берёте на себя.

> **Запомните.** `hyper` не заменяет вашу логику — он заменяет ваш парсер. Маршруты, проверки и ответы по-прежнему ваши (урок 16.2), а байты, рамки и keep-alive — его.

> **Почему так устроено.** Разделение «данные в `http`, движок в `hyper`» даёт одну экосистему типов для всего: `axum`, `tonic` (урок 15.7), `reqwest` и ваш сервер говорят на одних и тех же `Request` и `Response`. Именно поэтому между уроками 15.7 и 16.4 не пришлось ни переучиваться, ни переводить типы.

## Примеры

Крейты урока: `hyper` 1.13.1 (возможности `http1` и `server`, по умолчанию не включены), `hyper-util` 0.1.22, `http-body-util` 0.1.5, `bytes` 1.12.2 и Tokio. Команда установки показана один раз.

### Пример 1. Привет, hyper

```console
$ cargo add hyper --features http1,server
$ cargo add hyper-util --features tokio
$ cargo add http-body-util bytes tokio --features tokio/macros,rt-multi-thread
```

```rust,ignore
use std::convert::Infallible;
use std::net::SocketAddr;

use bytes::Bytes;
use http_body_util::Full;
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener as TokioListener;

async fn hello(_: Request<Incoming>) -> Result<Response<Full<Bytes>>, Infallible> {
    Ok(Response::new(Full::from("hello from hyper")))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address: SocketAddr = "127.0.0.1:7878".parse()?;
    let listener = TokioListener::bind(address).await?;
    println!("сервер hyper слушает {address}");

    loop {
        let (socket, _) = listener.accept().await?;
        println!("подключился {}", socket.peer_addr()?);
        let io = TokioIo::new(socket);
        let service = service_fn(hello);
        tokio::task::spawn(async move {
            if let Err(error) = hyper::server::conn::http1::Builder::new()
                .serve_connection(io, service)
                .await
            {
                eprintln!("ошибка соединения: {error}");
            }
        });
    }
}
```

```console
$ cargo run
сервер hyper слушает 127.0.0.1:7878
подключился 127.0.0.1:52190

$ curl http://127.0.0.1:7878/
hello from hyper
```

Разберите по строкам:

- `Request<Incoming>` — запрос с телом-потоком: движок отдаёт байты по мере прихода;
- `Response::new(Full::from(..))` — ответ со статусом по умолчанию (`200`) и телом одним куском байтов;
- `Infallible` — обещание «ошибки не бывает»: движок не спрашивает, что делать с вашей ошибкой;
- `TokioIo::new(socket)` — мост: у `hyper` типажи чтения и записи, у Tokio — свои асинхронные; обёртка переводит;
- `service_fn(hello)` — служба из функции; в следующем уроке увидим типаж, который она реализует;
- `serve_connection(io, service).await` — движок делает всё из уроков 16.1–16.2: рамки, длину тела, keep-alive; ваша функция вызывается на каждый запрос;
- `tokio::task::spawn` — соединение живёт в задаче; ошибка соединения печатается, но сервер жив;
- `hello` игнорирует запрос: подчёркивание в имени параметра — признак неиспользуемого, как и в уроках 12–15.

### Пример 2. Маршруты и эхо

Зависимости те же. Обработчик различает пути и методы, ограничивает тело и отвечает эхом; `main` идентична примеру 1 — меняется только переданная функция.

```rust,ignore
use std::convert::Infallible;
use std::net::SocketAddr;

use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener as TokioListener;

const MAX_BODY: usize = 1024;

fn error_response(status: StatusCode, text: &str) -> Response<Full<Bytes>> {
    let mut response = Response::new(Full::from(String::from(text)));
    *response.status_mut() = status;
    response
}

async fn handle(req: Request<Incoming>) -> Result<Response<Full<Bytes>>, Infallible> {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    println!("{method} {path}");

    match (method, path.as_str()) {
        (Method::GET, "/") => Ok(Response::new(Full::from("это главная страница"))),
        (Method::POST, "/echo") => {
            let body = Limited::new(req.into_body(), MAX_BODY);
            match BodyExt::collect(body).await {
                Ok(collected) => {
                    let text = String::from_utf8_lossy(&collected.to_bytes());
                    Ok(Response::new(Full::from(format!("получено {text}"))))
                }
                Err(_) => Ok(error_response(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "тело больше одного килобайта",
                )),
            }
        }
        (_, "/echo") => Ok(error_response(
            StatusCode::METHOD_NOT_ALLOWED,
            "echo понимает только POST",
        )),
        _ => Ok(error_response(StatusCode::NOT_FOUND, "такого пути нет")),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address: SocketAddr = "127.0.0.1:7878".parse()?;
    let listener = TokioListener::bind(address).await?;
    println!("сервер hyper слушает {address}");

    loop {
        let (socket, _) = listener.accept().await?;
        let io = TokioIo::new(socket);
        let service = service_fn(handle);
        tokio::task::spawn(async move {
            if let Err(error) = hyper::server::conn::http1::Builder::new()
                .serve_connection(io, service)
                .await
            {
                eprintln!("ошибка соединения: {error}");
            }
        });
    }
}
```

```console
$ cargo run
сервер hyper слушает 127.0.0.1:7878
GET /
POST /echo
DELETE /echo
GET /нет

$ curl http://127.0.0.1:7878/
это главная страница
$ curl --data "заметка" http://127.0.0.1:7878/echo
получено заметка
$ curl -X DELETE http://127.0.0.1:7878/echo
echo понимает только POST
$ curl http://127.0.0.1:7878/нет
такого пути нет
```

Разберите по строкам:

- `req.method().clone()` и `req.uri().path()` — голова уже разобрана движком; остаётся только логика маршрутов, как в уроке 16.2, но без ручного разбора;
- `match (method, path.as_str())` — пара метод и путь как ключ; ветка `(_, "/echo")` ловит чужие методы раньше общего `404`;
- `Limited::new(req.into_body(), MAX_BODY)` — ограничитель тела: больше килобайта — ошибка; тот же приём, что `MAX_BODY` из урока 16.2, только готовый;
- `BodyExt::collect(body).await` — поток кусков собирается в `Collected`; `to_bytes()` даёт все байты разом;
- `String::from_utf8_lossy` — тело может быть любыми байтами, не только текстом;
- `error_response` — один помощник для трёх кодов: у готового ответа статус меняется через `status_mut()`;
- ответ на `405` по протоколу должен называть разрешённые методы — здесь это текст; в настоящем проекте — заголовок `Allow`;
- `main` не изменилась ни на строчку: служба заменяется одной переменной. Именно это делает `hyper` строительным блоком — логика и движок не переплетены.

## Практика

Задачи — в файле `practice/src/lesson_04.rs`. Проверка — из папки `m16-web-internals/practice`: `cargo test lesson_04`. В `Cargo.toml` практикума появились `http`, `hyper` (без возможностей — задачам нужен только уровень типов) и `http-body-util`, а тесты пятой задачи запускаются на Tokio: в `[dev-dependencies]` добавлен `tokio` с возможностями `macros` и `rt`. Сеть в тестах не открывается. Задача 5 — со звёздочкой.

### Задача 1. Ответ с телом

Напишите `response_of(status: StatusCode, text: &str) -> Response<Full<Bytes>>`: ответ с данным статусом и телом одним куском.

**Ожидаемый результат:** `response_of(StatusCode::OK, "привет")` отвечает `status()` равным `200` и `into_body().into_inner()` даёт байты «привет»; `response_of(StatusCode::NOT_FOUND, "нет")` — статус `404` и `canonical_reason()` равен `Some("Not Found")`.

**Подсказка:** `Response::new(тело)` ставит статус `200`; у готового ответа статус меняется через `status_mut()`; `into_inner` тела возвращает `Option<Bytes>` — до первого опроса там `Some`.

### Задача 2. Выбор статуса

Напишите `decide(method: &Method, path: &str) -> StatusCode`: `GET /` — `OK`; `POST /echo` — `OK`; `/echo` с другим методом — `METHOD_NOT_ALLOWED`; прочие пути — `NOT_FOUND`.

**Ожидаемый результат:** `("GET", "/")` — 200; `("POST", "/echo")` — 200; `("DELETE", "/echo")` — 405; `("GET", "/нет")` — 404.

**Подсказка:** `match (method, path)` по парам, как в примере 2; методы — константы `Method::GET` и другие.

### Задача 3. Длина по заголовку

Напишите `content_length(headers: &HeaderMap) -> Option<usize>`: значение заголовка `Content-Length` как число; заголовка нет — `None`; значение не число — тоже `None` (решение за вызывающего, а не паника).

**Ожидаемый результат:** у карты с `Content-Length: 25` функция даёт `Some(25)`; имя можно искать в любом регистре — `HeaderMap` нечувствителен к регистру; `Content-Length: много` даёт `None`; без заголовка — `None`.

**Подсказка:** `headers.get("content-length")` уже сравнивает без учёта регистра; значение — `HeaderValue`, его текст даёт `to_str()` (даёт `Result`).

### Задача 4. Эхо

Напишите `echo(text: &str) -> Response<Full<Bytes>>`: ответ `200` с телом `получено {text}`.

**Ожидаемый результат:** `echo("заметка")` — статус `200` и тело «получено заметка»; два вызова дают равные тела.

**Подсказка:** `Full::from(format!(..))`; тело достаётся через `into_body().into_inner()`.

### Задача 5 со звёздочкой. Служба под тестом

Напишите асинхронную функцию `greet(req: Request<Full<Bytes>>) -> Result<Response<Full<Bytes>>, Infallible>` — ту же логику маршрутов, что в примере 2, но с телом-в-памяти: `GET /` — «это главная страница»; `POST /echo` — «получено {тело}»; прочее — `NOT_FOUND` с текстом «такого пути нет». Тело запроса собирается `BodyExt::collect`. Так службы тестируют без сети: запрос строится типами, функция вызывается напрямую.

**Ожидаемый результат:** `greet` на `GET /` отвечает текстом главной; на `POST /echo` с телом «заметка» — «получено заметка»; на `GET /нет` — статус `404`. Тесты помечены `#[tokio::test]`.

**Подсказка:** запрос собирается `Request::builder().method(..).uri(..).body(Full::new(..))?`; у сборщика ошибка возможна — в тесте `expect`; тело ответа после `collect` — `to_bytes()`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что лежит в крейте `http`?

а) движок HTTP/2  
б) только типы сообщений: `Request`, `Response`, заголовки  
в) TLS  
г) маршрутизатор

**2.** Что означает тело-параметр `Request<T>`?

а) тело — строка всегда  
б) тело — тип на выбор: поток, готовые байты, пустое  
в) тело обязано быть `Vec<u8>`  
г) тела может не быть — это `Option`

**3.** Что делает `BodyExt::collect(тело)`?

а) шифрует тело  
б) собирает поток кусков целиком  
в) отправляет тело в сеть  
г) ограничивает размер

**4.** Что делает `Limited::new(тело, предел)`?

а) собирает тело в память без ограничений  
б) сжимает тело  
в) возвращает ошибку, если тело больше предела  
г) считает длину заголовков

**5.** Зачем `TokioIo::new(socket)`?

а) шифрует соединение  
б) соединяет типажи `hyper` с асинхронными типажами Tokio  
в) создаёт поток на соединение  
г) ставит таймаут

**6.** Что делает `serve_connection(io, service)`?

а) обрабатывает одно соединение: запросы, keep-alive, ответы — по очереди  
б) слушает порт  
в) запускает HTTP/3  
г) создаёт соединения

**7.** Как включается HTTP/1 в `hyper` 1.x?

а) включён всегда  
б) возможностью `http1` — по умолчанию ничего не включено  
в) параметром функции `main`  
г) отдельным крейтом

**8.** Что вернёт `Method::GET` == `Method::GET`?

а) `true`: методы — типы-константы  
б) нельзя сравнивать  
в) `false`: методы уникальны  
г) зависит от регистра

**9.** Почему обработчик возвращает `Result<Response<…>, Infallible>`?

а) так требует Tokio  
б) чтобы ошибок сети не было  
в) обещание «ошибки не бывает»: сеть обрабатывает движок вокруг  
г) для скорости

**10.** Открытый вопрос. Сравните сервер из урока 16.2 и сервер из этого урока: что стало обязанностью `hyper`, а что осталось вашим? Перечислите по пунктам урока 16.2 — рамки, длина тела, keep-alive, ограничение размера, маршруты, коды ошибок — и скажите, чем каждую из обязанностей решает `hyper` и что вы продолжаете делать сами.

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `Request<T>`, `Response<T>` | сообщение: голова плюс тело-параметр |
| `req.method()`, `.uri()`, `.path()`, `.headers()` | части головы |
| `HeaderMap::get`, `.get_all` | заголовки без учёта регистра; значение — `HeaderValue` |
| `Full::new(Bytes)`, `Full::from(строка)`, `Empty` | тела в памяти |
| `BodyExt::collect(тело).await?`, `.to_bytes()` | собрать поток кусков целиком |
| `Limited::new(тело, предел)` | ограничение размера тела |
| `service_fn(функция)` | служба из асинхронной функции |
| `http1::Builder::new().serve_connection(io, service).await?` | движок одного соединения: рамки, длина, keep-alive |
| `TokioIo::new(сокет)` | мост типажей `hyper` и Tokio |
| `Client::builder(TokioExecutor::new()).build_http()` | клиент `hyper-util` с пулом соединений |

### Что вы теперь умеете

- [ ] объяснять разделение «данные в `http`, движок в `hyper`»;
- [ ] собирать и разбирать `Request` и `Response` и их заголовки;
- [ ] работать с телами трёх видов и переводить поток в байты с ограничением;
- [ ] поднимать сервер на `hyper` — и объяснять, что из обязанностей урока 16.2 он забрал себе;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Типы сообщений | [`http`](https://docs.rs/http/latest/http/) · [`Request`](https://docs.rs/http/latest/http/request/struct.Request.html) · [`Response`](https://docs.rs/http/latest/http/response/struct.Response.html) |
| Части головы | [`Method`](https://docs.rs/http/latest/http/method/struct.Method.html) · [`StatusCode`](https://docs.rs/http/latest/http/status/struct.StatusCode.html) · [`HeaderMap`](https://docs.rs/http/latest/http/header/struct.HeaderMap.html) · [`Uri`](https://docs.rs/http/latest/http/uri/struct.Uri.html) |
| Тела | [`BodyExt`](https://docs.rs/http-body-util/latest/http_body_util/trait.BodyExt.html) · [`Full`](https://docs.rs/http-body-util/latest/http_body_util/struct.Full.html) · [`Empty`](https://docs.rs/http-body-util/latest/http_body_util/struct.Empty.html) · [`Limited`](https://docs.rs/http-body-util/latest/http_body_util/struct.Limited.html) |
| Движок | [`hyper`](https://docs.rs/hyper/latest/hyper/) · [`service_fn`](https://docs.rs/hyper/latest/hyper/service/fn.service_fn.html) · [`http1::Builder`](https://docs.rs/hyper/latest/hyper/server/conn/http1/struct.Builder.html) |
| Мосты и клиент | [`TokioIo`](https://docs.rs/hyper-util/latest/hyper_util/rt/tokio/struct.TokioIo.html) · [`Client`](https://docs.rs/hyper-util/latest/hyper_util/client/legacy/struct.Client.html) · [`Bytes`](https://docs.rs/bytes/latest/bytes/struct.Bytes.html) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — `http` — только данные: типы сообщений и частей головы; движок, TLS и маршрутизатор — не его дела.

**2.** б) — тело — параметр типа: `Incoming` у полученного запроса, `Full<Bytes>` в памяти, `Empty` без тела. Один и тот же код службы работает с любым.

**3.** б) — `collect` собирает поток кусков в `Collected`, из которого `to_bytes()` даёт всё тело разом. Ограничение — отдельная обёртка `Limited`.

**4.** в) — `Limited` — это ограничитель из урока 16.2 в готовом виде: превышение предела даёт ошибку при чтении.

**5.** б) — у `hyper` свои типажи чтения и записи, у Tokio — асинхронные; `TokioIo` переводит одно в другое.

**6.** а) — `serve_connection` обслуживает одно соединение: нарезает сообщения, вызывает службу на каждый запрос и держит keep-alive. Слушание порта — ваше.

**7.** б) — по умолчанию у `hyper` 1.x не включено ничего; `http1`, `http2`, `server` и `client` — отдельные возможности.

**8.** а) — `Method` — тип с константами; сравнение дёшево и не зависит от регистра строки.

**9.** в) — `Infallible` — тип, значений которого нет: функция обещает не падать, а ошибки соединения обрабатывает движок вокруг `serve_connection`.

**10.** Развёрнутый ответ. `hyper` забрал: рамки и нарезку сообщений (наши `windows(4)` и поиск `\r\n\r\n`), чтение тела по `Content-Length` и chunked (типаж `Body` и `Incoming`), keep-alive (внутри одного `serve_connection`, наш `Connection: close` больше не нужен), верхний предел заголовков (опция `max_headers`, превышение отвечает `431`). Осталось вашим: маршруты (`match` по методу и пути), коды и тексты ответов (`StatusCode` и ваши тексты), ограничение тела приложения (`Limited` с вашим пределом), проверка данных и логика. Иными словами, движок — протокол, служба — смысл; стык между ними — типы крейта `http`, поэтому служба не привязана ни к HTTP/1.1, ни к HTTP/2.

</details>
