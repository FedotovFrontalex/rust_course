# 17.2. Архитектура приложения

**Модуль:** 17. Бэкенд на Rust · **Урок 2 из 8**  
**Предыдущий урок:** [17.1. Axum](01-axum.md) · **Следующий:** [17.3. Базы данных](03-databases.md)

## Цель урока

После этого урока вы сможете:

- разделять приложение на слои: обработчики, сервисы и хранилища;
- давать каждому слою свой тип ошибок и превращать их в HTTP-ответы;
- внедрять зависимости через типажи, чтобы тесты подменяли хранилище без сети;
- объяснять, почему `axum` настаивает на ответе вместо ошибки.

## Теория

### Три слоя

Обработчик из урока 17.1 делает всё сразу: читает запрос, правит данные, отвечает. С ростом приложения такой файл превращается в кашу, которую нельзя ни протестировать, ни переиспользовать. Привычное разделение — три слоя:

| Слой | Что делает | Знает о сети? |
|---|---|---|
| обработчик (`axum`) | разбирает запрос, зовёт сервис, собирает ответ | да |
| сервис | правила предметной области: «нельзя дважды удалить» | нет |
| хранилище (репозиторий) | куда и как сохраняются данные | нет |

Стрелки идут вниз: обработчик зовёт сервис, сервис — хранилище. Хранилище ничего не знает ни о HTTP, ни о сервисе; сервис — о `axum`. Поэтому сервис и хранилище тестируются обычными тестами без сети, а обработчик остаётся тонким — в идеале он не длиннее перевода одного вызова в ответ.

Границей слоёв служат свои типы: хранилище возвращает `Option<User>`, сервис — `Result<User, ServiceError>`, обработчик — `impl IntoResponse`. Тип ошибки каждого слоя о его месте в жизни.

### Ошибки: у каждого слоя свои

Сервис не должен возвращать HTTP-коды — это язык обработчика. Сервис возвращает предметные ошибки:

```rust,ignore
#[derive(Debug)]
pub enum UserError {
    NotFound,
    AlreadyExists,
    Storage(StorageError),
}
```

Блок помечен `ignore`: это фрагмент функции; полный проект — в примере 1.

Обработчик реализует для этой ошибки типаж `IntoResponse` — и тогда `Err(error)` в обработчике превращается в ответ с кодом и текстом. Модель ошибок `axum` делает это безопасным по построению: службы должны иметь тип ошибки `Infallible` — «не бывает», — поэтому любая ошибка, дошедшая до каркаса, обязана быть уже превращённой в ответ. Документация формулирует это так: ошибки `StatusCode::NOT_FOUND` из обработчика — не «сбои», а обычные ответы, потому что они умеют `IntoResponse`. Настоящие сбои — соединение с базой, отравленный мьютекс — идут в журнал, а клиенту говорят `500` без подробностей.

### Внедрение зависимостей

Сервису нужно хранилище — но какое именно, сервис решать не должен. Зависимость внедряют через типаж:

```rust,ignore
pub trait UserStore: Send + Sync {
    fn find(&self, id: u32) -> Result<Option<User>, StorageError>;
    fn insert(&self, name: String) -> Result<User, StorageError>;
}

pub struct UserService<S: UserStore> {
    store: S,
}
```

Блок помечен `ignore`: это фрагмент функции.

- в приложении `S` — настоящая база (урок 17.3);
- в тестах — хранилище в `HashMap` или даже всегда падающее: сервис проверяется на любых сценариях без сети;
- обработчик получает `Arc<UserService<…>>` в состоянии `State` — приём из урока 17.1.

Это то же «сеть за типажом», что в проекте Модуля 12: интерфейс на границе, реализации по обе стороны.

> **Почему так устроено.** `?` в обработчике работает только с ошибками, умеющими `IntoResponse`. Поэтому направление преобразования строгое: хранилище даёт `StorageError`, сервис оборачивает его в `UserError::Storage`, обработчик превращает `UserError` в ответ с кодом. Каждый слой говорит на своём языке и переводит на язык соседа.

## Примеры

Крейты — из урока 17.1: `axum`, `serde`, `tokio`. Команда установки показана один раз.

### Пример 1. Сервис и хранилище в памяти

Библиотека из трёх слоёв: хранилище-типаж, сервис с правилами, обработчики на `axum`.

```console
$ cargo add axum serde --features serde/derive
$ cargo add tokio --features macros,rt-multi-thread
```

