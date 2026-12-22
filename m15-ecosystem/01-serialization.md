# 15.1. Сериализация

**Модуль:** 15. Экосистема · **Урок 1 из 7**  
**Предыдущий урок:** [14.6. Качество макросов](../m14-macros/06-quality.md) · **Следующий:** [15.2. CLI](02-cli.md)

## Цель урока

После этого урока вы сможете:

- объяснять, как устроена сериализация в Rust: два типажа крейта `serde` и крейты форматов;
- превращать структуры и перечисления в JSON и обратно с помощью `derive`;
- настраивать представление данных атрибутами `#[serde(…)]`: имена полей, значения по умолчанию, пропуск полей, метки перечислений;
- читать JSON без заранее известной структуры — через `serde_json::Value` и макрос `json!`;
- сохранять и читать конфигурацию в TOML;
- писать собственные реализации `Serialize` и `Deserialize` там, где `derive` не хватает.

## Теория

### Зачем нужна сериализация

**Сериализация** превращает значение программы в текст или байты, которые можно сохранить и передать, а **десериализация** собирает значение обратно. Так приходят ответы HTTP-API (обычно в JSON), так хранятся настройки программ (часто в TOML), так обмениваются данными процессы.

В другом языке для этого подошло бы отражение: программа во время выполнения заглядывает в структуру и перебирает её поля. В Rust отражения нет, поэтому крейт `serde` идёт другим путём — опирается на систему типов:

- типаж **`Serialize`** означает «умею рассказать о себе»: структура сама сообщает, какие у неё поля;
- типаж **`Deserialize`** означает «умею собрать себя»: тип сам объясняет, как из данных получить значение;
- **формат** знает, как записать этот рассказ: `serde_json` — в JSON, `toml` — в TOML, `postcard` — в компактный бинарный вид.

> **Запомните.** Тип отвечает на вопрос «что сериализуется», формат — на вопрос «во что». Одна структура с `#[derive(Serialize, Deserialize)]` пишется и читается в любом формате, для которого есть реализации `Serializer` и `Deserializer`.

Оба типажа живут в крейте `serde`. Он не знает ни про JSON, ни про TOML — только связывает типы с форматами. Поэтому в зависимостях всегда два крейта: `serde` и крейт формата.

### Первый пример: структура и JSON

Примеры урока запускаются в отдельном крейте с двумя зависимостями:

```console
$ cargo new book_json
$ cd book_json
$ cargo add serde --features derive
$ cargo add serde_json
```

Команда `cargo add` дописывает в `Cargo.toml` строки (версии — те, что были актуальны на момент написания урока):

```toml
[dependencies]
serde = { version = "1.0.230", features = ["derive"] }
serde_json = "1.0.157"
```

Возможность `derive` подключает одноимённые макросы `serde` (урок 14.4): без неё `#[derive(Serialize, Deserialize)]` не заработает.

```rust,ignore
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Book {
    title: String,
    pages: u32,
    rating: Option<f64>,
    tags: Vec<String>,
}

fn main() {
    let book = Book {
        title: String::from("Язык программирования Rust"),
        pages: 296,
        rating: Some(4.5),
        tags: vec![String::from("rust"), String::from("учебник")],
    };

    let text = serde_json::to_string(&book).expect("книга сериализуется");
    println!("{text}");

    let back: Book = serde_json::from_str(&text).expect("JSON читается");
    println!(
        "обратно: {} страниц, {:?}, {} метки",
        back.pages,
        back.rating,
        back.tags.len()
    );
}
```

```text
{"title":"Язык программирования Rust","pages":296,"rating":4.5,"tags":["rust","учебник"]}
обратно: 296 страниц, Some(4.5), 2 метки
```

Здесь три новых имени:

- `serde_json::to_string(&значение)` — сериализует в компактную строку JSON и возвращает `Result<String, serde_json::Error>`;
- `serde_json::from_str::<Тип>(&текст)` — читает значение заданного типа из строки JSON;
- `serde_json::Result<T>` — то же, что `Result<T, serde_json::Error>`; его используют в функциях, которые читают или пишут JSON.

Обе операции могут закончиться ошибкой, поэтому в примере стоит `expect`. Как обрабатывать ошибку по-настоящему, показано ниже, в разделе об ошибках.

