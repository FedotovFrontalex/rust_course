# 21.5. Браузерное API

**Модуль:** 21. WebAssembly · **Урок 5 из 8**  
**Предыдущий урок:** [21.4. Обмен данными](04-data-exchange.md) · **Следующий:** [21.6. Фреймворки](06-frameworks.md)

## Цель урока

После этого урока вы сможете:

- ходить по DOM из Rust: окно → документ → элемент;
- подписываться на события типаж-объектами и объяснять, кто держит замыкание;
- управлять временем жизни `ScopedClosure` и объяснять, что происходит при `Drop` и `forget`;
- делать HTTP-запросы `fetch`-ом и хранить данные в `localStorage`.

## Теория

### DOM через web-sys

Маршрут к странице — цепочка из урока 21.3: `web_sys::window()` → `document()` → поиск элемента:

```rust,ignore
let window = web_sys::window().expect("окно");
let document = window.document().expect("документ");
let heading = document
    .get_element_by_id("title")
    .expect("элемент #title");
heading.set_text_content(Some("готово"));
```

Каждый шаг возвращает `Option` или `Result`: страницы без этого элемента — честная ошибка, а не `unwrap`-паника (урок 4.5). Методы элементов — те же имена, что в JS: `set_text_content`, `set_attribute`, `append_child` — обёртки сгенерированы из спецификации WebIDL крейтом `web-sys` 0.3.107.

### События: кто держит замыкание

Подписка на событие принимает типаж-объект: `add_event_listener_with_callback("click", &замыкание)`. Замыкание — это `ScopedClosure<'a, T>` (в wasm-bindgen 0.2.130) — гард, который держит Rust-замыкание и зарегистрированный в JS обработчик. Варианты создания:

| Конструктор | Что держит | Время жизни |
|---|---|---|
| `Closure::wrap(Box<dyn FnMut(..)>)` | владеет замыканием, `'static` | алиас `ScopedClosure<'static, ..>` — для обратной совместимости |
| `ScopedClosure::own(..)` | владеет замыканием | статическое |
| `ScopedClosure::borrow(..)` / `borrow_mut(..)` | заимствует данные | гардовский: не переживёт заимствованное |

Правило владения — то же, что у RAII-гардов (урок 20.3): JS-ссылка валидна, пока жив Rust-гард. При `Drop` замыкание инвалидируется, и последующий вызов из JS бросает исключение с сообщением «closure invoked recursively or after being dropped». Гард кладут туда, где он проживёт нужное время: в структуру состояния или в `thread_local` — как в примере ниже.

`forget(self)` — отдать владение JS навсегда: замыкание живёт до перезагрузки страницы, Rust о нём забывает. Только для `'static` замыканий: заимствованное после конца заимствования стало бы висячим.

Паники внутри замыканий по умолчанию ловятся и превращаются в JS-исключения (при `panic = "unwind"`); варианты `.._aborting` не ловят — для горячих путей без обработки (урок 18.5).


### `fetch` и `localStorage`

HTTP-запросы — `window.fetch(url)`: возвращается промис, который Rust ждёт асинхронно. Промисы JS становятся фьючерсами крейтом `wasm-bindgen-futures` (версия сверена с crates.io: 0.4.80); асинхронный код запускается `spawn_local` — без Tokio, рантайм здесь — сам браузер:

```rust,ignore
wasm_bindgen_futures::spawn_local(async move {
    let response = window.fetch_with_str("api.example.ru/data")
        .expect("запуск запроса")
        .await
        .expect("ответ");
    // разбор ответа — через JsValue и web-sys
});
```

Хранилище страницы — `localStorage`: `window.local_storage()?` даёт `Option<Storage>`, а методы `get_item`/`set_item` возвращают `Option<String>` и `Result` — «нет значения» и «ошибка хранилища» различаются типами:

```rust,ignore
let storage = window.local_storage()?.expect("хранилище");
storage.set_item("последний", "значение")?;
let saved = storage.get_item("последний")?; // Option<String>
```

Лимит хранилища — несколько мегабайт на источник; для больших данных — сервер или IndexedDB (за рамками курса).

> **Запомните.** DOM — цепочка `window → document → элемент`; события — гарды `ScopedClosure`, которые нельзя ронять раньше времени; `fetch` ждут `spawn_local`-ом; `localStorage` различает «нет значения» и «ошибка» типами.

## Примеры