```rust,ignore
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub enum StorageError {
    Missing(u32),
}

pub trait UserStore: Send + Sync {
    fn find(&self, id: u32) -> Result<Option<String>, StorageError>;
    fn insert(&self, name: String) -> Result<u32, StorageError>;
}

#[derive(Default)]
pub struct MemoryStore {
    users: Mutex<HashMap<u32, String>>,
    next_id: Mutex<u32>,
}

impl UserStore for MemoryStore {
    fn find(&self, id: u32) -> Result<Option<String>, StorageError> {
        let users = self.users.lock().expect("мьютекс свободен");
        Ok(users.get(&id).cloned())
    }

    fn insert(&self, name: String) -> Result<u32, StorageError> {
        let mut next_id = self.next_id.lock().expect("мьютекс свободен");
        *next_id += 1;
        let id = *next_id;
        drop(next_id);

        let mut users = self.users.lock().expect("мьютекс свободен");
        users.insert(id, name);
        Ok(id)
    }
}

#[derive(Debug)]
pub enum UserError {
    NotFound(u32),
    Storage(StorageError),
}

pub struct UserService<S: UserStore> {
    store: S,
}

impl<S: UserStore> UserService<S> {
    pub fn new(store: S) -> Self {
        UserService { store }
    }

    pub fn get(&self, id: u32) -> Result<String, UserError> {
        self.store.find(id)?.ok_or(UserError::NotFound(id))
    }

    pub fn create(&self, name: String) -> Result<u32, UserError> {
        self.store.insert(name).map_err(UserError::Storage)
    }
}

#[derive(Deserialize)]
struct NewUser {
    name: String,
}

#[derive(Serialize)]
struct UserView {
    id: u32,
    name: String,
}

impl axum::response::IntoResponse for UserError {
    fn into_response(self) -> axum::response::Response {
        let (status, text) = match self {
            UserError::NotFound(id) => (StatusCode::NOT_FOUND, format!("пользователя {id} нет")),
            UserError::Storage(error) => {
                println!("сбой хранилища: {error:?}");
                (StatusCode::INTERNAL_SERVER_ERROR, String::from("сбой"))
            }
        };
        (status, text).into_response()
    }
}

async fn show_user(
    State(service): State<Arc<UserService<MemoryStore>>>,
    Path(user_id): Path<u32>,
) -> Result<Json<UserView>, UserError> {
    let name = service.get(user_id)?;
    Ok(Json(UserView { id: user_id, name }))
}

async fn create_user(
    State(service): State<Arc<UserService<MemoryStore>>>,
    Json(new): Json<NewUser>,
) -> Result<(StatusCode, Json<UserView>), UserError> {
    let id = service.create(new.name.clone())?;
    Ok((
        StatusCode::CREATED,
        Json(UserView {
            id,
            name: new.name,
        }),
    ))
}

#[tokio::main]
async fn main() {
    let service = Arc::new(UserService::new(MemoryStore::default()));
    let app = Router::new()
        .route("/users/{user_id}", get(show_user))
        .route("/users", post(create_user))
        .with_state(service);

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
$ curl http://127.0.0.1:3000/users/1
{"id":1,"name":"anna"}
$ curl http://127.0.0.1:3000/users/99
пользователя 99 нет
```

Разберите по строкам:

- `UserStore` — типаж хранилища: два метода и ошибки `StorageError`; ни слова про HTTP;
- `MemoryStore` — одна из реализаций: словарь под мьютексами, счётчик номеров;
- `UserService<S: UserStore>` — сервис с правилами; он знает типаж, а не конкретное хранилище;
- `UserError` — язык сервиса: `NotFound(u32)` и `Storage(..)`; HTTP-кодов здесь нет;
- реализация `IntoResponse` для `UserError` — мост в HTTP: `NotFound` даёт `404` с текстом, сбой хранилища — `500` и запись в журнал, а подробности клиенту не уходят;
- обработчики тонкие: один вызов сервиса и `?` — `UserError` сам превращается в ответ;
- `State<Arc<UserService<MemoryStore>>>` — зависимость внедрена через состояние `axum`;
- замена `MemoryStore` на настоящий тип из урока 17.3 не меняет ни сервис, ни тесты сервиса.

## Практика