### Что во что превращается

| В Rust | В JSON |
|---|---|
| `String`, `&str` | строка: `"текст"` |
| целые числа | число: `296` |
| `f32`, `f64` | число: `4.5` |
| `bool` | `true` или `false` |
| `Option<T>` | значение или `null` |
| `Vec<T>`, массив `[T; N]` | массив: `[1, 2, 3]` |
| `HashMap<String, T>`, `BTreeMap<String, T>` | объект: `{"ключ": значение}` |
| структура с именованными полями | объект: поле — ключ с именем поля |
| структура-кортеж `X(i32, i32)` | массив: `[0, 0]` |
| новая типовая структура `Y(i32)` | просто внутреннее значение: `0` |
| перечисление | зависит от представления; по умолчанию `{"Вариант": содержимое}` |

Таблица отражает соглашения крейта `serde_json`: у других форматов они свои. Ключи объекта — только строки, поэтому `HashMap` с ключами другого типа сериализуется с ошибкой. Русские буквы `serde_json` не экранирует: в тексте они остаются как есть.

### Атрибуты: настраиваем представление

Имена полей в Rust пишутся в змеином регистре, а JSON от чужого API часто приходит в `camelCase` — с полями, которых у вас нет, и с необязательными полями. Всё это настраивается атрибутами `#[serde(…)]`. Самые нужные:

| Атрибут | Где ставится | Что делает |
|---|---|---|
| `#[serde(rename = "имя")]` | поле, вариант, тип | сериализует и читает под другим именем |
| `#[serde(rename_all = "camelCase")]` | тип, вариант | переименовывает все поля (или варианты) по одному правилу |
| `#[serde(default)]` | поле, структура | отсутствующее поле получает `Default::default()` |
| `#[serde(default = "путь")]` | поле, структура | отсутствующее поле получает результат функции `fn() -> T` |
| `#[serde(skip)]` | поле | не записывает и не читает поле; при чтении — значение по умолчанию |
| `#[serde(skip_serializing_if = "путь")]` | поле | пропускает поле при записи, если функция `fn(&T) -> bool` вернула `true` |
| `#[serde(alias = "имя")]` | поле, вариант | при чтении принимает и другое имя |
| `#[serde(flatten)]` | поле | содержимое поля разворачивается в текущий объект |
| `#[serde(deny_unknown_fields)]` | тип | неизвестное поле при чтении — ошибка |

Пояснения к двум строкам таблицы:

- `rename_all` понимает восемь правил: `"lowercase"`, `"UPPERCASE"`, `"PascalCase"`, `"camelCase"`, `"snake_case"`, `"SCREAMING_SNAKE_CASE"`, `"kebab-case"`, `"SCREAMING-KEBAB-CASE"`.
- Без `deny_unknown_fields` неизвестные поля **игнорируются**: JSON от чужого сервиса можно читать более короткой структурой. `flatten` с `deny_unknown_fields` не сочетается — ни на внешней структуре, ни на разворачиваемой.

Частый приём — необязательное поле, которого не должно быть в документе:

```rust,ignore
#[derive(Serialize, Deserialize)]
struct Profile {
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
}
```

Блок помечен `ignore`: это фрагмент структуры — без зависимостей и без `fn main`.

При чтении поле типа `Option<T>`, которого в документе нет, получается равным `None`: атрибут `default` для него не требуется.

### Перечисления: четыре представления

Перечисление должно как-то сообщить, какой вариант записан. У `serde` четыре способа — на примере `enum Shape { Circle { radius: f64 }, Point }`:

| Представление | Атрибут над перечислением | Как записывается |
|---|---|---|
| с внешней меткой (по умолчанию) | — | `{"Circle":{"radius":2.5}}`; вариант без полей — просто `"Point"` |
| с внутренней меткой | `#[serde(tag = "kind")]` | `{"kind":"Circle","radius":2.5}` — метка лежит внутри объекта, рядом с полями |
| с соседней меткой | `#[serde(tag = "kind", content = "data")]` | `{"kind":"Circle","data":{"radius":2.5}}` — метка и содержимое как два поля |
| без метки | `#[serde(untagged)]` | `{"radius":2.5}` — варианты перебираются по порядку, побеждает первый подошедший |

