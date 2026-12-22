# 17.1. Axum

**Модуль:** 17. Бэкенд на Rust · **Урок 1 из 8**  
**Предыдущий урок:** [Экзамен по модулю 16](../m16-web-internals/exam.md) · **Следующий:** [17.2. Архитектура приложения](02-architecture.md)

## Цель урока

После этого урока вы сможете:

- объяснять, чем `axum` отличается от каркаса из Модуля 16 и что у них общее;
- собирать приложение на `axum`: маршруты, методы, `axum::serve`;
- извлекать данные из запроса экстракторами: путь, запрос в адресе, JSON-тело;
- давать обработчикам общее состояние через `State` и возвращать ответы любого вида.

## Теория

### Фреймворк из типажей

Модуль 16 закончился собственным каркасом: маршрутизатор со слоем журнала, параметры через расширения, состояние через `Arc`. Теперь возьмите ту же архитектуру и добавьте удобства — это и есть `axum`: маршрутизация и обработка запросов поверх тех же типажей `tower` и `hyper`.

| Наш каркас (16.6) | `axum` |
|---|---|
| `Router` вручную, `matches` по кускам | `Router::new().route("/users/{id}", get(handler))` |
| параметры через расширения | экстрактор `Path<u32>` |
| `text_response` | `&str`, `Json`, `(StatusCode, …)` — всё, что `IntoResponse` |
| состояние — `Arc` в замыкании | экстрактор `State<T>` |
| слой из урока 16.5 | те же слои `tower` и `tower-http` |

Документация подчёркивает главное отличие: у `axum` нет собственной системы промежуточного ПО — она использует `tower::Service`. Поэтому всё, что вы писали в уроке 16.5, работает и здесь, плюс готовое из `tower-http`.

Крейту нужны Tokio и `hyper`; версии сверены с crates.io: `axum` 0.8.9 (нужен Rust 1.80 или новее), `tokio` 1.

### Здравствуйте, мир

Канонический пример из документации умещается в шесть строк:

```console
$ cargo add axum
$ cargo add tokio --features macros,rt-multi-thread
```

```rust,ignore
use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { "Hello, World!" }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

```console
$ cargo run

$ curl http://127.0.0.1:3000/
Hello, World!
```

- `Router::new().route(адрес, get(обработчик))` — маршрут: метод и функция;
- `axum::serve(listener, app)` — готовый запуск: `axum` сам делает то, что мы собирали в уроках 16.4–16.6 — соединения, движок, вызов службы; под капотом тот же `hyper`;
- обработчик — обычное асинхронное замыкание, возвращающее строку: что ещё нужно — разберём в разделе про ответы.

> **Запомните.** Обработчик в `axum` — асинхронная функция, аргументы которой — экстракторы, а возвращаемое — всё, что умеет `IntoResponse`. Между ними — обычный Rust: проверки, ошибки, состояние.

### Маршруты и методы

Один адрес может обслуживать несколько методов — методы наращиваются цепочкой, как в таблице маршрутов из урока 16.6:

```rust,ignore
let app = Router::new()
    .route("/", get(root))
    .route("/users", get(list_users).post(create_user))
    .route("/users/{user_id}", get(show_user).delete(delete_user));
```

Блок помечен `ignore`: это фрагмент функции; полный проект — в примере 2.

Важно: путь параметра в `axum` 0.8 пишется в фигурных скобках — `/users/{user_id}`, а не `/users/:user_id`, как было в версиях 0.7 и в нашем каркасе. Вложенные приложения собираются `nest("/api", подприложение)`.

### Извлечение данных

Экстрактор — тип, который умеет разобрать себе часть запроса (`FromRequestParts` или `FromRequest`). Аргументы обработчика — экстракторы, и читаются они сверху вниз: сначала те, что работают с головой запроса, потом тело. Ходовые экстракторы:

| Экстрактор | Откуда данные | Тип |
|---|---|---|
| `Path<T>` | кусок пути `{user_id}` | `u32`, `String`, кортеж, структура |
| `Query<T>` | запрос в адресе после `?` | `HashMap`, структура с `Deserialize` |
| `Json<T>` | тело запроса | любой `Deserialize` (урок 15.1) |
| `State<T>` | состояние приложения | тип, заданный в `with_state` |
| `Request<Body>` | весь запрос целиком | когда ничего не подходит |

`Path` читает параметр или кортеж параметров:

```rust,ignore
async fn user_info(Path(user_id): Path<u32>) {
    // user_id уже распарсен: нечисловой путь — 400 без вашего участия
}

