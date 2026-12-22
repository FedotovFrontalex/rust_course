# 10.3. Изоляция зависимостей

**Модуль:** 10. Тестирование и качество · **Урок 3 из 7**  
**Предыдущий урок:** [10.2. Интеграционные тесты](02-integration-tests.md) · **Следующий:** [10.4. Тестирование свойств](04-property-testing.md)

## Цель урока

После этого урока вы сможете:

- объяснять, почему время, файлы и сеть мешают тесту и как выглядит код, удобный для проверки;
- выделять зависимость в типаж и подменять её фальшивкой, написанной вручную;
- настраивать моки крейта `mockall`: аргументы, число вызовов, порядок;
- проверять код с файлами во временной папке крейта `tempfile`;
- объяснять, как крейт `wiremock` подменяет HTTP-сервер.

## Теория

### Что мешает тесту

Код, который сам берётся за часы, диск и сеть, проверять трудно.

- Результат меняется от запуска к запуску: время идёт, файл в понедельник на месте, а во вторник его удалили.
- Тест оставляет следы: файлы в домашней папке, записи на чужом сервере.
- Тест работает медленно: диск и сеть на порядки медленнее памяти.
- Тест падает не по вине кода: пропало подключение, сервер на обслуживании.

Лекарство одно: код не должен сам хвататься за внешний мир. Зависимость передают ему снаружи — как аргумент, — а в тесте подставляют подмену. Подменой бывает простая реализация в памяти (фейк), объект, который только отвечает на вызовы (заглушка), объект, который запоминает вызовы (шпион), и объект с заранее записанными ожиданиями (мок). В Rust все четыре делаются одним способом — ещё одной реализацией типажа.

### Зависимость за типажом

Функция `greeting` выбирает приветствие по часу. Часы приходят к ней аргументом:

```rust
trait Clock {
    fn hour(&self) -> u32;
}

struct SystemClock;

impl Clock for SystemClock {
    fn hour(&self) -> u32 {
        // в настоящей программе здесь читают системное время
        15
    }
}

fn greeting(clock: &dyn Clock) -> String {
    if clock.hour() < 12 {
        String::from("Доброе утро")
    } else {
        String::from("Добрый день")
    }
}

fn main() {
    println!("{}", greeting(&SystemClock));
}
```

```text
Добрый день
```

Если бы `greeting` сама вызывала `SystemTime::now()`, ветку «утро» можно было бы проверить только до полудня. Сейчас достаточно второй реализации:

```rust,ignore
struct FakeClock(u32);

impl Clock for FakeClock {
    fn hour(&self) -> u32 {
        self.0
    }
}

#[test]
fn greets_in_the_morning() {
    assert_eq!(greeting(&FakeClock(8)), "Доброе утро");
}

#[test]
fn greets_in_the_afternoon() {
    assert_eq!(greeting(&FakeClock(15)), "Добрый день");
}
```

Рецепт из трёх шагов.

1. Зависимость описана узким типажом: только методы, которые нужны коду, — не весь `std::time`.
2. В программе работает настоящая реализация.
3. В тесте работает фальшивка — несколько строк без единого внешнего эффекта.

> **Правило.** Проверяемый код получает зависимости снаружи и не создаёт их сам. Это называют внедрением зависимостей: `fn plan(clock: &dyn Clock)` вместо вызова `SystemTime::now()` внутри `plan`.

### Шпион: подмена, которая запоминает

Проверить ответ мало — нужно проверить, как код обратился к зависимости. Шпион записывает каждый вызов:

```rust,ignore
use std::cell::RefCell;

struct RecordingClock {
    hour: u32,
    calls: RefCell<Vec<u32>>,
}

impl Clock for RecordingClock {
    fn hour(&self) -> u32 {
        self.calls.borrow_mut().push(self.hour);
        self.hour
    }
}

#[test]
fn asks_the_clock_once() {
    let clock = RecordingClock {
        hour: 9,
        calls: RefCell::new(Vec::new()),
    };

    assert_eq!(greeting(&clock), "Доброе утро");
    assert_eq!(*clock.calls.borrow(), [9]);
}
```