Три замечания:

- внутренняя метка не подходит для перечисления с кортежными вариантами вроде `Key(char)`: такая комбинация — ошибка компиляции;
- запись без метки удобна для чтения, но при неудаче не сообщает, какой вариант не подошёл; в производительном коде она обходится дорого — тогда `Deserialize` пишут вручную;
- имена вариантов меняются так же, как имена полей: `#[serde(rename = "circle")]` над вариантом или `rename_all` над перечислением.

### Ошибки

Обе операции возвращают `Result`, и ошибка у них одна — `serde_json::Error`. У ошибки есть позиция и категория:

| Метод | Что сообщает |
|---|---|
| `line()`, `column()` | номер строки и столбца, начиная с единицы |
| `classify()` | категорию: `Category::Io`, `Category::Syntax`, `Category::Data` или `Category::Eof` |
| `is_syntax()`, `is_data()`, `is_eof()`, `is_io()` | то же в виде `bool` |

| Категория | Когда возникает |
|---|---|
| `Syntax` | текст — не JSON: пропущена кавычка, лишняя запятая |
| `Data` | текст — правильный JSON, но он не подходит типу: нет обязательного поля, у поля другой тип, неизвестный вариант перечисления |
| `Eof` | текст оборвался раньше времени |
| `Io` | не удалось прочитать или записать байты — при работе с потоком |

Ошибка данных — самая частая: она означает, что структура не совпадает с тем, что реально пришло.

> **Совет.** `serde_json::Error` реализует `std::error::Error`. В функции, которая возвращает `Box<dyn Error>`, оператор `?` работает с ним без преобразований.

### Нетипизированный JSON: `Value` и `json!`

Структура известна не всегда: значение пришло из чужого сервиса, и нужно заглянуть в пару полей. Для этого есть `serde_json::Value` — перечисление, которое изображает любой документ JSON:

```rust,ignore
enum Value {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Array(Vec<Value>),
    Object(Map<String, Value>),
}
```

Блок помечен `ignore`: это объявление типа из крейта `serde_json`, а не программа.

Со значением работают индексацией и методами-проверками:

| Запись | Результат |
|---|---|
| `value["name"]` | `&Value` по ключу; если ключа нет или тип не тот — `Value::Null` |
| `value["phones"][0]` | то же индексом — для массива |
| `value.get("name")` | `Option<&Value>`: `None`, если ключа нет |
| `value.as_str()`, `.as_i64()`, `.as_u64()`, `.as_f64()`, `.as_bool()` | `Option` со значением, если тип совпал |
| `value.is_null()` | `bool` |
| `println!("{value}")` | печатает значение как JSON |

Макрос `json!` строит `Value` из JSON-подобной записи, а внутри его скобок работают выражения Rust:

```rust,ignore
let value = json!({
    "code": 200,
    "success": true,
    "payload": [1, 2, 3],
    "count": items.len(),
});
```

Блок помечен `ignore`: это фрагмент функции `main` — список `items` и зависимость `serde_json` остались за кадром.

> **Частая ошибка.** Печатать строку из `Value` и удивляться кавычкам: `println!("{}", value["name"])` напечатает `"Анна"` вместе с кавычками, потому что значение выводится как JSON. Без кавычек даёт `value["name"].as_str().unwrap_or("")`.

### TOML: формат для конфигурации

TOML — формат конфигурационных файлов, на нём написан ваш `Cargo.toml`. Спецификация короткая: файл — текст в UTF-8, регистр имеет значение, комментарий начинается с `#`, таблица открывается заголовком в квадратных скобках.

```toml
verbose = true
log_file = "app.log"

[server]
host = "localhost"
port = 8080
```

От JSON TOML отличается двумя свойствами, которые заметны при работе с `serde`:

- в TOML нет значения `null`: поле `Option<T>`, равное `None`, при записи пропускается;
- перечисление с внешней меткой, кортеж и структура-кортеж не сериализуются: `toml::to_string` вернёт ошибку.

Функции те же по смыслу: `toml::to_string(&значение)` и `toml::from_str::<Тип>(&текст)`. Типы ошибок — `toml::ser::Error` и `toml::de::Error`. Вложенная структура превращается в таблицу `[server]`, а её поля — в пары «ключ = значение». Сначала записываются простые значения и только потом таблицы: иначе ключ попал бы в чужую таблицу.

