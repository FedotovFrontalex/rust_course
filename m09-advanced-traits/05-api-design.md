# 9.5. Проектирование API

**Модуль:** 9. Продвинутые типажи, времена жизни и проектирование API · **Урок 5 из 7**  
**Предыдущий урок:** [9.4. Ограничения и маркеры](04-constraints-markers.md) · **Следующий:** [9.6. Шаблоны со статусами](06-typestate-builder.md)

## Цель урока

После этого урока вы сможете:

- выбирать тип параметра: `String`, `&str`, `impl AsRef<str>` или `impl Into<String>`;
- называть методы по правилам `as_`, `to_`, `into_` и не писать лишнего `get_`;
- осознанно выбирать между обобщённым типом и `dyn Trait`;
- закрывать типаж от чужих реализаций — запечатывать его;
- применять `#[must_use]` и `#[non_exhaustive]`;
- сверять свой интерфейс с Rust API Guidelines.

## Теория

### Сигнатура — это договор

Интерфейс (API) — это то, что видно снаружи: имена, типы параметров и результатов, сообщения об ошибках. Хороший интерфейс:

- не заставляет вызывающего писать `clone()` и `to_string()` без нужды;
- не заставляет угадывать: тип параметра говорит, забирает функция значение или только читает;
- меняется без боли: новые варианты и методы не ломают чужой код.

В уроках 2.8 и 5.4 вы встретили главное правило: **читать — заимствовать, владеть — забирать.** Этот урок превращает набор приёмов в систему.

### Четыре способа принять строку

| Запись | Что получает функция | Когда выбирать |
|---|---|---|
| `text: &str` | заимствование | функция только читает, и этого хватает |
| `text: impl AsRef<str>` | заимствование у чего угодно строкоподобного | читает, а аргументы бывают разных типов |
| `text: String` | владение; вызывающий отдаёт строку или копирует | функция хранит строку у себя |
| `text: impl Into<String>` | владение без лишних копий | хранит и не хочет заставлять копировать |

| Запись | Что можно передать |
|---|---|
| `&str` | строку, `&String` — сработает автоматическое приведение |
| `impl AsRef<str>` | `&str`, `&String`, `String`, `&&str`, `Box<str>`, `Cow<str>` |
| `String` | только `String` |
| `impl Into<String>` | `&str`, `String`, `&String`, `Box<str>`, `Cow<str>` |

Одна структура с обоими приёмами:

```rust
struct Note {
    text: String,
}

impl Note {
    fn new(text: impl Into<String>) -> Self {
        Note {
            text: text.into(),
        }
    }

    fn contains(&self, query: impl AsRef<str>) -> bool {
        self.text.contains(query.as_ref())
    }

    fn text(&self) -> &str {
        &self.text
    }
}

fn main() {
    let note = Note::new("кот пёс");
    let owned = String::from("пёс");
    println!(
        "{} {} {}",
        note.contains("кот"),
        note.contains(&owned),
        note.text()
    );
}
```

```text
true true кот пёс
```

- `new` забирает текст: параметр `impl Into<String>` принимает и литерал, и готовую `String`, которую не придётся копировать.
- `contains` только читает: параметр `impl AsRef<str>` не требует ни копии, ни владения.
- `text` отдаёт заимствование: вызывающий читает, а заметка остаётся владельцем.

Два приёма — два разных обещания. Перепутайте их, и вызывающий заплатит лишней копией или останется без нужной свободы.

> **Подводный камень `Into`.** У обобщённого параметра нет автоматического разыменования. Ссылка на ссылку не превращается в строку:

"ссылка на ссылка" → fix: «Ссылка на ссылку не превращается в строку:»

```rust,compile_fail,E0277
fn greet(name: impl Into<String>) -> String {
    let name = name.into();
    format!("Привет, {name}!")
}

fn main() {
    let names = ["Анна", "Борис"];
    for name in &names {
        println!("{}", greet(name));
    }
}
```

```text
error[E0277]: the trait bound `&&str: Into<String>` is not satisfied
```