async fn users_teams_show(
    Path((user_id, team_id)): Path<(u32, u32)>,
) {
    // /users/{user_id}/team/{team_id}
}
```

Блок помечен `ignore`: это фрагменты функций; полный проект — в примере 1.

`Json` — тот же `serde`, что в уроке 15.1: структура с `Deserialize` приходит готовым значением, а не строкой. Ошибка разбора не доходит до обработчика: `axum` сам ответит `422` или `400` — тип данных за вас проверяет компилятор, а формат — фреймворк.

### Состояние приложения

Состояние — база, настройки, счётчики — живёт в значении, которое вы отдаёте маршрутизатору методом `with_state`, а обработчики достают экстрактором `State`:

```rust,ignore
let app = Router::new()
    .route("/visits", get(visits))
    .with_state(shared_state);

async fn visits(State(state): State<Arc<AppState>>) -> usize {
    state.count.fetch_add(1, Ordering::Relaxed)
}
```

Блок помечен `ignore`: это фрагмент функции.

- `with_state` вызывается **после** маршрутов: маршрутизатор без состояния и со состоянием — разные типы, и компилятор не даст отдать `Router` в `serve` без состояния, которого требуют обработчики;
- `State` клонируется на каждый запрос — поэтому состояние оборачивают в `Arc`: копия указателя дешевле копии данных (урок 7.3);
- тип состояния один на приложение: запросить в обработчике другой тип — ошибка компиляции.

Счасти состояния (`FromRef`) нужен, когда разным обработчикам нужны разные куски одного целого: например, пулу соединений и настройкам. Это тот же приём, что и у наших слоёв в уроке 16.5: конфигурация — на фабрике, данные — у службы.

### Ответы

`IntoResponse` умеют: `&'static str` (с типом `text/plain`), `String`, `Json(значение)` (с типом `application/json`), пары `(StatusCode, тело)`, `(заголовки, тело)` и собственные типы — ошибку приложения превращают в ответ реализацией этого типажа, это тема урока 17.2. Для курсового проекта хватает трёх видов: текст, `Json` и пара «статус и текст».

> **Совет.** Ошибки не возвращайте как `Err` из обработчика без реализации `IntoResponse`: `axum` превратит их в пустой `500`. Ответ с понятным кодом и текстом — всегда лучше.

## Примеры

Крейты урока: `axum` 0.8.9, `tokio`, `serde` и `serde_json` (урок 15.1). Команда установки показана один раз.

### Пример 1. Приветствие и счётчик

```console
$ cargo add axum
$ cargo add serde --features derive
$ cargo add tokio --features macros,rt-multi-thread
```

```rust,ignore
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

#[derive(Default)]
struct AppState {
    visits: AtomicUsize,
}

async fn index() -> &'static str {
    "это сервис приветствий"
}

async fn greet(Path(name): Path<String>) -> String {
    format!("привет, {name}!")
}

async fn visits(State(state): State<Arc<AppState>>) -> String {
    let total = state.visits.fetch_add(1, Ordering::Relaxed) + 1;
    format!("визитов: {total}")
}

#[derive(Deserialize)]
struct Greeting {
    name: String,
}

async fn greet_json(Json(greeting): Json<Greeting>) -> Json<Greeting> {
    Json(greeting)
}

#[tokio::main]
async fn main() {
    let state = Arc::new(AppState::default());
    let app = Router::new()
        .route("/", get(index))
        .route("/hello/{name}", get(greet))
        .route("/visits", get(visits))
        .route("/greet", post(greet_json))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("слушаю 127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
```

```console
$ cargo run
слушаю 127.0.0.1:3000

$ curl http://127.0.0.1:3000/hello/anna
привет, anna!
$ curl http://127.0.0.1:3000/visits
визитов: 1
$ curl http://127.0.0.1:3000/visits
визитов: 2
$ curl --data '{"name": "oleg"}' http://127.0.0.1:3000/greet
{"name":"oleg"}
```

Разберите по строкам:

- обработчики — обычные асинхронные функции: их можно тестировать без сети, вызывая с экстракторами вручную (практикум так и делает);
- `Path(name): Path<String>` — кусок `{name}` приходит строкой; нечисловой путь для `Path<u32>` `axum` отклонил бы сам;
- `State(state): State<Arc<AppState>>` — состояние достаётся экстрактором; клонируется указатель, счётчик общий;
- `visits` возвращает `String`, а не `&'static str` — текст зависит от состояния;
- `greet_json` принимает и возвращает `Json<Greeting>`: `serde` с обеих сторон, заголовок `application/json` `axum` ставит сам;
- `{name}` — синтаксис `axum` 0.8; в версиях 0.7 и ниже это было `:name`;
- `.with_state(state)` — после маршрутов: маршрутизатор «со спецификацией» и «с состоянием» — разные типы.