### Собственная сериализация

`derive` покрывает большинство случаев. Когда его не хватает, есть три уровня свободы.

**Атрибут для одного поля.** `#[serde(serialize_with = "путь")]` и `#[serde(deserialize_with = "путь")]` подменяют обработку одного поля, а `#[serde(with = "модуль")]` берёт обе функции из модуля — `модуль::serialize` и `модуль::deserialize`. Так подключают, например, другой формат даты.

**Преобразование через другой тип.** `#[serde(try_from = "T")]` читает значение как `T` и превращает его через `TryFrom` — с проверкой; `#[serde(from = "T")]` и `#[serde(into = "T")]` делают то же без проверки.

**Своя реализация типажа.** `Serialize` пишут в три шага — открыть, передать поля, закрыть:

```rust,ignore
impl Serialize for Point {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("Point", 2)?;
        state.serialize_field("x", &self.x)?;
        state.serialize_field("y", &self.y)?;
        state.end()
    }
}
```

Блок помечен `ignore`: это фрагмент — структура `Point` и строки `use serde::ser::…` опущены.

`Deserialize` сложнее: тип сообщает десериализатору, что ожидает, и передаёт ему **визитёр** — объект с методами `visit_…`, по одному на каждый вид данных. Визитёр для оценки от 0 до 100:

```rust,ignore
struct ScoreVisitor;

impl<'de> Visitor<'de> for ScoreVisitor {
    type Value = Score;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("целое число от 0 до 100")
    }

    fn visit_u64<E>(self, value: u64) -> Result<Score, E>
    where
        E: de::Error,
    {
        if value <= 100 {
            Ok(Score(value as u8))
        } else {
            Err(E::custom("оценка должна быть от 0 до 100"))
        }
    }
}
```

Блок помечен `ignore`: это фрагмент — определение `Score`, строки `use` и `impl Deserialize` будут в задаче 4.

Метод `expecting` описывает ожидание; его текст попадает в сообщение об ошибке. Нереализованный метод `visit_…` возвращает ошибку «неверный тип», поэтому отрицательное число визитёр выше отклонит сам.

> **Почему так устроено.** Десериализатор не обязан следовать подсказке типа: `serde_json` для любого целого без знака вызывает `visit_u64`, а со знаком — `visit_i64`, какое бы число тип ни запросил. Поэтому визитёр реализует те методы, которые формат вызывает на самом деле.
## Примеры

Зависимости те же, что в начале урока. Для четвёртого примера добавьте ещё `cargo add toml`.

### Пример 1. Атрибуты в деле

Профиль пользователя читается из JSON, в котором может не хватать полей, зато бывают лишние.

```rust,ignore
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    id: u64,
    #[serde(default)]
    display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
}

fn main() {
    let text = r#"{"id": 7, "displayName": "Анна", "internal": true}"#;
    let profile: Profile = serde_json::from_str(text).expect("профиль читается");
    println!("{profile:?}");

    let bare: Profile = serde_json::from_str(r#"{"id": 8}"#).expect("имя необязательное");
    println!("имя по умолчанию: {:?}", bare.display_name);

    let json = serde_json::to_string(&profile).expect("профиль записан");
    println!("{json}");

    let broken = serde_json::from_str::<Profile>(r#"{"displayName": "Пётр"}"#);
    println!("ошибка данных: {}", broken.unwrap_err().is_data());
}
```

```text
Profile { id: 7, display_name: "Анна", email: None }
имя по умолчанию: ""
{"id":7,"displayName":"Анна"}
ошибка данных: true
```

Разберите по строкам:

- `#[serde(rename_all = "camelCase")]` — поля `id`, `display_name` и `email` ищутся и записываются как `id`, `displayName` и `email`;
- `#[serde(default)]` над `display_name` — полю, которого нет в документе, достаётся `String::default()`, то есть пустая строка;
- `#[serde(skip_serializing_if = "Option::is_none")]` — пустой `email` не попадает в вывод, поэтому в третьей строке вывода его нет;
- `"internal": true` — лишнее поле: структура пропускает его молча, ведь `deny_unknown_fields` не указан;
- `broken.unwrap_err()` — противоположность `unwrap`: достаёт ошибку из `Result`. Метод `is_data()` подтверждает, что текст был правильным JSON и подвёл тип — поле `id` отсутствует.