В цикле `name` имеет тип `&&str`, а для него реализации `Into<String>` нет. Обходные пути:

- разыменовать при вызове: `greet(*name)`;
- объявить параметр как `impl AsRef<str>` — для ссылок есть сквозная реализация `AsRef`, и `&&str` проходит.

Правило: **читаете — `AsRef`, забираете — `Into`**, а в документации предупредите о двойных ссылках.

### Имена методов: `as_`, `to_`, `into_`

По имени метода вызывающий угадывает его цену. Правило из Rust API Guidelines (C-CONV):

| Префикс | Цена | Забирает `self`? | Примеры из стандартной библиотеки |
|---|---|---|---|
| `as_` | бесплатна: ссылка на те же данные | нет | `as_str`, `as_bytes`, `as_slice` |
| `to_` | дороже: создаётся новое значение | нет | `to_string`, `to_lowercase`, `to_vec` |
| `into_` | превращение, расходующее значение | да | `into_bytes`, `into_iter`, `into_inner` |

Геттеры полей называют самим полем, без приставки `get_` (C-GETTER): `note.text()`, а не `note.get_text()`. Приставку `get_` оставляют там, где получение может закончиться неудачей: `Vec::get` возвращает `Option`.

И последнее из правил имён (C-CUSTOM-TYPE): **смысл выражают типом, а не `bool`**. Сравните:

```rust,ignore
// Плохо: что значит `true`?
fn render(stretch: bool) -> String;

// Хорошо: вызов читается как фраза: render(Stretch::Fit).
enum Stretch {
    Fill,
    Fit,
}

fn render(stretch: Stretch) -> String;
```

Перечисление занимает столько же места, сколько `bool`, но вызывающему не нужно заглядывать в документацию.

### Обобщённый тип или `dyn Trait`

Урок 5.5 объяснил разницу в механизме: обобщённый тип — отдельная копия кода для каждого типа и прямой вызов, `dyn Trait` — одна копия кода и вызов через таблицу методов. Для интерфейса важны четыре позиции:

| Место в сигнатуре | Что лучше | Почему |
|---|---|---|
| Параметр функции | `impl Trait` | без выделения памяти; тип вызывающего известен при компиляции |
| Возвращаемое значение | конкретный тип или `impl Trait` (урок 6.6) | не навязывает вызывающему `Box` |
| Поле структуры | `Box<dyn Trait>`, если тип выбирается во время выполнения | иначе обобщённость расползается на всех, кто хранит структуру |
| Значение, которое функция сохранит | `Box<dyn Trait>` | вызывающий сам упаковывает значение и передаёт владельца |

Пример — один типаж в двух ролях:

```rust
trait Greeting {
    fn text(&self) -> String;
}

struct Formal;

struct Friendly;

impl Greeting for Formal {
    fn text(&self) -> String {
        String::from("Здравствуйте.")
    }
}

impl Greeting for Friendly {
    fn text(&self) -> String {
        String::from("Привет!")
    }
}

fn print_generic(greeting: impl Greeting) {
    println!("{}", greeting.text());
}

fn print_dynamic(greeting: &dyn Greeting) {
    println!("{}", greeting.text());
}

fn main() {
    print_generic(Formal);
    let friendly = true;
    let greeting: Box<dyn Greeting> = if friendly {
        Box::new(Friendly)
    } else {
        Box::new(Formal)
    };
    print_dynamic(&*greeting);
}
```

```text
Здравствуйте.
Привет!
```

Первый вызов — статическая диспетчеризация: компилятор знает, что печатается `Formal`. Второй — динамическая: выбор сделан по условию во время выполнения, и без `Box<dyn Greeting>` не обойтись.

Обобщённость в поле структуры «заражает» соседей. Пусть `Logger` хранит приёмник типа `S: Sink`. Тогда структура, которая хранит `Logger`, тоже нуждается в параметре `S` — и так до самого верха программы. Поле `Box<dyn Sink>` разрывает эту цепь.

> **Правило C-OBJECT.** Если типаж может пригодиться как типаж-объект, держите его объектно-безопасным: методы, которым нужен `Self` по значению, помечайте `where Self: Sized` (урок 9.4).