`RefCell` нужен потому, что метод типажа получает `&self`: изменить поле можно только через внутреннюю изменяемость (урок 7.4).

Вручную так делают, когда подмена простая. Когда ожиданий много — аргументы, число вызовов, порядок, — ручная подмена разрастается в отдельный модуль. Тогда берут `mockall`.

### Крейт `mockall`

Крейт `mockall` генерирует мок по типажу. Как и все средства тестирования, он идёт в зависимости для тестов:

```toml
[dev-dependencies]
mockall = "0.15"
```

```rust,ignore
use mockall::automock;

#[automock]
pub trait Clock {
    fn hour(&self) -> u32;
}
```

Атрибут `#[automock]` создаёт структуру `MockClock` с теми же методами. До первого вызова ей задают ожидания:

```rust,ignore
#[test]
fn greets_in_the_morning_with_a_mock() {
    let mut clock = MockClock::new();
    clock.expect_hour().times(1).return_const(8_u32);

    assert_eq!(greeting(&clock), "Доброе утро");
}
```

Что здесь написано:

- `expect_hour()` — ожидание для метода `hour`;
- `.times(1)` — метод должен быть вызван ровно один раз;
- `.return_const(8_u32)` — что вернуть;
- в конце теста мок уничтожается, и `mockall` проверяет все ожидания: метод не вызван или вызван лишний раз — паника, тест провален.

Порядок звеньев в цепочке значения не имеет. Обязательно настроить только возвращаемое значение.

### Аргументы: `with` и `withf`

Пусть у зависимости есть метод с аргументом:

```rust,ignore
use mockall::automock;
use mockall::predicate::eq;

#[automock]
pub trait Calendar {
    fn is_holiday(&self, day: u32) -> bool;
}
```

Условие на аргумент задаёт `with`. Ему передают предикат — значение, которое умеет отвечать «подходит ли аргумент». Готовые предикаты лежат в `mockall::predicate`: `eq`, `ne`, `gt`, `lt`.

```rust,ignore
let mut calendar = MockCalendar::new();
calendar
    .expect_is_holiday()
    .with(eq(1))
    .return_const(true);
calendar
    .expect_is_holiday()
    .with(eq(2))
    .return_const(false);

assert!(calendar.is_holiday(1));
assert!(!calendar.is_holiday(2));
assert!(calendar.is_holiday(3)); // паника: ни одно ожидание не подошло
```

Несколько ожиданий одного метода проверяются по порядку, срабатывает первое подходящее. Если не подошло ни одно — паника, и тест провален. Поэтому мок замечает и лишний вызов: `is_holiday(3)` в примере никто не ждал.

Аргументы-ссылки устроены иначе. У метода с параметром `&str` есть параметр времени жизни, и для таких методов `mockall` разрешает только `withf` — условие замыканием. Замыкание получает каждый аргумент как ссылку на его тип:

```rust,ignore
#[automock]
pub trait Notifier {
    fn send(&self, address: &str, text: &str) -> Result<(), String>;
}
```

```rust,ignore
let mut notifier = MockNotifier::new();
notifier
    .expect_send()
    .withf(|address: &str, text: &str| {
        address == "anna@example.com" && text == "встреча в пять"
    })
    .times(1)
    .returning(|_, _| Ok(()));
```

Здесь `.returning` задаёт возвращаемое значение замыканием: оно получает аргументы вызова и возвращает результат. Для метода без аргументов годится и `return_const`.

Сводка по аргументам:

| Аргумент метода | Условие | Что вернуть |
|---|---|---|
| `day: u32` | `.with(eq(1))` | `.return_const(true)` |
| `path: String` | `.with(eq(String::from("отчёт.txt")))` | `.return_const(())` |
| `address: &str`, `text: &str` | `.withf` с замыканием двух `&str` | `.returning` с замыканием |
| любой | без `with` и `withf` | подойдёт любой аргумент |

### Число вызовов и порядок