### Пример 2. Метка перечисления

Сервис присылает фигуры. Тип фигуры записан полем `kind` — это внутренняя метка. Программа читает фигуры и считает площадь.

```rust,ignore
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

fn area(text: &str) -> Result<f64, serde_json::Error> {
    let shape: Shape = serde_json::from_str(text)?;
    Ok(match shape {
        Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
        Shape::Rectangle { width, height } => width * height,
    })
}

fn main() {
    for text in [
        r#"{"kind": "circle", "radius": 2.0}"#,
        r#"{"kind": "rectangle", "width": 3.0, "height": 4.0}"#,
        r#"{"kind": "triangle"}"#,
    ] {
        match area(text) {
            Ok(area) => println!("площадь: {area:.2}"),
            Err(error) => println!("ошибка данных: {}", error.is_data()),
        }
    }
}
```

```text
площадь: 12.57
площадь: 12.00
ошибка данных: true
```

Разберите по строкам:

- `#[serde(tag = "kind", rename_all = "snake_case")]` — имя варианта ищется в поле `kind`, причём в змеином регистре: `circle`, а не `Circle`;
- `serde_json::from_str(text)?` — функция возвращает `Result`, поэтому оператор `?` передаёт ошибку вызывающему коду;
- `Ok(match shape { … })` — после чтения значение разбирается как обычное перечисление: атрибуты влияют только на запись и чтение;
- третья фигура — правильный JSON, но варианта `triangle` нет, поэтому ошибка относится к данным, а не к синтаксису.

### Пример 3. JSON без структуры

Ответ сервиса нужно только показать, поэтому тип для него не заводят: читают в `Value` и достают поля по одному.

```rust,ignore
use serde_json::{Value, json};

fn main() {
    let text = r#"
        {
            "name": "Анна",
            "age": 43,
            "phones": ["+7 900 000-00-00"]
        }
    "#;
    let value: Value = serde_json::from_str(text).expect("это JSON");
    println!("имя: {}", value["name"]);
    println!(
        "телефонов: {}",
        value["phones"].as_array().map(Vec::len).unwrap_or(0)
    );
    println!("почта: {}", value["email"]);

    let adult = value["age"].as_u64().is_some_and(|age| age >= 18);
    let summary = json!({ "name": "Анна", "adult": adult });
    println!("{summary}");

    let broken = serde_json::from_str::<Value>(r#"{"name": "Анна",}"#);
    println!("синтаксическая ошибка: {}", broken.unwrap_err().is_syntax());
}
```

```text
имя: "Анна"
телефонов: 1
почта: null
{"adult":true,"name":"Анна"}
синтаксическая ошибка: true
```

Разберите по строкам:

- `value["name"]` — индексация возвращает `&Value`; печать даёт JSON, поэтому кавычки остаются;
- `value["phones"].as_array()` — `Option<&Vec<Value>>`; `map(Vec::len)` превращает его в `Option<usize>`, а `unwrap_or(0)` подставляет ноль, если поля нет или это не массив;
- `value["email"]` — ключа нет, но и паники нет: индексация даёт `Value::Null`;
- `value["age"].as_u64()` — целое без знака читается как `u64`; `is_some_and` проверяет условие внутри `Option`;
- `json!({ … })` — собирает новый объект; без возможности `preserve_order` ключи объекта в `Value` хранятся отсортированными, поэтому `adult` стоит раньше `name`;
- `{"name": "Анна",}` — запятая перед закрывающей скобкой делает текст не-JSON, и это ошибка синтаксиса.

### Пример 4. Конфигурация в TOML

Настройки программы хранятся в файле: их читают при запуске и записывают, когда пользователь меняет что-то в диалоге.