### Запечатанный типаж

Чужая реализация вашего типажа — это обязательство. Добавите метод — у всех, кто реализовал типаж, сломается сборка. **Запечатанный типаж** (sealed trait) закрывает эту дверь: реализовать его можно только внутри вашего крейта (C-SEALED).

Приём — пустой супертрейт в приватном модуле:

```rust
pub mod alerts {
    pub trait Priority: private::Sealed {
        /// Уровень важности: чем больше, тем важнее.
        fn level(&self) -> u8;
    }

    pub struct Urgent;

    impl Priority for Urgent {
        fn level(&self) -> u8 {
            2
        }
    }

    pub struct Regular;

    impl Priority for Regular {
        fn level(&self) -> u8 {
            1
        }
    }

    mod private {
        pub trait Sealed {}

        impl Sealed for super::Urgent {}
        impl Sealed for super::Regular {}
    }
}

use alerts::{Priority, Regular, Urgent};

fn main() {
    println!("{} {}", Urgent.level(), Regular.level());
}
```

```text
2 1
```

- Типаж `Priority` объявлен с супертрейтом `private::Sealed`: чтобы реализовать `Priority`, придётся реализовать `Sealed`.
- Типы `Urgent` и `Regular` публичны, а модуль `private` снаружи не виден. Реализовать `Sealed` для постороннего типа невозможно:

```rust,compile_fail,E0277
mod alerts {
    pub trait Priority: private::Sealed {
        fn level(&self) -> u8;
    }

    mod private {
        pub trait Sealed {}
    }
}

struct Reminder;

impl alerts::Priority for Reminder {
    fn level(&self) -> u8 {
        0
    }
}

fn main() {}
```

```text
error[E0277]: the trait bound `Reminder: private::Sealed` is not satisfied
```

Что даёт печать:

- добавлять методы типажу можно, не ломая чужой код: чужих реализаций просто нет;
- по-прежнему ломают удаление публичного метода и изменение его сигнатуры;
- в документации предупредите, что типаж запечатан — иначе пользователи потратят время на попытку его реализовать.

В стандартной библиотеке так закрыт, например, типаж `SliceIndex`: он нужен для работы срезов и не предназначен для чужих реализаций.

### `#[must_use]`

Результат некоторых функций нельзя молча выбрасывать: ошибка в `Result`, пустое значение, ленивый итератор. Атрибут `#[must_use]` превращает выброшенный результат в предупреждение:

```rust
#[must_use = "отчёт может оказаться пустым: разберите результат"]
fn build_report(lines: &[&str]) -> Result<String, String> {
    if lines.is_empty() {
        Err(String::from("нет строк"))
    } else {
        Ok(lines.join("\n"))
    }
}

fn main() {
    let lines = ["первая", "вторая"];
    let report = build_report(&lines);
    println!("{}", report.unwrap_or(String::from("пусто")));
}
```

```text
первая
вторая
```

А вот так выглядит проигнорированный результат:

```rust,ignore
build_report(&[]);
```

```text
warning: unused return value of `build_report` that must be used
```

Где применять:

- у `Result` и `Option` атрибут уже стоит — поэтому вы и видите предупреждения на `f();`;
- ставьте его функциям, результат которых нельзя игнорировать: проверки, вычисления, промежуточные значения построителей (урок 9.6);
- игнорирование выражают явно: `let _ = build_report(&[]);`.

### `#[non_exhaustive]`

Через полгода понадобится третий вариант `Status`. Если перечисление публичное, чужой `match` без ветки для нового варианта перестанет компилироваться: изменение сломает пользователей. Атрибут `#[non_exhaustive]` обязывает чужой код оставлять запасную ветку:

```rust,ignore
#[non_exhaustive]
pub enum Status {
    Active,
    Blocked,
}

#[non_exhaustive]
pub struct User {
    pub name: String,
}
```

Вне крейта, где типы объявлены:

- `match` по `Status` требует ветки `_`, иначе ошибка E0004 «non-exhaustive patterns»;
- значение `User` нельзя создать литералом `User { name }` — нужен конструктор `new`;
- внутри родного крейта атрибут ни на что не влияет: там полный `match` и литералы разрешены.

Ставьте атрибут открытым перечислениям, если варианты могут прибавиться, и структурам, которые могут получить новые поля. Не ставьте перечислениям, которые обязаны разбираться целиком: ветка `_` выключает для пользователей подсказку компилятора о пропущенном варианте.

### Документация — часть интерфейса

Урок 8.6 показал, как комментарии `///` с разделом `# Examples` превращаются в сайт командой `cargo doc`, а примеры запускаются как тесты. Rust API Guidelines дополняет это четырьмя правилами:

| Правило | Смысл |
|---|---|
| C-EXAMPLE | у каждого открытого элемента есть пример |
| C-QUESTION-MARK | в примерах ошибки обрабатывают через `?`, а не замалчивают `unwrap` |
| C-FAILURE | функция описывает, когда возвращает ошибку, паникует и что требует `unsafe` |
| C-LINK | текст содержит ссылки на упоминаемые типы и методы |

Пример функции с полным описанием (фрагмент внутри блока `pub mod`):

    /// Делит сумму поровну между участниками.
    ///
    /// # Examples
    ///
    /// ```
    /// let share = split(100, 4);
    /// assert_eq!(share, 25);
    /// ```
    ///
    /// # Panics
    ///
    /// Паникует, если `parts` равно нулю.
    pub fn split(total: u32, parts: u32) -> u32 {
        total / parts
    }

Разделы `# Errors` и `# Panics` — не формальность: они становятся заголовками на сайте документации. Clippy умеет напоминать о них линтами `missing_errors_doc` и `missing_panics_doc`. По умолчанию они выключены; включают их в файле `Cargo.toml`:

```toml
[lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"
```

После этого `cargo clippy` предупредит о функции, которая возвращает `Result`, но не описывает свои ошибки.

### Rust API Guidelines

Rust API Guidelines — официальный список рекомендаций для авторов библиотек. У каждого пункта есть код: буква категории и название. Категории:

| Категория | О чём | Примеры правил |
|---|---|---|
| Naming | имена | `as_`, `to_`, `into_` (C-CONV), имена геттеров (C-GETTER) |
| Interoperability | совместимость с остальной экосистемой | типажи `Debug`, `Default` и другие (C-COMMON-TRAITS), понятные ошибки (C-GOOD-ERR) |
| Documentation | документация | примеры, разделы об ошибках и паниках |
| Predictability | код читается так, как работает | конструкторы — ассоциированные функции (C-CTOR), `Deref` только у умных указателей (C-DEREF) |
| Flexibility | свобода для вызывающего | обобщённые параметры (C-GENERIC), объектно-безопасные типажи (C-OBJECT) |
| Type safety | типы вместо комментариев | newtype (C-NEWTYPE), перечисления вместо `bool` (C-CUSTOM-TYPE) |
| Dependability | функция не делает лишнего | проверка аргументов (C-VALIDATE) |
| Debuggability | отладка | `Debug` у всех открытых типов (C-DEBUG) |
| Future proofing | развитие без поломок | запечатанные типажи (C-SEALED), приватные поля (C-STRUCT-PRIVATE) |

Полный список — по ссылке в конце урока. Сверяйте с ним свой интерфейс, как с чек-листом: не обязательно выполнять всё, но полезно знать, чем руководствуются авторы крупных библиотек.

## Примеры

### Пример 1. Методы, которые не заставляют копировать

Один и тот же приём в конструкторе, методе изменения и поиске:

```rust
struct Playlist {
    title: String,
}

impl Playlist {
    fn new(title: impl Into<String>) -> Self {
        Playlist {
            title: title.into(),
        }
    }

    fn rename(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    fn title(&self) -> &str {
        &self.title
    }

    fn matches(&self, query: impl AsRef<str>) -> bool {
        let title = self.title.to_lowercase();
        let query = query.as_ref().to_lowercase();
        title.contains(query.as_str())
    }
}

fn main() {
    let mut playlist = Playlist::new("Утро");
    let evening = String::from("Вечер");
    playlist.rename(evening);
    println!("{} {}", playlist.title(), playlist.matches("веч"));
}
```