| Ожидание | Как записать |
|---|---|
| ровно два вызова | `.times(2)` |
| от одного до трёх | `.times(1..=3)` |
| вызова быть не должно | `.never()` |
| любое число вызовов | не указывать `times` |
| сначала одно, потом другое | `.in_sequence(&mut sequence)` |

Без `times` ожидание можно вызывать сколько угодно раз — это удобно для зависимости, к которой код обращается постоянно.

Порядок задаёт `Sequence`. Ожидания, добавленные в одну последовательность, должны срабатывать по очереди — хоть на одном моке, хоть на разных:

```rust,ignore
use mockall::Sequence;

let mut sequence = Sequence::new();
let mut calendar = MockCalendar::new();
calendar
    .expect_is_holiday()
    .times(1)
    .in_sequence(&mut sequence)
    .return_const(true);
let mut notifier = MockNotifier::new();
notifier
    .expect_send()
    .times(1)
    .in_sequence(&mut sequence)
    .returning(|_, _| Ok(()));
```

Теперь если код вызовет `send` раньше `is_holiday`, `mockall` объявит нарушение порядка и паникует.

Проверить ожидания можно и посреди теста: `mock.checkpoint()` сверяет всё, что задано, и сбрасывает ожидания. Так проверяют сценарий из двух частей: действие — сверка — следующее действие.

### Чего мок не заменит

- Мок проверяет общение с зависимостью, а не работу самой зависимости. Настоящие `SystemClock` и почтовый клиент проверяют отдельно.
- Подменять можно только то, что приходит снаружи. Функция, которая внутри себя создаёт соединение, моком не проверяется — сначала её переписывают на приём зависимости аргументом.
- `mockall` покрывает не всё. Методы с обобщёнными параметрами требуют ограничения `'static`, метод, возвращающий `impl Trait`, в моке возвращает `Box<dyn Trait>`. Для структур и необычных типоважей есть макрос `mock!`.
- Моки — инструмент юнит-тестов. В интеграционных тестах библиотеку проверяют целиком, с настоящими зависимостями или временными файлами.

### Файлы: `tempfile`

Файлы подменять обычно не нужно: настоящая файловая система быстрая, а изоляцию даёт отдельная папка, которая исчезает вместе с тестом. Крейт `tempfile` создаёт такие папки:

```toml
[dev-dependencies]
tempfile = "3"
```

```rust,ignore
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// Записывает число в файл и возвращает число записанных байтов.
fn save_number(path: &Path, number: u32) -> std::io::Result<usize> {
    let text = number.to_string();
    fs::write(path, &text)?;
    Ok(text.len())
}

#[test]
fn writes_the_number_to_the_file() {
    let dir = TempDir::new().expect("временная папка создана");
    let path = dir.path().join("answer.txt");

    let written = save_number(&path, 42).expect("запись прошла");

    assert_eq!(written, 2);
    assert_eq!(fs::read_to_string(&path).expect("файл читается"), "42");
}
```

`TempDir::new()` создаёт настоящую папку во временном каталоге операционной системы под уникальным именем. Когда значение `dir` выходит из области видимости, папка удаляется вместе с содержимым — даже если тест провалился на панике. Отсюда три правила.

- Каждый тест создаёт свою папку: тесты не мешают друг другу и спокойно идут параллельно.
- Ничего не пишется рядом с исходниками и в домашний каталог.
- Папку нужно оставить — `dir.keep()` вернёт её путь и отменит удаление.

Тот же приём — передача зависимости снаружи: функция получает `path` аргументом. Функция, которая хранит путь в себе, проверяется только на одной конкретной машине.

Для одного файла есть `NamedTempFile::new()`, для временного файла без имени — функция `tempfile()`.

### Сеть: `wiremock`

С HTTP-зависимостью поступают так же: тест не ходит в настоящий сервис, а поднимает рядом собственный сервер с заготовленными ответами. Это делает крейт `wiremock`:

```toml
[dev-dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
wiremock = "0.6"
```