Задачи — в файле `practice/src/lesson_02.rs`. Проверка — из папки `m17-backend/practice`: `cargo test lesson_02`. Крейты урока — `axum`, `serde` и `tokio`: слои и ошибки живут без сети. Задача 5 — со звёздочкой.

### Задача 1. Хранилище-типаж

Напишите структуру `MemoryNotes { notes: Mutex<HashMap<u32, String>>, next_id: Mutex<u32> }` и реализацию типажа `NoteStore` из файла задач: `add` присваивает номер и сохраняет заметку, `get` возвращает `Option<String>`.

**Ожидаемый результат:** после `add("первая")` метод `get(1)` даёт `Some("первая")`; `get(2)` — `None`; две заметки получают номера 1 и 2.

**Подсказка:** мьютексы берутся по очереди, как в примере 1; `?` в `Option` — короткий путь до `None`.

### Задача 2. Сервис с правилами

Напишите `NoteService<S: NoteStore>` с методами `create(text: String) -> Result<u32, NoteError>` и `get(id: u32) -> Result<String, NoteError>`; правила: пустая заметка — `NoteError::Empty`, несуществующий номер — `NoteError::NotFound(u32)`.

**Ожидаемый результат:** `create("текст")` — `Ok(1)`; `create("")` — `Err(Empty)`; `get(9)` — `Err(NotFound(9))`.

**Подсказка:** `text.trim().is_empty()` — проверка до обращения к хранилищу; пустое — не сохраняется вовсе.

### Задача 3. Ошибка в ответ

Реализуйте `IntoResponse` для `NoteError`: `Empty` — `400` и текст «заметка пуста», `NotFound(id)` — `404` и «заметки {id} нет».

**Ожидаемый результат:** оба варианта превращаются в кортежи «статус, текст» в `into_response`; статус — `StatusCode::BAD_REQUEST` и `NOT_FOUND`.

**Подсказка:** `(StatusCode, String).into_response()`; образцы перечисления по вариантам.

### Задача 4. Обработчик через сервис

Напишите `show(State(service), Path(id))` — обработчик, который зовёт `NoteService::get` и возвращает `Result<String, NoteError>`: `Ok` — текст заметки, `Err` — ответ через задачу 3.

**Ожидаемый результат:** вызов обработчика с сервисом на задаче 1: существующий номер — текст, несуществующий — ошибка, которую `IntoResponse` превращает в `404`.

**Подсказка:** `State(service): State<Arc<NoteService<MemoryNotes>>>`; `?` в обработчике работает, потому что `NoteError` умеет `IntoResponse`.

### Задача 5 со звёздочкой. Падающее хранилище

Напишите `BrokenStore` — реализацию `NoteStore`, у которой оба метода всегда дают `Err(StorageError::Down)`, и тест: сервис над `BrokenStore` отвечает `NoteError::Storage(..)`, а `IntoResponse` даёт `500`.

**Ожидаемый результат:** `create("текст")` над `BrokenStore` — `Err(NoteError::Storage(_))`; в ответе — `StatusCode::INTERNAL_SERVER_ERROR`.

**Подсказка:** реализация типажа с `todo!` не нужна — просто верните ошибку; сервис менять нельзя: он не знает, что хранилище сломано, — это и есть смысл границы.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что делает слой сервиса?

а) разбирает HTTP-заголовки  
б) хранит правила предметной области, не зная про HTTP  
в) рисует интерфейс  
г) шифрует соединение

**2.** Какой тип ошибки возвращает сервис?

а) `StatusCode`  
б) свой предметный тип, например `UserError`  
в) строку с HTTP-кодом  
г) ничего — сервис не падает

**3.** Как ошибки сервиса превращаются в ответы?

а) обработчик реализует `IntoResponse` для ошибки  
б) сервис сам возвращает `StatusCode`  
в) ошибки молча глотаются  
г) каждый обработчик печатает текст вручную

**4.** Почему хранилище внедряют через типаж?

а) так быстрее  
б) чтобы тесты подменяли хранилище без сети и базы  
в) чтобы типажи работали в HTTP/2  
г) из-за требований `serde`

**5.** Что делает `axum` с ошибкой, у которой нет `IntoResponse`?

а) превращает в `404`  
б) такое не скомпилируется: службы должны иметь `Infallible`  
в) печатает в журнал  
г) возвращает `500`

**6.** `Err(StatusCode::NOT_FOUND)` из обработчика — это…

а) сбой сервера  
б) обычный ответ: у `StatusCode` есть `IntoResponse`  
в) утечка памяти  
г) соединение закрывается