```rust,ignore
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    verbose: bool,
    log_file: Option<String>,
    server: Server,
}

#[derive(Debug, Serialize, Deserialize)]
struct Server {
    host: String,
    port: u16,
}

fn main() {
    let config = Config {
        verbose: true,
        log_file: Some(String::from("app.log")),
        server: Server {
            host: String::from("localhost"),
            port: 8080,
        },
    };

    let text = toml::to_string(&config).expect("конфигурация записана");
    println!("{}", text.trim_end());

    let back: Config = toml::from_str(&text).expect("конфигурация читается");
    println!("порт {}", back.server.port);
}
```

```text
verbose = true
log_file = "app.log"

[server]
host = "localhost"
port = 8080
порт 8080
```

Разберите по строкам:

- `#[derive(Serialize, Deserialize)]` стоит на обеих структурах: вложенная структура тоже участвует в записи и чтении;
- `log_file: Option<String>` — при `None` ключ исчезает из документа, ведь `null` в TOML нет; при чтении отсутствующего ключа получится `None`;
- `toml::to_string(&config)` — та же схема, что у JSON: функция возвращает `Result<String, toml::ser::Error>`;
- сначала идут простые поля `verbose` и `log_file`, затем таблица `[server]`: после заголовка каждый ключ принадлежит этой таблице;
- `text.trim_end()` — убирает возможный пустой хвост, чтобы за текстом шёл ровно один перевод строки — тот, что добавляет `println!`.

## Практика

Задачи — в файле `practice/src/lesson_01.rs`. Проверка — из папки `m15-ecosystem/practice`: `cargo test lesson_01`. Зависимости уже прописаны в `Cargo.toml` практикума.

### Задача 1. Точка в JSON

Опишите две функции: `point_json(&Point) -> String` записывает точку компактным JSON вида `{"x":1,"y":2}`, а `parse_point(&str) -> Result<Point, serde_json::Error>` читает точку из такого текста.

**Ожидаемый результат:** `parse_point(&point_json(&point))` даёт исходную точку; текст без поля `x` даёт ошибку данных.

**Подсказка:** структуре `Point` не хватает `derive` с `Serialize` и `Deserialize`; для компактной записи подходит `serde_json::to_string(&point).expect("…")`.

### Задача 2. Имена и умолчания

Профиль пользователя приходит из JSON с полями `id`, `displayName` и необязательной `bio`. Опишите `user_json(&User) -> String` и `parse_user(&str) -> Result<User, serde_json::Error>`: поле `displayName` читается и пишется в `camelCase`, пустая биография не попадает в JSON, а если её нет в документе — получается `None`.

**Ожидаемый результат:** `user_json` для профиля без биографии даёт `{"id":7,"displayName":"Анна"}`; после `parse_user(r#"{"id": 7, "displayName": "Анна"}"#)` поле `bio` равно `None`.

**Подсказка:** понадобятся `rename_all` над структурой и `skip_serializing_if` над полем `bio`.

### Задача 3. Фигура с меткой

Фигуры приходят в JSON с внутренней меткой `kind`: `circle` с полем `radius`, `rectangle` с полями `width` и `height`. Опишите `area(&str) -> Result<f64, serde_json::Error>`, которая читает фигуру и возвращает её площадь.

**Ожидаемый результат:** круг радиуса 2 даёт `12.566370614359172`; прямоугольник 3 на 4 даёт `12.0`; `{"kind":"triangle"}` даёт ошибку данных.

**Подсказка:** это пример 2 урока; число «пи» — `std::f64::consts::PI`.

### Задача 4. Оценка с проверкой

Дана структура `Score(pub u8)`. Реализуйте для неё `Deserialize` вручную: оценка читается из JSON с целым числом от 0 до 100, а числа вне диапазона дают ошибку с текстом «от 0 до 100». Функция `parse_score(&str) -> Result<Score, serde_json::Error>` вызывает `serde_json::from_str`.

**Ожидаемый результат:** `"100"` читается в `Score(100)`; `"101"` и `"-1"` дают ошибки; текст ошибки для `"101"` содержит «от 0 до 100».

**Подсказка:** возьмите визитёр из теории урока, а в `impl Deserialize` вызовите `deserializer.deserialize_u8(ScoreVisitor)`.

### Задача 5 со звёздочкой. Конфигурация в TOML

Опишите `config_toml(&Config) -> Result<String, toml::ser::Error>` и `parse_config(&str) -> Result<Config, toml::de::Error>`: конфигурация записывается в TOML и читается обратно, а отсутствие файла журнала означает, что ключа `log_file` в документе нет.