```rust,ignore
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn reads_the_greeting() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/hello"))
        .respond_with(ResponseTemplate::new(200).set_body_string("привет"))
        .expect(1)
        .mount(&server)
        .await;

    // fetch_greeting — функция из проекта: она делает запрос по адресу сервера
    let text = fetch_greeting(&server.uri()).await;

    assert_eq!(text, "привет");
}
```

Строка за строкой: `MockServer::start()` запускает сервер на свободном порту; `Mock::given` описывает запрос — метод и путь; `respond_with` задаёт ответ — код состояния и тело; `.expect(1)` требует ровно один такой запрос; `.mount` устанавливает правило на сервер. Запрос, не подходящий ни под одно правило, получает ответ 404.

Синтаксис `async`, `await` и макрос `#[tokio::test]` разобраны в Модуле 12. Сейчас достаточно идеи: зависимость от сети осталась в программе, а из теста ушла.

### Что выбрать

| Зависимость | Как проверять |
|---|---|
| время, случайные числа | передать снаружи и подставить фальшивку или мок |
| файлы | настоящие файлы в `TempDir` |
| HTTP | `wiremock` |
| база данных | отдельная база во временной папке или тестовый сервер |
| типаж из чужого крейта | обернуть своим узким типажом и подменять его |
| то, что нельзя вынести наружу | не проверять юнит-тестом: проверить сценарием через открытый интерфейс |

## Примеры

### Пример 1. Склад: мок существует только в тестовой сборке

Настоящая зависимость — база данных склада. Коду нужна от неё одна проверка, и в типаж выносится только она:

```rust,ignore
#[cfg(test)]
use mockall::automock;

/// Остатки на складе.
#[cfg_attr(test, automock)]
pub trait Warehouse {
    fn in_stock(&self, item: &str) -> bool;
}

/// Возвращает названия товаров, которых нет в наличии.
pub fn missing(warehouse: &dyn Warehouse, items: &[&str]) -> Vec<String> {
    items
        .iter()
        .filter(|item| !warehouse.in_stock(item))
        .map(|item| String::from(*item))
        .collect()
}
```

Запись `#[cfg_attr(test, automock)]` означает: в тестовой сборке к типажу применяется атрибут `automock`, в обычной — ничего. Крейт `mockall` остаётся зависимостью для тестов и не попадает в сборку программы. Импорт атрибута ограждён так же.

Тест задаёт по одному ожиданию на каждый товар:

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_only_sold_out_items() {
        let mut warehouse = MockWarehouse::new();
        warehouse
            .expect_in_stock()
            .withf(|item: &str| item == "дрель")
            .return_const(true);
        warehouse
            .expect_in_stock()
            .withf(|item: &str| item == "пила")
            .return_const(false);

        assert_eq!(
            missing(&warehouse, &["дрель", "пила"]),
            [String::from("пила")]
        );
    }
}
```

Если `missing` перепутает аргументы или передаст не то имя, ни одно ожидание не подойдёт — и тест провалится с сообщением об этом.

### Пример 2. Заказ: две зависимости, `times` и `never`

К заказу подключается курьер. Оформление идёт строго по шагам: сначала наличие, потом отправка.

```rust,ignore
/// Доставка заказов.
#[cfg_attr(test, automock)]
pub trait Courier {
    fn ship(&self, order: u64) -> Result<String, String>;
}