Крейты урока: `wasm-bindgen` 0.2.130, `wasm-bindgen-futures` 0.4.80, `web-sys` 0.3.107 с фичами. Манифест и установка показаны один раз.

### Пример 1. Счётчик кликов с гардом замыкания

```toml
[dependencies]
wasm-bindgen = "0.2"

[dependencies.web-sys]
version = "0.3"
features = ["Window", "Document", "Element", "HtmlElement", "EventTarget"]
```

```rust,ignore
//! Счётчик: гард замыкания живёт в thread_local.

use std::cell::{Cell, RefCell};
use wasm_bindgen::prelude::*;

thread_local! {
    static CLICKS: Cell<u32> = Cell::new(0);
    static ON_CLICK: RefCell<Option<ScopedClosure<dyn FnMut()>>> = RefCell::new(None);
}

#[wasm_bindgen]
pub fn start() {
    let window = web_sys::window().expect("окно");
    let document = window.document().expect("документ");
    let button = document
        .get_element_by_id("add")
        .expect("кнопка #add");

    let closure = Closure::wrap(Box::new(|| {
        CLICKS.with(|clicks| {
            clicks.set(clicks.get() + 1);
            let value = clicks.get();
            let window = web_sys::window().expect("окно");
            let document = window.document().expect("документ");
            document
                .get_element_by_id("count")
                .expect("счётчик")
                .set_text_content(Some(&value.to_string()));
        });
    }) as Box<dyn FnMut()>);

    button
        .add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())
        .expect("подписка");

    ON_CLICK.with(|guard| *guard.borrow_mut() = Some(closure));
}
```

```html
<!-- index.html -->
<button id="add">+1</button>
<p id="count">0</p>
```

Разберите по строкам:

- `thread_local!` — состояние страницы: счётчик и гард замыкания;
- `Closure::wrap(Box<dyn FnMut()>)` — владеющее замыкание (алиас `ScopedClosure<'static, ..>`); `FnMut` — замыкание меняет счётчик;
- `as_ref().unchecked_ref()` — ссылка на замыкание как на JS-функцию для подписки;
- гард сохраняется в `ON_CLICK`: живёт до конца страницы — если его уронить, клики бросили бы «closure invoked recursively or after being dropped»;
- мутация из замыкания — через `thread_local` и `Cell`/`RefCell`: DOM-контекст однопоточный (уроки 8.3 и 11.4).

### Пример 2. `fetch` и `localStorage` вместе

```toml
[dependencies]
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"

[dependencies.web-sys]
version = "0.3"
features = ["Window", "Request", "Response", "Storage"]
```

```rust,ignore
//! Загрузка данных и кэш последнего ответа.

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[wasm_bindgen]
pub fn load_notes(url: String) {
    spawn_local(async move {
        let window = web_sys::window().expect("окно");
        let response = window
            .fetch_with_str(&url)
            .expect("запуск запроса")
            .await
            .expect("ответ");

        if response.ok() {
            let storage = window
                .local_storage()
                .expect("хранилище")
                .expect("доступно");
            let _ = storage.set_item("последний-адрес", &url);
            let saved = storage.get_item("последний-адрес").expect("чтение");
            web_sys::console::log_1(&format!("сохранено: {saved:?}").into());
        }
    });
}
```

Разберите по строкам:

- `spawn_local` — асинхронный блок на рантайме браузера: без Tokio (уроки 12.2–12.3 здесь не нужны);
- `fetch_with_str(..).await` — промис JS как фьючерс: ответ приходит в Rust;
- `response.ok()` — статус проверяется явно: сеть может отказать в момент исполнения (урок 4.6);
- `localStorage`: `set_item` — `Result`, `get_item` — `Result<Option<String>>`: «нет значения» и «ошибка хранилища» различаются типами;
- `log_1(&формат.into())` — `console.log` через `web-sys`: один аргумент как `JsValue`.


## Практика

Задачи — в файле `practice/src/lesson_05.rs`. Проверка — из папки `m21-wasm/practice`: `cargo test lesson_05`. Крейты — стандартная библиотека. Задача 5 — со звёздочкой.

### Задача 1. Цепочка DOM

Напишите `element_chain(id: &str) -> String`: путь поиска элемента — `window.document.get_element_by_id("{id}")`.

**Ожидаемый результат:** `element_chain("title")` — `"window.document.get_element_by_id(\"title\")"`.

**Подсказка:** `format!` с экранированными кавычками вокруг идентификатора.

### Задача 2. Событие по имени