### Пример 2. Список пользователей в памяти

Хранилище — словарь под мьютексом в состоянии; маршруты — просмотр, создание и поиск; ошибки — пары «статус и текст».

```rust,ignore
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Default)]
struct Users {
    by_id: Mutex<HashMap<u32, String>>,
    next_id: Mutex<u32>,
}

#[derive(Deserialize)]
struct NewUser {
    name: String,
}

#[derive(Serialize)]
struct Created {
    id: u32,
    name: String,
}

type AppState = Arc<Users>;

async fn list_users(State(state): State<AppState>) -> Json<Vec<Created>> {
    let by_id = state.by_id.lock().expect("мьютекс свободен");
    let users = by_id
        .iter()
        .map(|(id, name)| Created {
            id: *id,
            name: name.clone(),
        })
        .collect();
    Json(users)
}

async fn create_user(
    State(state): State<AppState>,
    Json(new): Json<NewUser>,
) -> (axum::http::StatusCode, Json<Created>) {
    let mut next_id = state.next_id.lock().expect("мьютекс свободен");
    *next_id += 1;
    let id = *next_id;
    drop(next_id);

    let mut by_id = state.by_id.lock().expect("мьютекс свободен");
    by_id.insert(id, new.name.clone());
    (
        axum::http::StatusCode::CREATED,
        Json(Created { id, name: new.name }),
    )
}

async fn show_user(
    State(state): State<AppState>,
    Path(user_id): Path<u32>,
) -> Result<Json<Created>, (axum::http::StatusCode, String)> {
    let by_id = state.by_id.lock().expect("мьютекс свободен");
    match by_id.get(&user_id) {
        Some(name) => Ok(Json(Created {
            id: user_id,
            name: name.clone(),
        })),
        None => Err((
            axum::http::StatusCode::NOT_FOUND,
            String::from("такого пользователя нет"),
        )),
    }
}

#[tokio::main]
async fn main() {
    let state = Arc::new(Users::default());
    let app = Router::new()
        .route("/users", get(list_users).post(create_user))
        .route("/users/{user_id}", get(show_user))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("слушаю 127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
```

```console
$ cargo run
слушаю 127.0.0.1:3000

$ curl --data '{"name": "anna"}' http://127.0.0.1:3000/users
{"id":1,"name":"anna"}
$ curl --data '{"name": "oleg"}' http://127.0.0.1:3000/users
{"id":2,"name":"oleg"}
$ curl http://127.0.0.1:3000/users
[{"id":1,"name":"anna"},{"id":2,"name":"oleg"}]
$ curl http://127.0.0.1:3000/users/1
{"id":1,"name":"anna"}
$ curl http://127.0.0.1:3000/users/99
такого пользователя нет
```

Разберите по строкам:

- `Users` — состояние целиком: словарь и счётчик номеров под мьютексами; `Arc<Users>` в состоянии, потому что `State` клонируется на каждый запрос;
- `create_user` возвращает пару `(StatusCode::CREATED, Json(..))` — `IntoResponse` умеет пары «статус и тело»; это и есть ответ `201 Created` из урока 16.1;
- два мьютекса берутся по очереди, а не вместе: счётчик отпускается до словаря — так не появляется порядок захвата, из которого рождается взаимная блокировка (урок 11.5);
- `show_user` возвращает `Result<Json<Created>, (StatusCode, String)>`: оба варианта реализуют `IntoResponse`, поэтому обработчик один, а ответ — `200` или `404` с текстом;
- `Path(user_id): Path<u32>` — нечисловой `/users/abc` отклоняет сам `axum`, до обработчика дело не доходит;
- это уже почти REST: маршруты, коды, JSON. База данных вместо словаря — урок 17.3.

## Практика

Задачи — в файле `practice/src/lesson_01.rs`. Проверка — из папки `m17-backend/practice`: `cargo test lesson_01`. В `Cargo.toml` практикума появились `axum`, `serde` и `serde_json`, а тесты запускаются на Tokio и через `tower` — обработчики вызываются напрямую, маршрутизаторы — методом `oneshot`. Сеть не открывается. Задача 5 — со звёздочкой.

### Задача 1. Обработчик приветствия

Напишите `greet(Path(name): Path<String>) -> String` — текст `привет, {name}!`.