/// Оформляет заказ: проверяет наличие и только потом вызывает курьера.
pub fn place_order(
    warehouse: &dyn Warehouse,
    courier: &dyn Courier,
    item: &str,
    order: u64,
) -> Result<String, String> {
    if !warehouse.in_stock(item) {
        return Err(format!("товара «{item}» нет в наличии"));
    }
    courier.ship(order)
}
```

Тест проверяет отказ — и что при отказе курьера не побеспокоили:

```rust,ignore
#[test]
fn refuses_an_order_for_a_sold_out_item() {
    let mut warehouse = MockWarehouse::new();
    warehouse
        .expect_in_stock()
        .withf(|item: &str| item == "пила")
        .times(1)
        .return_const(false);
    let mut courier = MockCourier::new();
    courier
        .expect_ship()
        .never()
        .returning(|_| Err(String::from("до отправки не должно дойти")));

    let error = place_order(&warehouse, &courier, "пила", 7).expect_err("товара нет");

    assert_eq!(error, "товара «пила» нет в наличии");
}
```

Тест следит за тремя вещами: у склада спросили ровно один раз, курьера не вызывали ни разу, сообщение об ошибке называет товар. Нарушится любое — тест станет красным.

### Пример 3. Настройки во временной папке

Функция дописывает в файл настроек параметр, если его нет. Тест готовит файл сам — во временной папке:

```rust,ignore
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// Дописывает в файл настроек строку с портом.
fn with_default_port(path: &Path, port: u32) -> std::io::Result<()> {
    let mut text = fs::read_to_string(path)?;
    text.push_str(&format!("port = {port}\n"));
    fs::write(path, text)
}

#[test]
fn adds_the_port_line() {
    let dir = TempDir::new().expect("временная папка создана");
    let path = dir.path().join("settings.conf");
    fs::write(&path, "host = localhost\n").expect("файл записан");

    with_default_port(&path, 8080).expect("файл дописан");

    assert_eq!(
        fs::read_to_string(&path).expect("файл читается"),
        "host = localhost\nport = 8080\n"
    );
}
```

Тест можно запускать сколько угодно раз подряд и параллельно с другими: каждый раз создаётся новая папка, а после теста не остаётся ничего.

## Практика

Задачи этого урока — в `m10-testing-quality/practice/src/lesson_03.rs`. Проверка — из папки `m10-testing-quality/practice`: `cargo test lesson_03`.

В файле с задачами уже описаны две зависимости — отправитель уведомлений и календарь праздников:

```rust,ignore
#[cfg(test)]
use mockall::automock;

/// Отправка уведомлений.
#[cfg_attr(test, automock)]
pub trait Notifier {
    /// Отправляет текст на адрес; `Err` — с причиной отказа.
    fn send(&self, address: &str, text: &str) -> Result<(), String>;
}

