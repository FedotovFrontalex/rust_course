# 21.2. Инструменты и первая сборка

**Модуль:** 21. WebAssembly · **Урок 2 из 8**  
**Предыдущий урок:** [21.1. Что такое WebAssembly](01-intro.md) · **Следующий:** [21.3. Rust и JavaScript](03-rust-js.md)

## Цель урока

После этого урока вы сможете:

- собирать модуль двумя способами: `cargo build --target` и `wasm-pack build`;
- объяснять, что wasm-pack кладёт в каталог `pkg/` и зачем нужен JS-клей;
- описывать цели `--target`: `web`, `bundler`, `nodejs`, `no-modules`, `deno`;
- подключать модуль к веб-странице и к сборщику фронтенда (Vite).

## Теория

### Два уровня сборки

Сырая сборка — cargo с целью из урока 21.1:

```console
$ cargo build --release --target wasm32-unknown-unknown
```

Результат — `.wasm` в `target/wasm32-unknown-unknown/release/`. Но модуль сам по себе не подключишь к странице: JS не умеет вызывать Rust-функции без «клея». Клей генерирует **wasm-pack** (версии сверены с crates.io: 0.15.2):

```console
$ cargo install wasm-pack --locked
$ wasm-pack build --target web
```

wasm-pack вызывает cargo под капотом, затем генерирует каталог `pkg/` — модуль плюс JS-обвязка:

| Файл `pkg/` | Что это |
|---|---|
| `<имя>_bg.wasm` | сам модуль |
| `<имя>.js` | JS-клей: экспорты и `init()` для загрузки модуля |
| `<имя>_bg.wasm.d.ts`, `<имя>.d.ts` | типы для TypeScript |
| `package.json` | описание пакета для сборщиков фронтенда |

Мост между Rust и JS делает крейт **wasm-bindgen** (0.2.130): атрибут `#[wasm_bindgen]` помечает экспортируемые функции и типы — wasm-pack включает его и создаёт JS-обвязку по сгенерированным wasm-bindgen-данным.

### Цели `--target`

wasm-pack генерирует разный JS-клей под способ загрузки (описание цели — в документе команды build):

| Цель | Кто загружает | Как |
|---|---|---|
| `web` | обычная страница вручную | `import init .. from '..'; await init();` |
| `bundler` | сборщик фронтенда | Vite/webpack сами подключают пакет |
| `nodejs` | Node.js | `require` / import как CommonJS-модуль |
| `no-modules` | старые страницы без модулей | глобальные переменные |
| `deno` | Deno | импорт URL |

Для курса основной — `web` (страница) и `bundler` (Vite в уроке ниже).


### Подключение к странице: цель `web`

Цель `web` даёт функцию `init()` — она загружает `.wasm` и возвращает промис. Порядок: импорт клея, `await init()`, только потом вызовы экспортов.

```javascript
import init, { add } from './pkg/demo.js';

async function main() {
  await init();
  console.log(add(2, 3));
}

main();
```

`init()` без аргументов ищет модуль рядом с клеем; с аргументом — принимает путь к `.wasm` (если он лежит в другом месте).

### Vite: цель `bundler`

Сборщики фронтенда (Vite, webpack) сами внедряют загрузку модуля — им цель `bundler`. Пакет из `pkg/` кладут в зависимости фронтенда, и импорт выглядит как обычный npm-модуль:

```javascript
import init, { add } from 'demo';
```

Vite во время разработки подменяет загрузку `.wasm` своим плагином — страница не знает деталей. Для курса: `wasm-pack build --target bundler` в Rust-проекте, затем подключение пакета во фронтенд-проекте на Vite.

> **Запомните.** cargo собирает `.wasm`, wasm-pack упаковывает `pkg/` с JS-клеем wasm-bindgen, `--target web` — для страницы с `await init()`, `--target bundler` — для Vite. Вызов экспортов до `init()` — ловушка новичка: клей ещё не загрузил модуль.

## Примеры

Инструменты урока: `wasm-pack` 0.15.2 и `wasm-bindgen` 0.2.130. Команды установки показаны один раз; Rust-код — обычный блок.

### Пример 1. Первая сборка

```console
$ cargo new demo --lib
$ cd demo
$ cargo add wasm-bindgen
$ wasm-pack build --target web
[INFO]: Compiling to Wasm...
[INFO]: Optimizing wasm binaries with `wasm-opt`...
[INFO]: :-) Done in 12s
[INFO]: :-) Your wasm pkg is ready to publish at ./pkg
$ ls pkg
demo_bg.wasm
demo_bg.wasm.d.ts
demo.d.ts
demo.js
package.json
```

```rust,ignore
//! src/lib.rs: первый экспорт.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn add(a: u32, b: u32) -> u32 {
    a + b
}
```

Разберите по строкам:

- `cargo add wasm-bindgen` — мост добавлен в зависимости; wasm-pack использует его сам;
- `wasm-pack build --target web` — сборка и упаковка одним шагом;
- `pkg/demo.js` — клей: `init()` и экспорт `add`, который JS может вызвать как обычную функцию;
- `#[wasm_bindgen]` — экспортируемая функция: типы аргументов и результата — числа, они проходят границу свободно (урок 21.1);
- `pkg/` готов к подключению на страницу (ниже) или к публикации.

### Пример 2. Модуль на странице

```html
<!-- index.html -->
<!DOCTYPE html>
<html>
  <body>
    <p id="result">считаем…</p>
    <script type="module" src="main.js"></script>
  </body>
</html>
```

```javascript
// main.js: цель web — init() прежде вызовов
import init, { add } from './pkg/demo.js';

async function main() {
  await init();
  document.getElementById('result').textContent =
    `2 + 3 = ${add(2, 3)}`;
}

main();
```

```console
$ npx serve .
$ # страница показывает: 2 + 3 = 5
```

Разберите по строкам:

- `<script type="module">` — ES-модуль: импорт клея работает в браузере напрямую;
- `await init()` — до этой строки `add` недоступен: модуль ещё не загружен;
- результат пишется в DOM средствами JS — Rust отвечает за вычисление (разделение труда урока 21.1);
- раздача через локальный сервер, а не `file://`: модуль требует HTTP-загрузки.


## Практика

Задачи — в файле `practice/src/lesson_02.rs`. Проверка — из папки `m21-wasm/practice`: `cargo test lesson_02`. Крейты — стандартная библиотека. Задача 5 — со звёздочкой.

### Задача 1. Файлы каталога pkg

Напишите `pkg_files(crate_name: &str) -> Vec<String>`: четыре главных файла `pkg/` — `{имя}_bg.wasm`, `{имя}.js`, `{имя}_bg.wasm.d.ts`, `package.json`.

**Ожидаемый результат:** `pkg_files("demo")` — `["demo_bg.wasm", "demo.js", "demo_bg.wasm.d.ts", "package.json"]`.

**Подсказка:** `map` с `format!` для трёх именованных и один `String::from("package.json")`.

### Задача 2. Импорт клея

Напишите `esm_import(module: &str, exports: &[&str]) -> String`: строка ES-импорта — `import init, { a, b } from './{module}.js';`; без экспортов — `import init from './{module}.js';`.

**Ожидаемый результат:** `esm_import("demo", &["add", "mul"])` — `"import init, { add, mul } from './demo.js';"`; `esm_import("demo", &[])` — `"import init from './demo.js';"`.

**Подсказка:** `exports.join(", ")` внутри фигурных скобок; следите за пробелом после запятой.

### Задача 3. Команда сборки

Напишите `build_command(target: &str) -> &'static str`: `"web"`, `"bundler"`, `"nodejs"` — `"wasm-pack build --target {цель}"` (три статические строки), прочие — `"неизвестная цель"`.

**Ожидаемый результат:** `build_command("web")` — `"wasm-pack build --target web"`; `build_command("jvm")` — `"неизвестная цель"`.

**Подсказка:** `match` с тремя строковыми образцами.

### Задача 4. Рост памяти модуля

Константа `PAGE_BYTES = 65_536` и функция `pages_for` даны в файле задач (урок 21.1). Напишите `grow_memory(needed_bytes: usize, current_pages: u32) -> u32`: страницы после роста — максимум из текущих и требуемых: память растёт, но не сжимается.

**Ожидаемый результат:** `grow_memory(65_537, 1)` — `2`; `grow_memory(100, 1)` — `1`; `grow_memory(200_000, 4)` — `4`.

**Подсказка:** `needed.pages_for(..)` и `max` с текущим значением.

### Задача 5 со звёздочкой. Оценка размера после gzip

Напишите `gz_size(wasm_kb: u32, js_kb: u32, ratio: f64) -> u32`: суммарный размер после сжатия — сумма двух файлов, умноженная на коэффициент и округлённая.

**Ожидаемый результат:** `gz_size(200, 50, 0.4)` — `100`; `gz_size(100, 100, 0.25)` — `50`.

**Подсказка:** `((wasm_kb + js_kb) as f64 * ratio).round() as u32` — `.round()` округляет к ближайшему.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что добавляет wasm-pack к сырой сборке cargo?

а) оптимизацию алгоритмов  
б) каталог `pkg/` с JS-клеем и типами  
в) новый компилятор  
г) GC

**2.** Что такое файл `{имя}.js` в `pkg/`?

а) исходник Rust  
б) JS-клей: экспорты и `init()` для загрузки модуля  
в) конфиг Vite  
г) база данных

**3.** Какой крейт — мост Rust и JS?

а) `serde`  
б) `wasm-bindgen`  
в) `tokio`  
г) `clap`

**4.** Какая цель для обычной страницы без сборщика?