```text
Вечер true
```

Вызывающий передал литерал в `new`, готовую `String` в `rename` и литерал в `matches` — и ни разу не написал `to_string()`.

### Пример 2. Приёмник выбирается во время выполнения

Структура хранит `Box<dyn Sink>`: какой именно приёмник попадёт внутрь, известно только при запуске.

```rust
trait Sink {
    fn write(&self, line: &str);
}

struct Console;

struct Memory;

impl Sink for Console {
    fn write(&self, line: &str) {
        println!("{line}");
    }
}

impl Sink for Memory {
    fn write(&self, line: &str) {
        println!("[память] {line}");
    }
}

struct Logger {
    sink: Box<dyn Sink>,
}

impl Logger {
    fn new(sink: Box<dyn Sink>) -> Self {
        Logger { sink }
    }

    fn log(&self, message: &str) {
        self.sink.write(message);
    }
}

fn main() {
    let verbose = false;
    let sink: Box<dyn Sink> = if verbose {
        Box::new(Console)
    } else {
        Box::new(Memory)
    };
    let logger = Logger::new(sink);
    logger.log("запуск");
}
```

```text
[память] запуск
```

В тестах на место `sink` подставляют свой тип-счётчик и проверяют, что записал `Logger`. Поле типа `S: Sink` заставило бы всех пользователей `Logger` таскать параметр `S`.

### Пример 3. Интерфейс, который не сломается

Два атрибута и документация на одном небольшом интерфейсе:

```rust
/// Статус заказа. Новые статусы могут появиться в следующих версиях.
#[derive(Debug)]
#[non_exhaustive]
pub enum Status {
    Active,
    Blocked,
}

/// Среднее значение; `None` для пустого среза.
#[must_use]
pub fn average(values: &[u32]) -> Option<u32> {
    if values.is_empty() {
        None
    } else {
        let total: u32 = values.iter().sum();
        Some(total / values.len() as u32)
    }
}

fn main() {
    let status = Status::Active;
    println!("{status:?} {:?}", average(&[4, 6]));
}
```

```text
Active Some(5)
```

Внутри родного крейта атрибуты ничего не меняют — программа печатает как обычно. Они начнут работать у тех, кто подключит эту библиотеку: чужой `match` обязан оставить ветку `_`, а игнорированное среднее вызовет предупреждение.

## Практика

Задачи этого урока — в `m09-advanced-traits/practice/src/lesson_05.rs`. Проверка — из папки `m09-advanced-traits/practice`: `cargo test lesson_05`.

### Задача 1. Гибкий конструктор

Структура `Task` хранит название и отдаёт его методом `title`. Напишите конструктор `new` и метод `rename`: оба принимают название через `impl Into<String>`.

**Ожидаемый результат:** `Task::new("кот").title()` даёт «кот»; задачу можно создать и из готовой `String`; после `rename("пёс")` метод `title()` даёт «пёс».

**Подсказка:** внутри вызовите `.into()` у параметра и запишите результат в поле.

### Задача 2. Поиск без копирования

Напишите функцию `count_matches`: сколько строк списка содержат фрагмент. Параметр `query` объявлен как `impl AsRef<str>`.

**Ожидаемый результат:** для строк «кот пёс», «пёс», «бык» фрагмент «пёс» находят две строки, а фрагмент `&String::from("кот")` — одна.

**Подсказка:** превратите параметр в срез одним вызовом: `query.as_ref()`.

### Задача 3. Один типаж, два механизма

Даны типаж `Codec` и три кодека: `Upper`, `Mask`, `Plain`. Напишите три функции. `encode_generic` принимает кодек по обобщённому типу, `encode_dynamic` — через `&dyn Codec`, `encode_all` применяет к тексту каждый кодек из списка.