**Ожидаемый результат:** в тексте конфигурации есть `[server]`, `host = "localhost"` и `port = 8080`; без файла журнала ключ `log_file` отсутствует, с ним — `log_file = "app.log"` стоит до заголовка `[server]`.

**Подсказка:** структурам нужен `derive` с `Serialize` и `Deserialize`, а полю `log_file` — `skip_serializing_if = "Option::is_none"`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что делает атрибут `#[serde(rename_all = "camelCase")]` над структурой?

а) переименовывает поля при записи и чтении: `display_name` превращается в `displayName`  
б) переименовывает только сам тип  
в) переименовывает поля только при записи  
г) запрещает неизвестные поля

**2.** Поле `email: Option<String>` равно `None`. Что окажется в JSON после `serde_json::to_string`?

а) поле будет пропущено  
б) `"email": ""`  
в) `"email": null`  
г) запись закончится ошибкой

**3.** Чем `#[serde(default)]` над полем отличается от его отсутствия при чтении?

а) ничем  
б) поле перестаёт читаться  
в) при отсутствии поля вызывается паника  
г) отсутствующее поле получает `Default::default()` вместо ошибки

**4.** Как `serde_json` запишет значение `Status::Active` для `enum Status { Active, Done }` без атрибутов?

а) `0`  
б) `"Active"`  
в) `"active"`  
г) `{"Active": null}`

**5.** Какой атрибут над перечислением даёт запись `{"kind":"circle","radius":2.5}`?

а) `#[serde(untagged)]`  
б) `#[serde(tag = "kind")]`  
в) `#[serde(content = "kind")]`  
г) `#[serde(rename = "kind")]`

**6.** Вызов `serde_json::from_str::<Point>(r#"{"y": 2}"#)` для структуры с полями `x` и `y` вернул ошибку. Что даст `error.classify()`?

а) `Category::Syntax`  
б) `Category::Io`  
в) `Category::Data`  
г) `Category::Eof`

**7.** Чему равно выражение `value["nmae"]`, если `value` — объект `Value` без ключа `nmae`?

а) `Value::Null`  
б) `None`  
в) программа паникует  
г) пустая строка

**8.** Что делает `toml::to_string` с полем `log_file: Option<String>`, равным `None`?

а) пишет `log_file = null`  
б) возвращает ошибку  
в) пишет `log_file = ""`  
г) пропускает поле

**9.** Открытый вопрос. Перечислите три уровня свободы при настройке сериализации — от атрибута для поля до собственной реализации типажа — и для каждого приведите случай, когда он нужен.

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `#[derive(Serialize, Deserialize)]` | структура или перечисление пишется и читается в любом формате |
| `serde_json::to_string(&значение)` | компактный JSON; `to_string_pretty` — с отступами |
| `serde_json::from_str::<Тип>(&текст)` | читает значение типа из JSON |
| `#[serde(rename = "…")]`, `#[serde(rename_all = "camelCase")]` | другие имена полей и вариантов |
| `#[serde(default)]`, `#[serde(default = "путь")]` | значение для отсутствующего поля |
| `#[serde(skip_serializing_if = "Option::is_none")]` | не писать поле, равное `None` |
| `#[serde(deny_unknown_fields)]` | неизвестное поле — ошибка вместо игнорирования |
| `#[serde(tag = "kind")]`, `#[serde(untagged)]` | внутренняя метка перечисления; запись без метки |
| `serde_json::Value`, `value["ключ"]`, `.as_str()` | JSON без известной структуры |
| `json!({ … })` | строит `Value` из JSON-подобной записи |
| `error.classify()`, `error.is_data()` | категория ошибки: `Syntax`, `Data`, `Eof`, `Io` |
| `toml::to_string`, `toml::from_str` | запись и чтение TOML; `None` пропускается |
| `impl Visitor` с `visit_u64` и `impl Deserialize` | чтение с проверкой, которую `derive` не выражает |

### Что вы теперь умеете