Напишите `listener_event(event: &str) -> &'static str`: `"click"` — `"нажатие мыши"`, `"input"` — `"ввод текста"`, `"submit"` — `"отправка формы"`, прочие — `"неизвестное событие"`.

**Ожидаемый результат:** `listener_event("input")` — `"ввод текста"`; `listener_event("hover")` — `"неизвестное событие"`.

**Подсказка:** `match event` с образцами строк.

### Задача 3. Время жизни замыкания

Напишите `closure_risk(mode: &str) -> &'static str`: `"own"` — `"гард владеет: JS-ссылка валидна, пока жив"`, `"borrow"` — `"гард заимствует: не переживёт данные"`, `"forget"` — `"владение отдано JS навсегда"`, `"dropped"` — `"вызовы после Drop: closure invoked recursively or after being dropped"`, прочие — `"неизвестный режим"`.

**Ожидаемый результат:** `closure_risk("dropped")` — `"вызовы после Drop: closure invoked recursively or after being dropped"`; `closure_risk("magic")` — `"неизвестный режим"`.

**Подсказка:** `match mode` с образцами строк.

### Задача 4. Чтение хранилища

Напишите `storage_get(key: &str) -> String`: путь чтения `localStorage` — `localStorage.getItem("{key}")`.

**Ожидаемый результат:** `storage_get("последний")` — `"localStorage.getItem(\"последний\")"`.

**Подсказка:** `format!` с экранированными кавычками.

### Задача 5 со звёздочкой. Цепочка fetch

Напишите `fetch_steps(url: &str, steps: &[&str]) -> String`: запрос и обработчики — `fetch("{url}")`, затем `.then(этап)` на каждый шаг.

**Ожидаемый результат:** `fetch_steps("api.ru", &["json", "render"])` — `"fetch(\"api.ru\").then(json).then(render)"`; без шагов — `"fetch(\"api.ru\")"`.

**Подсказка:** начните строку `format!("fetch(\"{url}\")")`, затем `push_str(".then(..)")` в цикле.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Как из Rust найти элемент страницы?

а) `window → document → get_element_by_id`  
б) глобальный поиск  
в) `fetch`  
г) никак

**2.** Что такое `ScopedClosure`?

а) структура страницы  
б) гард Rust-замыкания, переданного в JS  
в) промис  
г) хранилище

**3.** Что происходит с JS-ссылкой при `Drop` гарда?

а) замыкание продолжает работать  
б) вызовы бросают исключение: closure invoked recursively or after being dropped  
в) замыкание удаляется сразу из JS  
г) ничего

**4.** Что делает `forget(self)`?

а) логирует замыкание  
б) отдаёт владение JS навсегда — только для `'static`  
в) удаляет обработчик  
г) клонирует замыкание

**5.** Что происходит с паникой внутри замыкания по умолчанию?

а) рвёт страницу  
б) ловится и превращается в JS-исключение при `panic = "unwind"`  
в) игнорируется  
г) завершает браузер

**6.** Что возвращают варианты `.._aborting`?

а) то же, что обычные  
б) замыкания без ловли паник  
в) ошибки  
г) строки

**7.** Как дождаться ответа `fetch` в Rust?

а) циклом  
б) `.await` в `spawn_local`: промис JS — фьючерс wasm-bindgen-futures  
в) через таймер  
г) никак

**8.** Что возвращает `get_item` хранилища?

а) `String`  
б) `Result<Option<String>>`: «нет значения» и «ошибка» различаются  
в) `JsValue`  
г) панику

**9.** Почему состояние страницы удобно держать в `thread_local`?

а) DOM-контекст однопоточный, глобальный доступ безunsafe  
б) быстрее  
в) требует Tokio  
г) так делает Vite

**10.** Открытый вопрос. Кнопка «Обновить» должна тянуть данные fetch-ом, показывать их на странице и запоминать последний адрес в localStorage. Опишите: подписку на клик через гарды, асинхронную обработку ответа, обработку отказа сети и разбор «нет значения» в хранилище.


## Итоги

### Шпаргалка