/// Календарь праздников.
#[cfg_attr(test, automock)]
pub trait Calendar {
    fn is_holiday(&self, day: u32) -> bool;
}
```

Написать нужно функции, которые работают с этими зависимостями. Тесты к ним в файле `src/lesson_03_tests.rs` используют моки `MockNotifier` и `MockCalendar` и временную папку. Прочитайте их: это образец ожиданий — условий на аргументы, числа вызовов и отказов.

### Задача 1. Посчитать доставленные

Напишите `delivered(notifier: &dyn Notifier, addresses: &[&str], text: &str) -> usize`: отправляет текст на каждый адрес и возвращает число успешных отправок. Отказ на одном адресе не мешает отправке на остальные.

**Ожидаемый результат:** если из трёх адресов один отвечает ошибкой, функция даёт 2.

**Подсказка:** получится цепочка `iter().filter(…).count()`, где в условии стоит `notifier.send(address, text).is_ok()`.

### Задача 2. До первого отказа

Напишите `notify_until_failure(notifier: &dyn Notifier, addresses: &[&str], text: &str) -> Result<usize, String>`: отправляет по порядку и останавливается на первом отказе, возвращая его причину. Если отказов не было — `Ok` с числом отправленных.

**Ожидаемый результат:** если второй адрес отвечает `Err("ящик переполнен")`, функция возвращает эту ошибку, а третий адрес ничего не получает.

**Подсказка:** цикл `for` с проверкой `if let Err(error) = notifier.send(address, text)`.

### Задача 3. Рабочие дни

Напишите `working_days(calendar: &dyn Calendar, days: &[u32]) -> Vec<u32>`: оставляет только дни, которые не праздники.

**Ожидаемый результат:** для дней 1, 2 и 3, где праздники — 1 и 3, ответ `[2]`.

**Подсказка:** `iter().copied().filter(…)`.

### Задача 4. Первый рабочий день

Напишите `first_working_day(calendar: &dyn Calendar, from: u32) -> u32`: первый день начиная с `from` включительно, который не праздник. Гарантируется, что такой день найдётся в пределах недели.

**Ожидаемый результат:** если 5 и 6 — праздники, ответ для `from`, равного 5, — 7.

**Подсказка:** `while calendar.is_holiday(day) { day += 1; }`.

### Задача 5 со звёздочкой

Напишите `merge_files(dir: &Path, names: &[&str], output: &str) -> std::io::Result<usize>`: читает перечисленные файлы из папки `dir` по порядку, склеивает содержимое и записывает в файл `output` там же. Возвращает число склеенных файлов. Если хоть один файл не читается — `Err`.

**Ожидаемый результат:** файлы `a.txt` с текстом «первый » и `b.txt` с текстом «второй» дают файл `весь.txt` с текстом «первый второй»; функция возвращает 2. Отсутствующий файл даёт `Err`.

**Подсказка:** `fs::read_to_string(dir.join(name))?` читает, `fs::write(dir.join(output), text)?` записывает. В тестах папку создаёт `TempDir::new()`.
## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Почему код, который сам читает системное время, трудно тестировать?

а) время читается слишком быстро  
б) `SystemTime` не реализует `Debug`  
в) время можно читать только из `main`  
г) результат меняется от запуска к запуску, и им нельзя управлять

**2.** Как сделать зависимость проверяемой?

а) передавать её снаружи как `&dyn Trait`  
б) переписать функцию на `unsafe`  
в) вызвать зависимость из теста ещё раз  
г) увеличить таймаут теста

**3.** Чем шпион отличается от простой фальшивки?

а) шпион возвращает только ошибки  
б) шпион работает только с файлами  
в) шпион запоминает обращения к себе  
г) ничем: это одно и то же

**4.** Что делает `#[automock]` над типажом `Notifier`?

а) реализует `Notifier` для всех типов  
б) создаёт структуру `MockNotifier`  
в) удаляет типаж из сборки  
г) добавляет в типаж метод `send`

**5.** Зачем пишут `#[cfg_attr(test, automock)]`?

а) чтобы мок существовал только в тестовой сборке  
б) чтобы отключить предупреждение линтера  
в) чтобы пропустить тест  
г) чтобы добавить крейт `mockall` в зависимости

**6.** Как указать, что метод должен быть вызван ровно два раза?

а) `.count(2)`  
б) `.twice()`  
в) `.repeat(2)`  
г) `.times(2)`

**7.** Когда мок сообщает о несбывшемся ожидании?

а) только при запуске `cargo test --release`  
б) при уничтожении мока в конце теста и при вызове `checkpoint()`  
в) никогда: ожидания только описывают поведение  
г) только в следующем тесте

**8.** Как задать условие для аргумента `address: &str`?

а) `.with(eq(address))`  
б) `.return_const(address)`  
в) `.withf(|address: &str| address == "anna@example.com")`  
г) `.times(address)`

**9.** Что делает `TempDir::new()`?

а) создаёт папку в текущем каталоге и оставляет её  
б) создаёт уникальную папку, которая удалится при выходе из области видимости  
в) очищает каталог проекта  
г) создаёт папку только в памяти

**10.** Что поднимает `wiremock` в тесте?

а) поддельный HTTP-сервер с заготовленными ответами  
б) настоящий сервер в интернете  
в) прокси-сервер  
г) файловый сервер

## Итоги

### Шпаргалка