а) `bundler`  
б) `nodejs`  
в) `web`  
г) `deno`

**5.** Какая цель для Vite?

а) `web`  
б) `bundler`  
в) `no-modules`  
г) `nodejs`

**6.** Что делает `init()` у цели `web`?

а) вызывает экспорт  
б) загружает модуль и возвращает промис  
в) компилирует Rust  
г) создаёт DOM

**7.** Что будет при вызове экспорта до `init()`?

а) работает нормально  
б) модуль ещё не загружен — ошибка  
в) возвращает ноль  
г) загрузит модуль сам

**8.** Какой файл в `pkg/` нужен TypeScript-у?

а) `package.json`  
б) `{имя}_bg.wasm.d.ts`  
в) `{имя}.wat`  
г) `README.md`

**9.** Почему `file://` не подходит для запуска?

а) нет сети  
б) модуль требует HTTP-загрузки  
в) нет DOM  
г) медленно

**10.** Открытый вопрос. Опишите путь от `cargo new` до страницы, показывающей результат: две команды сборки, содержимое `pkg/`, порядок в `main.js` и различие целей `web` и `bundler`.


## Итоги

### Шпаргалка

| Инструмент / шаг | Что делает |
|---|---|
| `cargo build --target wasm32-unknown-unknown` | сырой `.wasm` без клея |
| `wasm-pack build --target web` | сборка + каталог `pkg/` |
| `{имя}_bg.wasm` | сам модуль |
| `{имя}.js` | JS-клей: `init()` и экспорты |
| `{имя}_bg.wasm.d.ts` | типы для TypeScript |
| `--target web` | страница вручную: `await init()` |
| `--target bundler` | Vite/webpack сами подключают |
| `--target nodejs` | Node.js как CommonJS |
| wasm-bindgen 0.2.130 | атрибут `#[wasm_bindgen]` для экспортов |
| `await init()` до вызовов | обязательный порядок |

### Что вы теперь умеете

- [ ] собирать модуль cargo-ом и упаковывать wasm-pack-ом;
- [ ] перечислять содержимое `pkg/` и роль каждого файла;
- [ ] выбирать `--target` по способу загрузки;
- [ ] подключать модуль к странице через `await init()`;
- [ ] описывать интеграцию с Vite на цели `bundler`;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| wasm-pack | [`wasm-pack`](https://github.com/rustwasm/wasm-pack) |
| Команда build и цели | [wasm-pack book: build](https://rustwasm.github.io/docs/wasm-pack/commands/build.html) |
| Мост Rust-JS | [`wasm-bindgen`](https://docs.rs/wasm-bindgen/latest/wasm_bindgen/) |
| Цель сборки | [Rustc Book: wasm32-unknown-unknown](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html) |
| Кросс-сборка | [урок 19.5 «Кроссплатформенность»](../m19-engineering/05-cross-platform.md) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — wasm-pack упаковывает каталог `pkg/`: модуль, JS-клей, типы TypeScript и `package.json` (урок 21.2).

**2.** б) — `{имя}.js` — клей: экспортирует функции и даёт `init()` для загрузки `.wasm` (урок 21.2).

**3.** б) — wasm-bindgen — мост: атрибут `#[wasm_bindgen]` помечает экспорты, wasm-pack строит обвязку по его данным (урок 21.2).

**4.** в) — цель `web` — страница без сборщика: ES-модуль + `await init()` (урок 21.2).

**5.** б) — цель `bundler` — сборщики фронтенда сами внедряют загрузку; импорт как npm-модуль (урок 21.2).

**6.** б) — `init()` загружает `.wasm` и возвращает промис; без него экспорты недоступны (урок 21.2).

**7.** б) — до `init()` клей ещё не загрузил модуль: вызов экспорта — ошибка; типичная ловушка новичка (урок 21.2).

**8.** б) — файлы `.d.ts` (`{имя}_bg.wasm.d.ts`, `{имя}.d.ts`) — типы для TypeScript (урок 21.2).

**9.** б) — модуль загружается HTTP-запросом: раздача локальным сервером, а не `file://` (урок 21.2).

**10.** Развёрнутый ответ. Путь: `cargo new demo --lib` → `cargo add wasm-bindgen` → экспорт с `#[wasm_bindgen]` → `wasm-pack build --target web` → каталог `pkg/` (`demo_bg.wasm` модуль, `demo.js` клей с `init()`, `.d.ts` типы, `package.json`) → страница с `<script type="module">`, в `main.js` — `import init, { add } from './pkg/demo.js'`, затем `await init()` и только потом вызовы экспортов; раздача через HTTP-сервер. Различие целей: `web` — страница сама делает `init()`, клей принимает путь к модулю; `bundler` — Vite/webpack сами внедряют загрузку, импорт выглядит как npm-модуль (`import init from 'demo'`), страница про загрузку не знает (уроки 21.2 и 21.1).

</details>