**Ожидаемый результат:** `encode_generic(&Upper, "кот")` даёт «КОТ»; `encode_dynamic(&Mask, "кот")` даёт «***»; для списка из `Upper` и `Mask` функция `encode_all` возвращает `["КОТ", "***"]`.

**Подсказка:** в первых двух функциях достаточно вызвать `codec.encode(text)`. В третьей пригодятся `iter`, `map` и `collect` (урок 6.5).

### Задача 4. Внутри запечатанного типажа

В файле есть модуль `alerts` с запечатанным типажом `Priority`. Добавьте внутрь модуля третий тип `Reminder` с уровнем 0: объявите структуру, реализуйте для неё `Priority` и выдайте ей печать в модуле `private`.

**Ожидаемый результат:** `Reminder.level()` равно 0. Попробуйте затем реализовать `Priority` для своей структуры снаружи модуля `alerts` — компилятор не позволит.

**Подсказка:** действуйте по образцу `Regular`: его блок `impl`, нуль вместо единицы и одна строка `impl Sealed for super::Reminder;`.

### Задача 5 со звёздочкой

Напишите функцию `codec_by_name`: по имени она возвращает кодек в `Box`. Имена: «upper» — `Upper`, «mask» — `Mask`, всё остальное — `Plain`.

**Ожидаемый результат:** `codec_by_name("upper").encode("кот")` даёт «КОТ», а неизвестное имя «шифр» оставляет текст без изменений.

**Подсказка:** возвращаемый тип — `Box<dyn Codec>`. В ветках `match` создайте `Box` через `Box::new`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Функция только читает текст, а вызывающие передают то `&str`, то `&String`. Какая запись параметра самая универсальная?

а) `text: String`  
б) `text: impl Into<String>`  
в) `text: impl AsRef<str>`  
г) `text: Box<str>`

**2.** Функция сохраняет текст в поле структуры. Что принять?

а) `impl Into<String>`  
б) `&str`  
в) `impl AsRef<str>`  
г) `&String`

**3.** Чем плох параметр `title: String`, если функцию часто вызывают с литералом?

а) ничем: это самый гибкий вариант  
б) функция станет небезопасной  
в) строку нельзя будет изменить  
г) вызывающему придётся копировать строку

**4.** Что такое запечатанный типаж?

а) типаж без методов  
б) типаж, который нельзя реализовать вне его крейта  
в) типаж только для `dyn Trait`  
г) типаж с атрибутом `#[must_use]`

**5.** Как запечатывают типаж?

а) атрибутом `#[sealed]`  
б) приватным методом  
в) приватным супертрейтом  
г) приватной структурой

**6.** Что делает `#[must_use]` на функции?

а) выдаёт предупреждение, если результат проигнорирован  
б) запрещает использовать результат  
в) заставляет обрабатывать `Result` через `?`  
г) превращает функцию в константу

**7.** Что делает `#[non_exhaustive]` на открытом перечислении?

а) запрещает добавлять варианты  
б) обязывает чужой код оставлять в `match` ветку `_`  
в) скрывает варианты от `Debug`  
г) действует только внутри родного крейта

**8.** Префикс `into_` в имени метода означает, что метод…

а) возвращает ссылку  
б) выделяет память  
в) расходует `self`  
г) может завершиться ошибкой

**9.** По правилам API Guidelines геттер поля `title` называется…

а) `get_title`  
б) `title_value`  
в) `fetch_title`  
г) `title`

**10.** Когда в поле структуры лучше хранить `Box<dyn Trait>`, а не параметр `T: Trait`?

а) всегда: так меньше кода  
б) когда конкретный тип выбирается во время выполнения  
в) когда нужна максимальная скорость вызова  
г) никогда

## Итоги

### Шпаргалка

| Запись или правило | Что делает |
|---|---|
| `text: &str` | читает; достаточно, когда аргументы — строки |
| `text: impl AsRef<str>` | читает что угодно строкоподобное, без копий |
| `text: impl Into<String>` | забирает владение без лишних копий |
| `as_`, `to_`, `into_` | бесплатно; с созданием нового значения; расходуя `self` |
| `note.text()` | геттер назван полем, без `get_` |
| `pub trait Priority: private::Sealed` | запечатанный типаж: реализация только внутри крейта |
| `#[must_use = "…"]` | предупреждение при игнорировании результата |
| `#[non_exhaustive]` | чужой код обязан оставить ветку `_` и не может создать значение литералом |