| Что нужно | Как сделать |
|---|---|
| Проверяемая зависимость | узкий типаж, реализация в программе, фальшивка в тесте |
| Мок по типажу | `#[automock]` над `Notifier` даёт `MockNotifier::new()` |
| Мок только для тестов | `#[cfg_attr(test, automock)]` и `#[cfg(test)] use mockall::automock;` |
| Возвращаемое значение | `.return_const(значение)` или `.returning(замыкание)` |
| Аргумент без ссылки | `.with(eq(значение))` |
| Аргумент-ссылка | `.withf` с замыканием: каждый аргумент приходит по ссылке |
| Число вызовов | `.times(2)`, `.times(1..=3)`, `.never()` |
| Порядок | `let mut sequence = Sequence::new();` и `.in_sequence(&mut sequence)` |
| Проверка посреди теста | `mock.checkpoint()` |
| Временная папка | `let dir = TempDir::new()?;`, путь — `dir.path()` |
| Поддельный HTTP-сервер | `MockServer::start().await` и `Mock::given(…).mount(&server)` |

### Что вы теперь умеете

- [ ] объяснять, почему зависимости передают в код снаружи;
- [ ] подменять зависимость фальшивкой и шпионом, написанными вручную;
- [ ] настраивать моки `mockall`: аргументы, число вызовов, порядок;
- [ ] проверять код с файлами в папке `TempDir`;
- [ ] объяснять, как `wiremock` подменяет HTTP-сервер;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Крейт `mockall` | [mockall: документация крейта](https://docs.rs/mockall/latest/mockall/) · [`#[automock]`](https://docs.rs/mockall/latest/mockall/attr.automock.html) · [предикаты: `eq` и другие](https://docs.rs/mockall/latest/mockall/predicate/index.html) · [`Sequence`](https://docs.rs/mockall/latest/mockall/struct.Sequence.html) |
| Крейт `tempfile` | [tempfile: документация крейта](https://docs.rs/tempfile/latest/tempfile/) · [`TempDir`](https://docs.rs/tempfile/latest/tempfile/struct.TempDir.html) · [`tempdir`](https://docs.rs/tempfile/latest/tempfile/fn.tempdir.html) |
| Крейт `wiremock` | [wiremock: документация крейта](https://docs.rs/wiremock/latest/wiremock/) · [`MockServer`](https://docs.rs/wiremock/latest/wiremock/struct.MockServer.html) · [`ResponseTemplate`](https://docs.rs/wiremock/latest/wiremock/struct.ResponseTemplate.html) |
| Типажи-объекты | [Книга, гл. 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html) ([перевод](https://doc.rust-lang.ru/book/ch10-02-traits.html)) · [Справочник: типажи](https://doc.rust-lang.org/reference/items/traits.html) |
| Файлы и ошибки | [`std::fs`](https://doc.rust-lang.org/std/fs/index.html) · [`fs::write`](https://doc.rust-lang.org/std/fs/fn.write.html) · [`fs::read_to_string`](https://doc.rust-lang.org/std/fs/fn.read_to_string.html) · [`ErrorKind`](https://doc.rust-lang.org/std/io/enum.ErrorKind.html) |
| Внутренняя изменяемость и время | [`RefCell`](https://doc.rust-lang.org/std/cell/struct.RefCell.html) · [`SystemTime`](https://doc.rust-lang.org/std/time/struct.SystemTime.html) |

---

<details><summary>Ответы на тест</summary>

**1.** г) — результат зависит от момента запуска, и тест не может выбрать «сейчас» сам.

**2.** а) — зависимость приходит аргументом, и тест подставляет вместо неё фальшивку или мок.

**3.** в) — шпион ещё и записывает вызовы, чтобы тест проверил, как к нему обратились.

**4.** б) — атрибут генерирует структуру `MockNotifier` с методами `expect_…`.

**5.** а) — в обычной сборке атрибут не применяется, и `mockall` в программу не попадает.

**6.** г) — `.times(2)` требует ровно два вызова; диапазон записывают как `.times(1..=3)`.

**7.** б) — при уничтожении мока проверяются все ожидания, а `checkpoint()` делает это досрочно и сбрасывает их.

**8.** в) — у метода с аргументом-ссылкой есть время жизни, и `mockall` разрешает для него только `withf`.

**9.** б) — папка настоящая, лежит во временном каталоге системы и удаляется вместе со значением `TempDir`.

**10.** а) — сервер поднимается на свободном порту и отвечает заготовленными ответами; проверка идёт без сети.

</details>
