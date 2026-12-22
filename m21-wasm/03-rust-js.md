# 21.3. Rust и JavaScript

**Модуль:** 21. WebAssembly · **Урок 3 из 8**  
**Предыдущий урок:** [21.2. Инструменты и первая сборка](02-tools-first-build.md) · **Следующий:** [21.4. Обмен данными](04-data-exchange.md)

## Цель урока

После этого урока вы сможете:

- экспортировать функции и типы Rust в JS атрибутом `#[wasm_bindgen]`;
- импортировать JS-функции в Rust и объяснять, чем импорт отличается от экспорта;
- называть, какие типы свободно проходят границу, и что делает `Option` и `JsValue`;
- описывать роли крейтов `js-sys` и `web-sys`.

## Теория

### Экспорт: Rust для JS

Атрибут `#[wasm_bindgen]` на функции делает её вызываемой из JS — wasm-bindgen генерирует клей в `pkg/` (урок 21.2):

```rust,ignore
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

#[wasm_bindgen]
pub struct Counter {
    value: u32,
}

#[wasm_bindgen]
impl Counter {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Counter {
        Counter { value: 0 }
    }

    pub fn bump(&mut self) -> u32 {
        self.value += 1;
        self.value
    }
}
```

Числа, `bool` и `char` проходят границу свободно. `String` и `Vec<T>` копируются через линейную память: их экспорт возможен, но каждая передача — копия (цена в уроке 21.4). `Option<u32>` экспортируется как число или `null` — вариант «отсутствия» сохраняется без дополнительных структур.

### Импорт: JS для Rust

Обратное направление — объявление внешней функции, которую даст хост:

```rust,ignore
#[wasm_bindgen]
extern "C" {
    fn alert(message: &str);
}

#[wasm_bindgen]
pub fn shout(text: &str) {
    alert(&format!("{}!", text));
}
```

`extern "C"`-блок описывает сигнатуру; реализация придёт из JS во время загрузки. Если её нет — ловушка при первом вызове. Импорт — способ держать вычисления в Rust, а побочные эффекты и DOM — в JS.

### `JsValue`: любой объект JS

Тип `JsValue` — непрозрачная ссылка на любой объект JS: Rust не знает его полей и методов и работает с ним через методы `JsValue` или крейты-обёртки. Это мост «всего остального»: DOM-узлы, промисы, события — всё входит в Rust как `JsValue`, пока не обёрнуто специализированным типом из `web-sys`.

### `js-sys` и `web-sys`

Версии сверены с crates.io: `js-sys` 0.3.107 и `web-sys` 0.3.107 (та же линия, что у wasm-bindgen).

| Крейт | Что обёртывает | Примеры |
|---|---|---|
| `js-sys` | встроенные объекты JavaScript | `Math`, `JSON`, `Date`, `Reflect`, `console` |
| `web-sys` | браузерное API | `window`, `document`, события, `fetch`, `localStorage` |

`js-sys` — то, что существует в любом JS-движке; `web-sys` — только в браузере. Оба генерируются из спецификаций WebIDL и включаются по-функционально: в `[dependencies.web-sys]` перечисляются нужные API, чтобы не тащить весь браузер в модуль.


> **Запомните.** Экспорт — `#[wasm_bindgen]` на вашей функции: JS вызывает её как обычную. Импорт — объявление в `extern "C"`-блоке: реализацию даст хост. Числа проходят свободно, строки и векторы — через память, `JsValue` — любой объект JS, обёрнутый `js-sys` и `web-sys`.

## Примеры

Крейты урока: `wasm-bindgen` 0.2.130, `js-sys` 0.3.107, `web-sys` 0.3.107. Команда установки показана один раз; полный манифест с фичами `web-sys` — в примере 2.

### Пример 1. Экспорт и импорт в одном модуле

```console
$ cargo add wasm-bindgen
```

```rust,ignore
//! Экспорт и импорт: счётчик и предупреждение.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn alert(message: &str);
}

#[wasm_bindgen]
pub fn shout(text: &str) {
    alert(&format!("{}!", text));
}

#[wasm_bindgen]
pub struct Counter {
    value: u32,
}

#[wasm_bindgen]
impl Counter {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Counter {
        Counter { value: 0 }
    }

    pub fn bump(&mut self) -> u32 {
        self.value += 1;
        self.value
    }

    pub fn reset(&mut self) {
        self.value = 0;
    }
}
```

```javascript
// main.js: цель web
import init, { Counter, shout } from './pkg/demo.js';

await init();
const counter = new Counter();
counter.bump();
counter.bump();
console.log(counter.bump()); // 3
counter.reset();
shout('готово');             // alert('готово!')
```

Разберите по строкам:

- `shout` — экспорт с импортом внутри: Rust формирует текст, `alert` из браузера показывает его;
- `#[wasm_bindgen(constructor)]` — `new Counter()` в JS создаёт структуру Rust;
- `&mut self` в `bump` — мутация живёт в Rust, JS держит только ссылку на объект;
- `console.log(counter.bump())` — числа через границу свободно (урок 21.1);
- порядок тот же: `await init()` до любых вызовов (урок 21.2).

### Пример 2. `web-sys` с фичами: заголовок страницы

```toml
[dependencies]
wasm-bindgen = "0.2"
js-sys = "0.3"

[dependencies.web-sys]
version = "0.3"
features = ["Window", "Document", "Element"]
```

```rust,ignore
//! Заголовок через web-sys: окно → документ → элемент.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn set_title(text: &str) {
    let window = web_sys::window().expect("окно");
    let document = window.document().expect("документ");
    let heading = document
        .query_selector("h1")
        .expect("поиск")
        .expect("элемент h1");
    heading.set_text_content(Some(text));
}
```

Разберите по строкам:

- `features = [..]` — `web-sys` включается по частям: три API вместо всего браузера (урок 20.5 про фичи);
- `web_sys::window()` — `Option<WebWindow>`: не в браузере вернётся `None` — `expect` честно упадёт как trap;
- цепочка `window → document → query_selector` — то же, что `window.document.querySelector(..)` в JS;
- `set_text_content(Some(text))` — `Option` из Rust в аргумент JS-API: значение или отсутствие.


## Практика

Задачи — в файле `practice/src/lesson_03.rs`. Проверка — из папки `m21-wasm/practice`: `cargo test lesson_03`. Крейты — стандартная библиотека. Задача 5 — со звёздочкой.

### Задача 1. Вызов экспорта

Напишите `js_call(name: &str, args: &[&str]) -> String`: как выглядит вызов экспорта в JS — `{name}({аргументы через запятую})`; без аргументов — `{name}()`.

**Ожидаемый результат:** `js_call("add", &["2", "3"])` — `"add(2, 3)"`; `js_call("tick", &[])` — `"tick()"`.

**Подсказка:** `args.join(", ")` внутри скобок.

### Задача 2. Option через границу

Напишите `js_of_option(value: Option<u32>) -> String`: `Some` — число строкой, `None` — `"undefined"` — так `Option<u32>` выглядит в JS.

**Ожидаемый результат:** `js_of_option(Some(7))` — `"7"`; `js_of_option(None)` — `"undefined"`.

**Подсказка:** `match value` с `format!` в одной ветке.

### Задача 3. Карта js-sys

Напишите `js_sys_map(kind: &str) -> &'static str`: `"math"` — `"Math: min, max, случайные числа"`, `"json"` — `"JSON.parse и stringify"`, `"date"` — `"Date: метки времени"`, прочие — `"встроенный объект не описан"`.

**Ожидаемый результат:** `js_sys_map("json")` — `"JSON.parse и stringify"`; `js_sys_map("localStorage")` — `"встроенный объект не описан"`.

**Подсказка:** `match kind` с образцами строк; localStorage — это web-sys, а не js-sys.

### Задача 4. Карта web-sys

Напишите `web_sys_api(kind: &str) -> &'static str`: `"window"` — `"объект окна"`, `"document"` — `"DOM: элементы и события"`, `"fetch"` — `"HTTP-запросы"`, `"storage"` — `"localStorage"`, прочие — `"неизвестное браузерное API"`.

**Ожидаемый результат:** `web_sys_api("fetch")` — `"HTTP-запросы"`; `web_sys_api("Math")` — `"неизвестное браузерное API"`.

**Подсказка:** `match kind`; Math — js-sys, не web-sys.

### Задача 5 со звёздочкой. Какие типы проходят свободно

Напишите `free_type(kind: &str) -> bool`: тип проходит границу без копирования через память — `"u32"`, `"i32"`, `"f64"`, `"bool"` — `true`; `"String"`, `"Vec<u8>"`, `"Json"` — `false` (копия через линейную память, урок 21.4), прочие — `false`.

**Ожидаемый результат:** `free_type("f64")` — `true`; `free_type("String")` — `false`; `free_type("char*")` — `false`.

**Подсказка:** `matches!(kind, "u32" | "i32" | "f64" | "bool")`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что делает `#[wasm_bindgen]` на функции?

а) ускоряет её  
б) делает вызываемой из JS через сгенерированный клей  
в) отключает проверки  
г) экспортирует память

**2.** Как объявляется импорт JS-функции в Rust?

а) `#[wasm_bindgen]` над `extern "C"`-блоком  
б) `use`  
в) `fn` без тела  
г) `unsafe`

**3.** Что происходит, если импортированной функции нет в хосте?

а) ошибка компиляции  
б) ловушка при первом вызове  
в) возвращает `None`  
г) предупреждение

**4.** Какие типы проходят границу свободно?

а) `String`  
б) числа, `bool`, `char`  
в) `Vec<T>`  
г) любые структуры

**5.** Как `Option<u32>` выглядит в JS?