| API | Что делает |
|---|---|
| `web_sys::window()` → `document()` | вход в DOM |
| `get_element_by_id(..)` | поиск элемента: `Option` |
| `set_text_content(Some(..))` | запись текста |
| `add_event_listener_with_callback` | подписка типаж-объектом |
| `Closure::wrap(Box<dyn FnMut>)` | владеющее замыкание = `ScopedClosure<'static>` |
| `ScopedClosure::own / borrow / borrow_mut` | владение / заимствование |
| `Drop` гарда | JS-вызовы бросают «closure invoked recursively or after being dropped» |
| `forget(self)` | владение отдано JS навсегда, только `'static` |
| паники в замыкании | ловятся в JS-исключения при unwind; `.._aborting` — нет |
| `fetch_with_str(..).await` | промис как фьючерс: wasm-bindgen-futures 0.4.80 |
| `spawn_local` | асинхронность на рантайме браузера, без Tokio |
| `localStorage`: `get_item` | `Result<Option<String>>` |

### Что вы теперь умеете

- [ ] ходить по DOM и честно обрабатывать `Option`/`Result` на каждом шаге;
- [ ] подписываться на события и держать гарды замыканий столько, сколько нужно;
- [ ] объяснять, что происходит при `Drop` и `forget` замыкания;
- [ ] делать HTTP-запросы `fetch`-ом и хранить данные в `localStorage`;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Замыкания и их время жизни | [wasm-bindgen: closure module](https://docs.rs/wasm-bindgen/latest/wasm_bindgen/closure/index.html) |
| Тип `ScopedClosure` | [`ScopedClosure`](https://docs.rs/wasm-bindgen/latest/wasm_bindgen/closure/struct.ScopedClosure.html) |
| Алиас `Closure` | [`Closure<'static>`](https://docs.rs/wasm-bindgen/latest/wasm_bindgen/closure/type.Closure.html) |
| Асинхронные промисы | [`wasm-bindgen-futures`](https://docs.rs/wasm-bindgen-futures/latest/wasm_bindgen_futures/) |
| Браузерное API | [`web-sys`](https://docs.rs/web-sys/latest/web_sys/) |
| RAII-гарды | [урок 20.3 «Идиомы языка»](../m20-architecture/03-idioms.md) |

---

<details><summary>Ответы на тест</summary>

**1.** а) — цепочка `web_sys::window()` → `document()` → `get_element_by_id(..)`: каждый шаг — `Option`/`Result`, обработка без `unwrap` (уроки 21.5 и 4.5).

**2.** б) — `ScopedClosure<'a, T>` — гард Rust-замыкания, переданного в JS: JS-ссылка валидна, пока жив гард (урок 21.5).

**3.** б) — при `Drop` замыкание инвалидируется; последующий вызов из JS бросает «closure invoked recursively or after being dropped» — сообщение зафиксировано в документации wasm-bindgen (урок 21.5).

**4.** б) — `forget(self)` — то же, что `mem::forget`: владение отдано JS навсегда; доступно только `'static`-замыканиям — заимствованное стало бы висячим (уроки 21.5 и 20.3).

**5.** б) — по умолчанию паника ловится и превращается в JS-исключение при `panic = "unwind"`; модуль продолжает работать (уроки 21.5 и 18.5).

**6.** б) — варианты `.._aborting` не ловят паники — для путей, где обработка не нужна и накладные расходы лишние (уроки 21.5 и 18.5).

**7.** б) — промис JS — фьючерс крейтом wasm-bindgen-futures: `.await` внутри `spawn_local`, рантайм — браузер, без Tokio (уроки 21.5 и 12.3).

**8.** б) — `get_item` возвращает `Result<Option<String>>`: ошибка хранилища и «значения нет» различаются типами (уроки 21.5 и 4.5).

**9.** а) — DOM-контекст однопоточный: `thread_local` даёт глобальный доступ без `unsafe` и без блокировок (уроки 21.5, 8.3 и 11.4).

**10.** Развёрнутый ответ. Подписка: `Closure::wrap(Box::new(move || { spawn_local(async move { .. }) }) as Box<dyn FnMut()>)` и `add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())`; гард кладётся в `thread_local` — живёт со страницей (урок 21.5). Ответ: `fetch_with_str(url).await` → `response.ok()` проверяется — при отказе сети показать сообщение пользователю и НЕ перезаписывать состояние; при успехе — `json()`/разбор `JsValue` через serde-wasm-bindgen (уроки 21.4 и 21.5). Хранилище: `set_item("последний-адрес", &url)` до запроса или после — `get_item` возвращает `Result<Option<String>>`: `Ok(None)` — «ещё не сохраняли», показать значение по умолчанию; `Err` — ошибка хранилища, режим инкогнито или переполнение — сообщить и продолжить без кэша (уроки 21.5, 4.6 и 20.6).

</details>