**7.** Куда уходят подробности внутреннего сбоя?

а) клиенту в текст ответа  
б) в журнал, клиенту — общий текст и код `500`  
в) в заголовки  
г) никуда

**8.** Почему обработчик должен быть тонким?

а) так короче файл  
б) вся логика живёт в сервисах, которые тестируются без сети  
в) `axum` запрещает длинные функции  
г) для совместимости с `serde`

**9.** Мьютексы хранилища берутся…

а) оба сразу  
б) в любом порядке  
в) по очереди, чтобы не создать взаимную блокировку  
г) никогда

**10.** Открытый вопрос. В приложении появляется правило «заметку нельзя удалить, если она закреплена». Опишите, в какой слой ложится правило, какие новые варианты ошибки понадобятся, как их превращать в коды состояния и как проверить правило тестом без сети и без базы.

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `trait UserStore: Send + Sync` | граница хранилища: методы без HTTP |
| `UserService<S: UserStore>` | сервис с правилами над любым хранилищем |
| `UserError::NotFound(..)`, `::Storage(..)` | язык сервиса — предметные ошибки |
| `impl IntoResponse for UserError` | мост ошибок в коды состояния |
| `Result<.., UserError>` в обработчике | `?` работает: ошибка сама становится ответом |
| `State<Arc<UserService<..>>>` | зависимость внедрена через состояние `axum` |
| `Infallible` у служб `axum` | ошибки обязаны превращаться в ответы |
| подробности сбоя | в журнал; клиенту — `500` без деталей |

### Что вы теперь умеете

- [ ] разделять приложение на обработчики, сервисы и хранилища;
- [ ] заводить свой тип ошибок на слой и переводить его в HTTP-ответы;
- [ ] внедрять зависимости через типажи и подменять их в тестах;
- [ ] объяснять модель ошибок `axum` и роль `Infallible`;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Модель ошибок | [error_handling](https://docs.rs/axum/latest/axum/error_handling/index.html) |
| Ответы и ошибки | [`IntoResponse`](https://docs.rs/axum/latest/axum/response/trait.IntoResponse.html) |
| Состояние и внедрение | [`State`](https://docs.rs/axum/latest/axum/extract/struct.State.html) · [состояние в документации `axum`](https://docs.rs/axum/latest/axum/extract/index.html) |
| Типажи и объекты | [`Send` и `Sync`](https://doc.rust-lang.org/std/marker/index.html) · [`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — сервис знает правила предметной области и не знает ни HTTP, ни способа хранения; сеть — дело обработчика.

**2.** б) — предметная ошибка сервиса: `NotFound`, `AlreadyExists`, обёртка сбоя хранилища; HTTP-коды — язык следующего слоя.

**3.** а) — реализация `IntoResponse` для ошибки сервиса: обработчик возвращает `Err`, фреймворк вызывает `into_response()`.

**4.** б) — типаж отделяет интерфейс от реализации: тест подставляет хранилище в памяти, приложение — настоящую базу из урока 17.3.

**5.** б) — модель ошибок `axum` требует, чтобы все службы имели тип ошибки `Infallible`; ошибка обязана быть превращённой в ответ раньше.

**6.** б) — у `StatusCode` есть `IntoResponse`, поэтому `Err(код)` — обычный ответ клиенту, а не сбой сервера.

**7.** б) — клиенту нужен понятный код и короткий текст; трассировка сбоя — в журнал, откуда её забирает разработчик.

**8.** б) — тонкий обработчик — перевод запроса в вызов сервиса; сервис и хранилище тестируются без сети и быстрее.

**9.** в) — два мьютекса, взятых в одном порядке во всех путях, не образуют цикла ожидания; в примере счётчик отпускается до словаря.

**10.** Развёрнутый ответ. Правило — в сервис: метод `remove(id)` сначала читает заметку и её признак закрепления из хранилища, и при закреплении возвращает `NoteError::Pinned` — новый вариант предметной ошибки. В `IntoResponse` для него — `409 Conflict` с текстом «сначала снимите закрепление»; сбой хранилища по-прежнему `500` в журнал. Тест: сервис над `MemoryNotes` из задачи 1, одна закреплённая заметка; вызов `remove` даёт `Err(Pinned)`, а `into_response()` — статус `409`. Ни сети, ни базы не понадобилось — граница слоёв именно для этого.

</details>