### Что вы теперь умеете

- [ ] выбирать между `&str`, `impl AsRef<str>`, `String` и `impl Into<String>`;
- [ ] называть методы с префиксами `as_`, `to_`, `into_` по их цене;
- [ ] объяснять, когда в поле структуры нужен `Box<dyn Trait>`;
- [ ] запечатывать типаж через приватный супертрейт;
- [ ] применять `#[must_use]` и `#[non_exhaustive]`;
- [ ] описывать функции: примеры, ошибки, паники;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Полный список правил | [Rust API Guidelines: чек-лист](https://rust-lang.github.io/api-guidelines/checklist.html) · [о рекомендациях](https://rust-lang.github.io/api-guidelines/about.html) |
| Имена методов и геттеров | [API Guidelines: Naming](https://rust-lang.github.io/api-guidelines/naming.html) |
| Гибкие параметры | [API Guidelines: Flexibility](https://rust-lang.github.io/api-guidelines/flexibility.html) · [std: `AsRef`](https://doc.rust-lang.org/std/convert/trait.AsRef.html) · [`Into`](https://doc.rust-lang.org/std/convert/trait.Into.html) |
| Типы вместо `bool` и `Option` | [API Guidelines: Type safety](https://rust-lang.github.io/api-guidelines/type-safety.html) |
| Запечатанные типажи | [API Guidelines: Future proofing](https://rust-lang.github.io/api-guidelines/future-proofing.html) · [std: `SliceIndex`](https://doc.rust-lang.org/std/slice/trait.SliceIndex.html) |
| `#[must_use]` и `#[non_exhaustive]` | [Справочник: диагностические атрибуты](https://doc.rust-lang.org/reference/attributes/diagnostics.html) · [атрибуты системы типов](https://doc.rust-lang.org/reference/attributes/type_system.html) · [Cargo: SemVer](https://doc.rust-lang.org/cargo/reference/semver.html) |
| Понятные ошибки | [API Guidelines: Dependability](https://rust-lang.github.io/api-guidelines/dependability.html) |
| Документация интерфейса | [API Guidelines: Documentation](https://rust-lang.github.io/api-guidelines/documentation.html) |
| `dyn Trait` и `impl Trait` | [Rust by Example: `dyn`](https://doc.rust-lang.org/rust-by-example/trait/dyn.html) · [`impl Trait`](https://doc.rust-lang.org/rust-by-example/trait/impl_trait.html) |
| Настройка линтов | [Cargo: таблица `lints`](https://doc.rust-lang.org/cargo/reference/lints.html) · [rustc: предупреждения по умолчанию](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html) |
| Ошибки урока | [E0277](https://doc.rust-lang.org/error_codes/E0277.html) · [E0004](https://doc.rust-lang.org/error_codes/E0004.html) |

---

<details>
<summary>Ответы на тест</summary>

**1.** в) — `AsRef<str>` принимает `&str`, `&String`, `String` и даже `&&str`, не требуя ни копии, ни владения.

**2.** а) — функции нужна `String` в поле; `Into` принимает и литерал, и готовую строку, не заставляя копировать.

**3.** г) — с параметром `String` при каждом вызове с литералом придётся писать `to_string()`.

**4.** б) — запечатанный типаж реализуют только внутри родного крейта, поэтому его можно менять без поломок.

**5.** в) — пустой супертрейт в приватном модуле: снаружи его имя не видно, условие не выполнить.

**6.** а) — результат можно проигнорировать только явно: `let _ = …`.

**7.** б) — без ветки `_` чужой `match` не скомпилируется (E0004).

**8.** в) — метод расходует значение, как `into_bytes` у `String`.

**9.** г) — геттер называется полем: `title`.

**10.** б) — при типе, который выбирается во время выполнения, без `Box<dyn Trait>` не обойтись.

</details>