**Ожидаемый результат:** вызов `greet(Path(String::from("anna")))` даёт `привет, anna!`; имя с пробелами сохраняется как есть.

**Подсказка:** обработчик — обычная функция: `Path` извлекается образцом в аргументе, вызов — прямой, без сети.

### Задача 2. Счётчик в состоянии

Напишите `visits(State(state): State<Arc<Counter>>) -> String` — структуру `Counter { total: AtomicUsize }` в файле задач: текст `визитов: {n}`, счётчик растёт с каждым вызовом.

**Ожидаемый результат:** два вызова с клонами одного `Arc` дают «визитов: 1» и «визитов: 2»; новое состояние начинает с единицы.

**Подсказка:** экстрактор — `State(state): State<Arc<Counter>>`; `fetch_add` возвращает старое значение, прибавьте единицу.

### Задача 3. Эхо на JSON

Напишите `echo(Json(payload): Json<Echo>) -> Json<Echo>` — структуру `Echo { text: String }` в файле задач: то же значение возвращается в ответе.

**Ожидаемый результат:** `echo(Json(Echo { text: "заметка" }))` даёт `Json` с тем же текстом; два вызова — два одинаковых ответа.

**Подсказка:** типажи `Deserialize` и `Serialize` уже выведены для `Echo`; вызов — прямой: `echo(Json(Echo { .. })).await`.

### Задача 4. Маршрутизатор

Напишите `build_router(state: Arc<Counter>) -> Router`: маршруты `GET /` (текст «это сервис»), `GET /hello/{name}` (задача 1), `GET /visits` (задача 2) со состоянием.

**Ожидаемый результат:** через `tower::ServiceExt::oneshot` запрос `GET /hello/oleg` даёт ответ `200` с текстом «привет, oleg!», запрос `GET /нет` — статус `404` от самого `axum`.

**Подсказка:** `Router` — это `Service`: `router.oneshot(запрос).await` даёт ответ; тело читается `BodyExt::collect`; запрос собирается `Request::builder().uri(..).body(Body::empty())`.

### Задача 5 со звёздочкой. Ошибка как ответ

Напишите `divide(Path(numbers): Path<(u32, u32)>) -> Result<String, (StatusCode, String)>`: частное `a / b`; на деление на ноль — `Err((StatusCode::BAD_REQUEST, "делить на ноль нельзя"))`.

**Ожидаемый результат:** `divide(Path((20, 4)))` — `Ok("5")`; `divide(Path((20, 0)))` — `Err` с кодом `400`; вызывающий превращает оба варианта в ответ через `IntoResponse`.

**Подсказка:** `checked_div`; оба варианта кортежей и строк реализуют `IntoResponse`, поэтому обработчик компилируется без оболочек.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** На чём построен `axum`?

а) на собственной системе промежуточного ПО  
б) на типажах `tower` и движке `hyper`  
в) на `std::net`  
г) на `tokio-rustls`

**2.** Как в `axum` 0.8 пишется путь с параметром?

а) `/users/:id`  
б) `/users/{id}`  
в) `/users/<id>`  
г) `/users(id)`

**3.** Что делает экстрактор `Path<u32>` с нечисловым куском пути?

а) даст `0`  
б) паникует  
в) вернёт строку  
г) `axum` отклонит запрос до обработчика

**4.** Когда вызывается `with_state`?

а) до маршрутов  
б) после маршрутов  
в) внутри обработчика  
г) дважды: до и после

**5.** Почему состояние оборачивают в `Arc`?

а) так требует компилятор  
б) `State` клонируется на каждый запрос, а копия указателя дешевле  
в) без `Arc` нет `Send`  
г) для HTTP/2

**6.** Что вернёт обработчик `async fn h() -> &'static str { "foo" }`?

а) `404`  
б) `500`  
в) `200` с `text/plain`  
г) JSON

**7.** Как добавить разные методы одному адресу?

а) отдельными вызовами `route`  
б) цепочкой `get(h1).post(h2)`  
в) через `match` внутри обработчика  
г) нельзя

**8.** Кто проверяет формат JSON-тела при экстракторе `Json<T>`?

а) обработчик  
б) `axum` — запрос не дойдёт до обработчика при ошибке разбора  
в) `serde` в рантайме обработчика  
г) никто

**9.** Что даёт `axum::serve(listener, app)`?

а) только слушание порта  
б) полный запуск: соединения, движок, вызов службы  
в) пул соединений  
г) TLS