- [ ] объяснять, как устроена сериализация в Rust: типажи `Serialize` и `Deserialize`, крейты форматов;
- [ ] превращать структуры и перечисления в JSON и обратно с помощью `derive`;
- [ ] настраивать имена полей, значения по умолчанию, пропуск полей и представление перечислений атрибутами `#[serde(…)]`;
- [ ] читать JSON без известной структуры через `serde_json::Value` и собирать значения макросом `json!`;
- [ ] записывать конфигурацию в TOML и читать её;
- [ ] писать собственный `Deserialize` с визитёром и находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Начало работы с serde | [Сайт serde](https://serde.rs/) · [«Using derive»](https://serde.rs/derive.html) · [`serde` на docs.rs](https://docs.rs/serde/latest/serde/) |
| Атрибуты | [«Attributes»](https://serde.rs/attributes.html) · [атрибуты типа](https://serde.rs/container-attrs.html) · [атрибуты варианта](https://serde.rs/variant-attrs.html) · [атрибуты поля](https://serde.rs/field-attrs.html) |
| Перечисления и JSON | [«Enum representations»](https://serde.rs/enum-representations.html) · [«Structs and enums in JSON»](https://serde.rs/json.html) |
| Своя реализация | [«Implementing Serialize»](https://serde.rs/impl-serialize.html) · [«Implementing Deserialize»](https://serde.rs/impl-deserialize.html) · [`Visitor`](https://docs.rs/serde/latest/serde/de/trait.Visitor.html) · [`de::Error`](https://docs.rs/serde/latest/serde/de/trait.Error.html) |
| serde_json: функции | [`serde_json`](https://docs.rs/serde_json/latest/serde_json/) · [`to_string`](https://docs.rs/serde_json/latest/serde_json/fn.to_string.html) · [`to_string_pretty`](https://docs.rs/serde_json/latest/serde_json/fn.to_string_pretty.html) · [`from_str`](https://docs.rs/serde_json/latest/serde_json/fn.from_str.html) |
| serde_json: `Value` и ошибки | [`Value`](https://docs.rs/serde_json/latest/serde_json/enum.Value.html) · [`json!`](https://docs.rs/serde_json/latest/serde_json/macro.json.html) · [`Error`](https://docs.rs/serde_json/latest/serde_json/struct.Error.html) · [`Category`](https://docs.rs/serde_json/latest/serde_json/error/enum.Category.html) |
| TOML | [Спецификация TOML 1.0](https://toml.io/en/v1.0.0) · [`toml` на docs.rs](https://docs.rs/toml/latest/toml/) · [`to_string`](https://docs.rs/toml/latest/toml/fn.to_string.html) · [`from_str`](https://docs.rs/toml/latest/toml/fn.from_str.html) |

---

<details><summary>Ответы на тест</summary>

**1.** а) — `rename_all` действует в обе стороны: и при записи, и при чтении поля ищутся по новым именам.

**2.** в) — без атрибутов `None` записывается как `null`; чтобы поле исчезло из документа, нужен `skip_serializing_if = "Option::is_none"`.

**3.** г) — без атрибута отсутствующее поле — ошибка; с атрибутом оно заполняется значением по умолчанию.

**4.** б) — вариант без полей записывается своим именем в виде строки; регистр меняет только `rename_all` над перечислением.

**5.** б) — внутренняя метка: `kind` лежит внутри объекта, рядом с полями варианта.

**6.** в) — текст был правильным JSON, но обязательного поля `x` в нём нет: это ошибка данных.

**7.** а) — индексация `Value` никогда не паникует: отсутствие ключа даёт `Value::Null`. `Option` возвращает метод `get`.

**8.** г) — в TOML нет значения `null`, поэтому пустое поле просто не попадает в документ.

**9.** Развёрнутый ответ. Первый уровень — атрибут для одного поля: `serialize_with`, `deserialize_with` или `with = "модуль"`, когда одно поле нужно записать не так, как записывает его тип, — например, дату в другом формате. Второй уровень — преобразование через другой тип: `try_from`, `from` или `into`, когда структуре соответствует чужая форма данных и есть `TryFrom`/`From`. Третий уровень — собственные реализации `Serialize` и `Deserialize`, когда нужна проверка или логика, которую атрибуты не выражают: оценка вне диапазона, вычисляемые поля, чтение из нескольких возможных форм.

</details>