а) массив  
б) число или `null`  
в) строка  
г) не экспортируется

**6.** Что такое `JsValue`?

а) тип числа  
б) непрозрачная ссылка на любой объект JS  
в) строка  
г) указатель памяти

**7.** Что обёртывает `js-sys`?

а) браузерное API  
б) встроенные объекты JavaScript: `Math`, `JSON`, `Date`  
в) DOM  
г) файлы

**8.** Что обёртывает `web-sys`?

а) встроенные объекты JS  
б) браузерное API: `window`, `document`, `fetch`  
в) Node.js  
г) WASI

**9.** Зачем `web-sys` включается по-функционально?

а) быстрее  
б) чтобы не тащить весь браузерный API в модуль  
в) так требует wasm-pack  
г) для TypeScript

**10.** Открытый вопрос. В модуле нужны: счётчик с состоянием, `console.log` и `alert`. Опишите: что экспортируется, что импортируется, через какие крейты и какие типы пройдут границу.


## Итоги

### Шпаргалка

| Направление | Как | Что проходит |
|---|---|---|
| экспорт | `#[wasm_bindgen]` на fn/struct/impl | числа, `bool`, `char` свободно |
| импорт | `extern "C"`-блок с `#[wasm_bindgen]` | реализация придёт из хоста |
| `Option<u32>` | число или `null` в JS | отсутствие сохраняется |
| `String`, `Vec<T>` | копия через линейную память | цена на каждую передачу (урок 21.4) |
| `JsValue` | непрозрачная ссылка на объект JS | обёртка специализированными типами |
| `js-sys` 0.3.107 | `Math`, `JSON`, `Date`, `console` | встроенные объекты JS |
| `web-sys` 0.3.107 | `window`, `document`, `fetch`, `storage` | браузерное API по-функционально |
| нет импорта в хосте | ловушка при первом вызове | проверка в момент загрузки |

### Что вы теперь умеете

- [ ] экспортировать функции и типы с методами и конструктором;
- [ ] импортировать JS-функции `extern "C"`-блоком;
- [ ] объяснять, какие типы свободно проходят границу и что делает `Option`;
- [ ] описывать роли `js-sys` и `web-sys` и включение по-функционально;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Мост | [`wasm-bindgen`](https://docs.rs/wasm-bindgen/latest/wasm_bindgen/) |
| Встроенные объекты JS | [`js-sys`](https://docs.rs/js-sys/latest/js_sys/) |
| Браузерное API | [`web-sys`](https://docs.rs/web-sys/latest/web_sys/) |
| Пример без бандлера | [wasm-bindgen: Without a Bundler](https://rustwasm.github.io/docs/wasm-bindgen/examples/without-a-bundler.html) |
| Граница типов | [урок 21.1 «Что такое WebAssembly»](01-intro.md) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — wasm-bindgen генерирует клей в `pkg/`: JS вызывает функцию как обычную (уроки 21.3 и 21.2).

**2.** а) — импорт объявляется в `extern "C"`-блоке под `#[wasm_bindgen]`: сигнатура в Rust, реализация из хоста (урок 21.3).

**3.** б) — отсутствие реализации ловится при первом вызове: компилятор не может знать, что даст хост (урок 21.3).

**4.** б) — числа, `bool` и `char` свободно; `String` и `Vec<T>` — копия через линейную память (уроки 21.3 и 21.1).

**5.** б) — `Option<u32>` экспортируется как число или `null`: отсутствие сохраняется без структур (урок 21.3).

**6.** б) — `JsValue` — непрозрачная ссылка на любой объект JS: Rust работает с ней через методы или обёртки (урок 21.3).

**7.** б) — `js-sys` — встроенные объекты JavaScript, существующие в любом движке: `Math`, `JSON`, `Date`, `console` (уроки 21.3 и 21.5).

**8.** б) — `web-sys` — браузерное API: `window`, `document`, события, `fetch`, `localStorage` (уроки 21.3 и 21.5).

**9.** б) — фичи в `[dependencies.web-sys]` включают только нужные API: три записи вместо всего браузера в модуле (уроки 21.3 и 20.5).

**10.** Развёрнутый ответ. Экспорт: `Counter` с `#[wasm_bindgen(constructor)]` и методами `bump`/`reset` — состояние в Rust, JS держит ссылку. Импорт: `extern "C"`-блок с `alert(message: &str)` — и `console_log` через `js-sys::console::log` (или импорт `console.log`). Крейты: `wasm-bindgen` для атрибутов, `js-sys` для встроенных объектов, `web-sys` не нужен — `alert` и `console` есть и в js-sys; если нужны DOM-узлы — `web-sys` с фичами по частям. Граница: числа (`u32` счётчика) проходят свободно, `&str` — копия через память на каждый вызов, что для коротких строк дёшево; объект `Counter` живёт в линейной памяти, JS — только ссылка на него (уроки 21.3, 21.2 и 21.1).

</details>