**10.** Открытый вопрос. В каркасе из урока 16.6 параметры вставлялись в расширения запроса, а в `axum` их достаёт `Path`. Сравните два подхода: что видит обработчик, кто отвечает за ошибку разбора, как это проверяется тестами — и почему совпадение решений не случайно.

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `Router::new().route("/p", get(h))` | маршрут: адрес и метод |
| `.get(h1).post(h2)` | разные методы одному адресу |
| `axum::serve(listener, app).await` | запуск: соединения, движок, служба |
| `Path<u32>`, `Path<(u32, u32)>` | куски пути `{id}`; нечисловой — `400` самим `axum` |
| `Query<T>` | параметры после `?` |
| `Json<T>` | тело как структура `serde` |
| `State<T>` + `.with_state(значение)` | состояние приложения; клонируется на запрос |
| `&str`, `String`, `Json(..)`, `(StatusCode, ..)` | ответы через `IntoResponse` |
| `.nest("/api", подприложение)` | вложенные маршрутизаторы |

### Что вы теперь умеете

- [ ] собирать приложение на `axum` и запускать его `axum::serve`;
- [ ] описывать маршруты с параметрами `{id}` и цепочками методов;
- [ ] извлекать путь, запрос и JSON-тело экстракторами;
- [ ] давать обработчикам общее состояние и возвращать ответы разных видов;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Крейт | [`axum`](https://docs.rs/axum/latest/axum/) · [`Router`](https://docs.rs/axum/latest/axum/routing/struct.Router.html) · [`serve`](https://docs.rs/axum/latest/axum/serve/fn.serve.html) |
| Экстракторы | [обзор](https://docs.rs/axum/latest/axum/extract/index.html) · [`Path`](https://docs.rs/axum/latest/axum/extract/struct.Path.html) · [`Query`](https://docs.rs/axum/latest/axum/extract/struct.Query.html) · [`State`](https://docs.rs/axum/latest/axum/extract/struct.State.html) |
| Данные и ответы | [`Json`](https://docs.rs/axum/latest/axum/struct.Json.html) · [`IntoResponse`](https://docs.rs/axum/latest/axum/response/trait.IntoResponse.html) |
| Ошибки и слои | [модель ошибок](https://docs.rs/axum/latest/axum/error_handling/index.html) · [промежуточное ПО](https://docs.rs/axum/latest/axum/middleware/index.html) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — у `axum` нет собственной системы слоёв: маршрутизация поверх `tower::Service` и движка `hyper`, поэтому готовые слои работают и здесь (уроки 16.5 и 17.1).

**2.** б) — с версии 0.8 параметр пути пишется в фигурных скобках: `/users/{id}`; в 0.7 было двоеточие.

**3.** г) — экстрактор не удался — запрос не доходит до обработчика: `axum` сам отвечает `400` или `422` с описанием.

**4.** б) — маршрутизатор без состояния и со состоянием — разные типы; `with_state` переводит одно в другое и вызывается после маршрутов.

**5.** б) — `State` клонируется на каждый запрос; `Arc` делает эту копию дешёвой, а данные остаются общими (урок 7.3).

**6.** в) — `&'static str` реализует `IntoResponse`: `200 OK` с `text/plain; charset=utf-8`.

**7.** б) — методы наращиваются цепочкой на одном маршруте: `route("/users", get(list).post(create))`.

**8.** б) — экстрактор `Json` разбирает тело до обработчика; ошибка разбора — готовый ответ `400`/`422`.

**9.** б) — `axum::serve` делает всё, что в Модуле 16 мы собирали руками: принимает соединения, запускает движок и вызывает службу на каждый запрос.

**10.** Развёрнутый ответ. В каркасе урока 16.6 маршрутизатор сам собирал пары «имя, значение» и вставлял их в расширения запроса; обработчик читал `extensions().get::<Params>()` и сам решал, что делать с типом. В `axum` та же передача спрятана за экстрактором: `Path<u32>` заявляет тип, фреймворк находит куски пути, разбирает их и — при неудаче — отвечает клиенту `400`/`422` до вызова обработчика. Совпадение не случайно: обе библиотеки строятся на одном типаже `Service` и одной идее «данные едут рядом с запросом» — расширения у `hyper` и экстракторы у `axum` — это два уровня удобства над одним механизмом. Тесты в обоих случаях не нуждаются в сети: каркас проверялся на `Request<Full<Bytes>>` через обобщение по телу, а обработчики `axum` и вовсе обычные функции — их вызывают с экстракторами напрямую, что и делает практикум этого урока.

</details>
