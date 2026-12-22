# Проект модуля 6. «Анализатор логов»

**Модуль:** 6. Замыкания и итераторы · **Проект**  
**Предыдущий урок:** [6.6. Свои итераторы](06-own-iterators.md) · **Дальше:** [Экзамен по модулю 6](exam.md)

## Постановка

Анализатор журналов читает журнал сервера, разбирает каждую строку в запись и печатает отчёт: сколько записей и каких уровней, какой период они покрывают, какие ошибки встречались, активность по часам и статистику медленных ответов.

Проект собирает вместе всё пройденное в модуле:

- замыкания в адаптерах `filter`, `map` и `filter_map` (уроки 6.1 и 6.4);
- итератор как обычное значение: разбор времени через `split` и `next` (урок 6.3);
- цепочка `lines().enumerate().filter(…)` и сборка в `Result` (уроки 6.4 и 6.5);
- свёртка со словарём-аккумулятором и потребители `max`, `sum`, `last` (урок 6.5);
- собственный итератор `HourGroups` (урок 6.6);
- ошибки, файлы и `ExitCode` из Модуля 4.

Формат строки журнала: `ЧЧ:ММ:СС УРОВЕНЬ Текст сообщения`. Уровней четыре: `DEBUG`, `INFO`, `WARN`, `ERROR`. Программа запускается без аргументов — тогда разбирает встроенный образец — или с именем файла журнала.

Главная идея проекта: **журнал — это поток записей.** Разбор, отбор и подсчёты записаны короткими функциями, каждая из которых принимает итератор или срез и делает одно дело. Промежуточных копий данных нет: от строки текста до строки отчёта запись проходит через цепочку, не раскладываясь на временные коллекции.

## Что понадобится

Уроки 6.1–6.6 и проект Модуля 4. Незнакомых методов четыре, и каждый объяснён там, где появляется: `ok_or` у `Option`, потребители `find` и `last` у итератора и `nth` у итератора аргументов командной строки.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте проект у себя на компьютере и повторяйте каждый шаг. Готовая реализация лежит в папке `project/`: сначала пройдите проект сами, а готовый код используйте для сверки.

## Этап 1. Создание проекта

```console
$ cd C:\projects
$ cargo new log_analyzer
$ cd log_analyzer
```

Внешних библиотек не нужно. В начале файла соберутся импорты из всех этапов:

```rust,ignore
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::process::ExitCode;
```

## Этап 2. Запись журнала и её разбор

Запись — структура с часом, минутой, уровнем и сообщением. Уровень — перечисление; у него есть список всех уровней и метод `name`, который возвращает имя так, как оно пишется в журнале.

```rust,ignore
/// Уровень важности записи.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    /// Все уровни — от наименее до наиболее важного.
    const ALL: [Level; 4] = [Level::Debug, Level::Info, Level::Warn, Level::Error];

    /// Имя уровня так, как оно пишется в журнале.
    fn name(self) -> &'static str {
        match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}
```

- Производные типажи нужны по делу: `PartialEq` — для сравнения `entry.level == Level::Error`, `Hash` и `Eq` — чтобы уровень стал ключом `HashMap`, `Copy` — чтобы уровень можно было забирать из записи по ссылке в `map`.
- `ALL` — ассоциированная константа: фиксированный порядок уровней для печати отчёта.

Что может пойти не так при разборе, собрано в одно перечисление. Вариант `UnknownLevel` хранит то, что встретилось в журнале:

```rust,ignore
/// Одна запись журнала.
#[derive(Debug)]
struct Entry {
    hour: u32,
    minute: u32,
    level: Level,
    message: String,
}

/// Ошибка разбора строки журнала.
#[derive(Debug)]
enum ParseError {
    MissingTime,
    MissingLevel,
    EmptyMessage,
    BadTime,
    UnknownLevel(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            ParseError::MissingTime => String::from("нет времени"),
            ParseError::MissingLevel => String::from("нет уровня"),
            ParseError::EmptyMessage => String::from("нет текста записи"),
            ParseError::BadTime => String::from("время не в формате ЧЧ:ММ:СС"),
            ParseError::UnknownLevel(level) => format!("неизвестный уровень: {}", level),
        };
        write!(f, "{}", message)
    }
}
```

Уровень ищется по имени — первым совпадением из списка всех уровней. Время разбирается как итератор: `split(':')` делит текст на куски, а `next` забирает их по одному:

```rust,ignore
/// Ищет уровень по имени из журнала.
fn level_from(text: &str) -> Option<Level> {
    Level::ALL.into_iter().find(|level| level.name() == text)
}

/// Разбирает время вида `ЧЧ:ММ:СС` и возвращает час и минуту.
fn parse_time(text: &str) -> Result<(u32, u32), ParseError> {
    let mut parts = text.split(':');
    let hour = parts.next().unwrap_or("");
    let minute = parts.next().unwrap_or("");
    let hour = hour.parse().map_err(|_| ParseError::BadTime)?;
    let minute = minute.parse().map_err(|_| ParseError::BadTime)?;
    Ok((hour, minute))
}
```

- `level_from` перебирает уровни потребителем `find`: он вызывает замыкание для каждого элемента и останавливается на первом, для которого оно вернуло `true`. Результат — этот элемент в `Some` либо `None`, если подходящего нет.
- В `parse_time` итератор `parts` — обычное значение. Два вызова `next` забирают часы и минуты; секунды не читаются — итератор просто больше не используется. `unwrap_or("")` подставляет пустую строку, если куска нет: пустая строка не разбирается как число, и ошибка будет той же — `BadTime`.
- Тип чисел подсказывает возвращаемый тип функции: `parse` понимает, что нужны `u32`.

Сам разбор записи — та же схема, только итератор идёт по словам строки:

```rust,ignore
impl Entry {
    /// Разбирает одну строку журнала.
    fn parse(line: &str) -> Result<Entry, ParseError> {
        let mut parts = line.split_whitespace();
        let time = parts.next().ok_or(ParseError::MissingTime)?;
        let level = parts.next().ok_or(ParseError::MissingLevel)?;
        let message = parts.collect::<Vec<&str>>().join(" ");
        let (hour, minute) = parse_time(time)?;
        let level = level_from(level).ok_or_else(|| ParseError::UnknownLevel(level.to_string()))?;
        if message.is_empty() {
            return Err(ParseError::EmptyMessage);
        }
        Ok(Entry {
            hour,
            minute,
            level,
            message,
        })
    }
}
```

- Метод `ok_or` превращает `None` в ошибку: `Option` становится `Result`, и дальше срабатывает `?` — приём из урока 4.5.
- Всё, что осталось в итераторе после времени и уровня, — сообщение. Потребитель `collect` собирает слова в `Vec<&str>`, а `join` склеивает их через пробел.
- `ok_or_else` — как `ok_or`, но ошибка строится только когда она нужна: в неё входит текст неизвестного уровня.

## Этап 3. Весь журнал: цепочка с номерами строк

Функция `parse_all` превращает текст журнала в вектор записей. Пустые строки не считаются за ошибки — они пропускаются. Если строка не разбирается, функция возвращает номер строки и описание ошибки:

```rust,ignore
/// Разбирает весь журнал. Пустые строки пропускаются; при ошибке
/// возвращается номер строки и описание ошибки.
fn parse_all(text: &str) -> Result<Vec<Entry>, String> {
    let numbered = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty());
    numbered
        .map(|(index, line)| {
            Entry::parse(line)
                .map_err(|error| format!("строка {}: {}", index + 1, error))
        })
        .collect()
}
```

Разберём цепочку по шагам.

1. `text.lines()` — итератор по строкам без переводов строки (урок 6.3).
2. `.enumerate()` — к каждой строке добавляется её номер, начиная с нуля (урок 6.4).
3. `.filter(…)` — пустые строки и строки из одних пробелов выпадают. Замыкание получает ссылку на пару «номер, строка»; образец `(_, line)` достаёт из неё строку.
4. `.map(…)` — строка разбирается, а ошибка превращается в текст с номером строки. Номер в `enumerate` начинается с нуля, поэтому печатается `index + 1`.
5. `.collect()` — собирает `Result`: либо `Ok` со всеми записями, либо первую `Err` (урок 6.5).

Тип сбора подсказан возвращаемым типом функции: `Result<Vec<Entry>, String>`, поэтому аннотация у `collect` не нужна.

> **Совет.** Цикл `for` с `continue` и `return Err` сделал бы то же самое в пять строк. Цепочка короче, и порядок шагов читается сверху вниз.

## Этап 4. Подсчёты на адаптерах и потребителях

Три функции отвечают на три вопроса: сколько записей каждого уровня, сколько миллисекунд в сообщении и каковы все замеры времени:

```rust,ignore
/// Считает записи по уровням.
fn count_by_level(entries: &[Entry]) -> HashMap<Level, usize> {
    entries
        .iter()
        .map(|entry| entry.level)
        .fold(HashMap::new(), |mut counts, level| {
            *counts.entry(level).or_insert(0) += 1;
            counts
        })
}

/// Находит в сообщении первое число — например, время в миллисекундах.
fn milliseconds_in(message: &str) -> Option<u32> {
    message
        .split_whitespace()
        .filter_map(|word| word.parse::<u32>().ok())
        .next()
}

/// Собирает числа из всех сообщений журнала.
fn slow_responses(entries: &[Entry]) -> Vec<u32> {
    entries
        .iter()
        .filter_map(|entry| milliseconds_in(&entry.message))
        .collect()
}
```

- `count_by_level`: `map` извлекает уровень из каждой записи, а `fold` складывает счётчики в словарь — приём из примера 1 урока 6.5. Метод `entry` с `or_insert` взят из урока 4.2.
- `milliseconds_in`: `filter_map` оставляет только те слова, которые разбираются как число, а `next` забирает первое из них. Числа нет — `next` вернёт `None`.
- `slow_responses`: `filter_map` пропускает записи без числа, а `collect` собирает оставшиеся в вектор.

Обратите внимание: в `slow_responses` тип `collect` снова подсказан возвращаемым типом — `Vec<u32>`.

## Этап 5. Собственный итератор: час за часом

Для отчёта по часам журнал нужно обойти группами: все записи одного часа — вместе. Готового адаптера для этого в уроках не было, поэтому напишем свой итератор (урок 6.6).

Итератор хранит две вещи: итератор по журналу и одну «отложенную» запись. Зачем откладывать — видно из алгоритма `next`: первая запись группы задаёт час, дальше записи читаются, пока час тот же. Но чтобы узнать, что час сменился, первую запись следующего часа уже придётся прочитать из журнала. Отбросить её нельзя — она пропадёт. Поэтому она откладывается и становится началом следующей группы:

```rust,ignore
/// Проходит по журналу час за часом: каждый элемент — час и записи этого часа.
///
/// Журнал считается упорядоченным по времени.
struct HourGroups<'a> {
    entries: std::slice::Iter<'a, Entry>,
    /// Запись, прочитанная для проверки и отложенная до следующего часа.
    pending: Option<&'a Entry>,
}

impl<'a> HourGroups<'a> {
    fn new(entries: &'a [Entry]) -> Self {
        HourGroups {
            entries: entries.iter(),
            pending: None,
        }
    }

    /// Отдаёт следующую запись: сначала отложенную, потом из журнала.
    fn take_next(&mut self) -> Option<&'a Entry> {
        match self.pending.take() {
            Some(entry) => Some(entry),
            None => self.entries.next(),
        }
    }
}

impl<'a> Iterator for HourGroups<'a> {
    type Item = (u32, Vec<&'a Entry>);

    fn next(&mut self) -> Option<Self::Item> {
        let first = self.take_next()?;
        let hour = first.hour;
        let mut group = vec![first];
        while let Some(entry) = self.entries.next() {
            if entry.hour == hour {
                group.push(entry);
            } else {
                self.pending = Some(entry);
                break;
            }
        }
        Some((hour, group))
    }
}
```

- Параметр `'a` — время жизни заимствования (уроки 2.5 и 6.6): итератор ссылается на чужой журнал и не может пережить его.
- `type Item` — пара «час, вектор ссылок на записи этого часа».
- `take_next` отдаёт сначала отложенную запись, а если её нет — берёт следующую из журнала. Метод `take` у `Option` достаёт значение из `Some` и заодно оставляет на его месте `None`, так что одна и та же запись не будет отдана дважды.
- В `next` оператор `?` срабатывает, когда журнал закончился: пустая отложенная запись и пустой итератор дают `None`.
- Цикл `while let` читает записи, пока у них тот же час. Запись с другим часом откладывается, и цикл прерывается.

Так `HourGroups` отдаёт журнал порциями — по одной на каждый час, — ни разу не скопировав ни одной записи.

## Этап 6. Отчёт и главная функция

Функция `run` печатает отчёт по тексту журнала. Каждая строка отчёта — своя небольшая цепочка:

```rust,ignore
/// Печатает отчёт по журналу.
fn run(text: &str) -> Result<(), String> {
    let entries = parse_all(text)?;
    println!("Записей: {}", entries.len());

    let counts = count_by_level(&entries);
    let by_level = Level::ALL
        .iter()
        .map(|level| {
            format!(
                "{} — {}",
                level.name(),
                counts.get(level).copied().unwrap_or(0)
            )
        })
        .collect::<Vec<String>>()
        .join(", ");
    println!("По уровням: {}", by_level);

    let first = entries.iter().next();
    let last = entries.iter().last();
    if let (Some(first), Some(last)) = (first, last) {
        println!(
            "Период: {:02}:{:02} — {:02}:{:02}",
            first.hour, first.minute, last.hour, last.minute
        );
    }

    println!("Ошибки:");
    let errors = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.level == Level::Error);
    for (index, entry) in errors {
        println!(
            "  {}. {} ({:02}:{:02})",
            index + 1,
            entry.message,
            entry.hour,
            entry.minute
        );
    }

    println!("По часам:");
    for (hour, group) in HourGroups::new(&entries) {
        let errors = group
            .iter()
            .filter(|entry| entry.level == Level::Error)
            .count();
        println!(
            "  {:02}:00 — записей {}, ошибок {}",
            hour,
            group.len(),
            errors
        );
    }

    println!("Медленные ответы:");
    let slow = slow_responses(&entries);
    match slow.iter().max() {
        Some(largest) => {
            let total: u32 = slow.iter().sum();
            let average = f64::from(total) / slow.len() as f64;
            println!(
                "  замеров {}, максимум {} мс, в среднем {:.0} мс",
                slow.len(),
                largest,
                average
            );
        }
        None => println!("  замеров нет"),
    }

    Ok(())
}
```

- Уровни печатаются в порядке `ALL`, а не в порядке словаря: `HashMap` перебирает пары в непредсказуемом порядке (урок 4.2). Поэтому `map` идёт по списку уровней и для каждого достаёт готовое число из словаря. Метод `copied` превращает `Option<&usize>` из словаря в `Option<usize>`.
- Период — это первая и последняя записи. Потребитель `next` у только что созданного итератора даёт первый элемент, а потребитель `last` доводит итератор до конца и возвращает последний. Оба возвращают `Option`, поэтому для пустого журнала строка периода не печатается.
- Список ошибок — `enumerate` и `filter`: номер записи и её текст. Перебор идёт циклом `for`, потому что у каждой записи свой `println!`.
- Отчёт по часам — цикл по `HourGroups`. Внутри каждой группы `filter` и `count` считают ошибки.
- Медленные ответы: потребитель `max` даёт наибольший замер, `sum` — сумму, а среднее — сумма, делённая на количество. Если замеров нет, `max` возвращает `None`, и печатается «замеров нет». Сумма получает тип `u32` аннотацией переменной — как в уроке 6.5.

Главная функция выбирает источник текста и запускает отчёт:

```rust,ignore
fn main() -> ExitCode {
    let path = std::env::args().nth(1);
    let text = match path {
        Some(path) => match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("Не удалось прочитать «{}»: {}", path, error);
                return ExitCode::from(1);
            }
        },
        None => String::from(SAMPLE),
    };
    match run(&text) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{}", message);
            ExitCode::from(1)
        }
    }
}
```

- `std::env::args()` — итератор по аргументам командной строки, и первый его элемент — имя самой программы. Потребитель `nth(1)` пропускает первый элемент и возвращает следующий — имя файла — либо `None`, если аргументов нет.
- Чтение файла — `fs::read_to_string` из урока 4.7. Неудача выводит сообщение в поток ошибок и завершает программу с кодом 1.
- `run` возвращает `Result<(), String>`: ошибка разбора тоже попадает в поток ошибок и даёт код 1.

Образец журнала, который разбирается без аргументов, — обычная константа:

```rust,ignore
/// Образец журнала для запуска без аргументов.
const SAMPLE: &str = "10:15:02 INFO Сервер запущен
10:15:04 WARN Медленный ответ: 850 мс
10:15:10 INFO Пользователь вошёл
10:16:01 ERROR База данных недоступна
10:16:05 INFO Повторное подключение
11:00:00 INFO Отчёт отправлен
11:02:30 WARN Медленный ответ: 960 мс
11:02:31 ERROR База данных недоступна
11:05:00 DEBUG Кэш очищен
";
```

## Этап 7. Программа целиком

Соберите все этапы в `src/main.rs` и запустите без аргументов:

```console
$ cargo run
```

```rust,ignore
//! Анализатор журналов: разбирает записи журнала и печатает отчёт.
//!
//! Формат строки журнала: `ЧЧ:ММ:СС УРОВЕНЬ Текст сообщения`.
//! Запуск без аргументов разбирает встроенный пример,
//! запуск с аргументом — файл, имя которого передано в аргументе.

use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::process::ExitCode;

/// Образец журнала для запуска без аргументов.
const SAMPLE: &str = "10:15:02 INFO Сервер запущен
10:15:04 WARN Медленный ответ: 850 мс
10:15:10 INFO Пользователь вошёл
10:16:01 ERROR База данных недоступна
10:16:05 INFO Повторное подключение
11:00:00 INFO Отчёт отправлен
11:02:30 WARN Медленный ответ: 960 мс
11:02:31 ERROR База данных недоступна
11:05:00 DEBUG Кэш очищен
";

/// Уровень важности записи.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    /// Все уровни — от наименее до наиболее важного.
    const ALL: [Level; 4] = [Level::Debug, Level::Info, Level::Warn, Level::Error];

    /// Имя уровня так, как оно пишется в журнале.
    fn name(self) -> &'static str {
        match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}

/// Одна запись журнала.
#[derive(Debug)]
struct Entry {
    hour: u32,
    minute: u32,
    level: Level,
    message: String,
}

/// Ошибка разбора строки журнала.
#[derive(Debug)]
enum ParseError {
    MissingTime,
    MissingLevel,
    EmptyMessage,
    BadTime,
    UnknownLevel(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            ParseError::MissingTime => String::from("нет времени"),
            ParseError::MissingLevel => String::from("нет уровня"),
            ParseError::EmptyMessage => String::from("нет текста записи"),
            ParseError::BadTime => String::from("время не в формате ЧЧ:ММ:СС"),
            ParseError::UnknownLevel(level) => format!("неизвестный уровень: {}", level),
        };
        write!(f, "{}", message)
    }
}

/// Ищет уровень по имени из журнала.
fn level_from(text: &str) -> Option<Level> {
    Level::ALL.into_iter().find(|level| level.name() == text)
}

/// Разбирает время вида `ЧЧ:ММ:СС` и возвращает час и минуту.
fn parse_time(text: &str) -> Result<(u32, u32), ParseError> {
    let mut parts = text.split(':');
    let hour = parts.next().unwrap_or("");
    let minute = parts.next().unwrap_or("");
    let hour = hour.parse().map_err(|_| ParseError::BadTime)?;
    let minute = minute.parse().map_err(|_| ParseError::BadTime)?;
    Ok((hour, minute))
}

impl Entry {
    /// Разбирает одну строку журнала.
    fn parse(line: &str) -> Result<Entry, ParseError> {
        let mut parts = line.split_whitespace();
        let time = parts.next().ok_or(ParseError::MissingTime)?;
        let level = parts.next().ok_or(ParseError::MissingLevel)?;
        let message = parts.collect::<Vec<&str>>().join(" ");
        let (hour, minute) = parse_time(time)?;
        let level = level_from(level).ok_or_else(|| ParseError::UnknownLevel(level.to_string()))?;
        if message.is_empty() {
            return Err(ParseError::EmptyMessage);
        }
        Ok(Entry {
            hour,
            minute,
            level,
            message,
        })
    }
}

/// Разбирает весь журнал. Пустые строки пропускаются; при ошибке
/// возвращается номер строки и описание ошибки.
fn parse_all(text: &str) -> Result<Vec<Entry>, String> {
    let numbered = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty());
    numbered
        .map(|(index, line)| {
            Entry::parse(line)
                .map_err(|error| format!("строка {}: {}", index + 1, error))
        })
        .collect()
}

/// Считает записи по уровням.
fn count_by_level(entries: &[Entry]) -> HashMap<Level, usize> {
    entries
        .iter()
        .map(|entry| entry.level)
        .fold(HashMap::new(), |mut counts, level| {
            *counts.entry(level).or_insert(0) += 1;
            counts
        })
}

/// Находит в сообщении первое число — например, время в миллисекундах.
fn milliseconds_in(message: &str) -> Option<u32> {
    message
        .split_whitespace()
        .filter_map(|word| word.parse::<u32>().ok())
        .next()
}

/// Собирает числа из всех сообщений журнала.
fn slow_responses(entries: &[Entry]) -> Vec<u32> {
    entries
        .iter()
        .filter_map(|entry| milliseconds_in(&entry.message))
        .collect()
}

/// Проходит по журналу час за часом: каждый элемент — час и записи этого часа.
///
/// Журнал считается упорядоченным по времени.
struct HourGroups<'a> {
    entries: std::slice::Iter<'a, Entry>,
    /// Запись, прочитанная для проверки и отложенная до следующего часа.
    pending: Option<&'a Entry>,
}

impl<'a> HourGroups<'a> {
    fn new(entries: &'a [Entry]) -> Self {
        HourGroups {
            entries: entries.iter(),
            pending: None,
        }
    }

    /// Отдаёт следующую запись: сначала отложенную, потом из журнала.
    fn take_next(&mut self) -> Option<&'a Entry> {
        match self.pending.take() {
            Some(entry) => Some(entry),
            None => self.entries.next(),
        }
    }
}

impl<'a> Iterator for HourGroups<'a> {
    type Item = (u32, Vec<&'a Entry>);

    fn next(&mut self) -> Option<Self::Item> {
        let first = self.take_next()?;
        let hour = first.hour;
        let mut group = vec![first];
        while let Some(entry) = self.entries.next() {
            if entry.hour == hour {
                group.push(entry);
            } else {
                self.pending = Some(entry);
                break;
            }
        }
        Some((hour, group))
    }
}

/// Печатает отчёт по журналу.
fn run(text: &str) -> Result<(), String> {
    let entries = parse_all(text)?;
    println!("Записей: {}", entries.len());

    let counts = count_by_level(&entries);
    let by_level = Level::ALL
        .iter()
        .map(|level| {
            format!(
                "{} — {}",
                level.name(),
                counts.get(level).copied().unwrap_or(0)
            )
        })
        .collect::<Vec<String>>()
        .join(", ");
    println!("По уровням: {}", by_level);

    let first = entries.iter().next();
    let last = entries.iter().last();
    if let (Some(first), Some(last)) = (first, last) {
        println!(
            "Период: {:02}:{:02} — {:02}:{:02}",
            first.hour, first.minute, last.hour, last.minute
        );
    }

    println!("Ошибки:");
    let errors = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.level == Level::Error);
    for (index, entry) in errors {
        println!(
            "  {}. {} ({:02}:{:02})",
            index + 1,
            entry.message,
            entry.hour,
            entry.minute
        );
    }

    println!("По часам:");
    for (hour, group) in HourGroups::new(&entries) {
        let errors = group
            .iter()
            .filter(|entry| entry.level == Level::Error)
            .count();
        println!(
            "  {:02}:00 — записей {}, ошибок {}",
            hour,
            group.len(),
            errors
        );
    }

    println!("Медленные ответы:");
    let slow = slow_responses(&entries);
    match slow.iter().max() {
        Some(largest) => {
            let total: u32 = slow.iter().sum();
            let average = f64::from(total) / slow.len() as f64;
            println!(
                "  замеров {}, максимум {} мс, в среднем {:.0} мс",
                slow.len(),
                largest,
                average
            );
        }
        None => println!("  замеров нет"),
    }

    Ok(())
}

fn main() -> ExitCode {
    let path = std::env::args().nth(1);
    let text = match path {
        Some(path) => match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("Не удалось прочитать «{}»: {}", path, error);
                return ExitCode::from(1);
            }
        },
        None => String::from(SAMPLE),
    };
    match run(&text) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{}", message);
            ExitCode::from(1)
        }
    }
}
```

Один запуск программы:

```text
Записей: 9
По уровням: DEBUG — 1, INFO — 4, WARN — 2, ERROR — 2
Период: 10:15 — 11:05
Ошибки:
  4. База данных недоступна (10:16)
  8. База данных недоступна (11:02)
По часам:
  10:00 — записей 5, ошибок 1
  11:00 — записей 4, ошибок 1
Медленные ответы:
  замеров 2, максимум 960 мс, в среднем 905 мс
```

Девять записей — по числу строк образца. Ошибки перечислены с номерами записей: четвёртая и восьмая. Собственный итератор разбил журнал на два часа: в десять — пять записей, в одиннадцать — четыре. Из двух замеров времени получилось среднее 905.

Свой журнал передаётся аргументом:

```console
$ cargo run server.log
```

Если в файле окажется строка с незнакомым уровнем, программа напечатает номер строки и причину, а код завершения будет равен 1:

```text
строка 2: неизвестный уровень: TRACE
```

## Финальная проверка

Перед тем как считать проект законченным, выполните в папке проекта:

```console
$ cargo fmt
$ cargo clippy
$ cargo test
$ cargo run
```

Проект засчитан, если отчёт по образцу совпадает с приведённым, тесты проходят, замечаний нет. Проверьте руками:

- пустые строки: добавьте пустую строку и строку из пробелов в середину образца — отчёт не изменится;
- незнакомый уровень: замените в образце `INFO` на `TRACE` — программа завершится с сообщением «строка N: неизвестный уровень: TRACE» и кодом 1;
- нет файла: запустите `cargo run no-such-file.log` — сообщение о чтении и код 1;
- свой журнал: сохраните несколько строк в `server.log` и передайте имя файла аргументом;
- другой час: добавьте запись с временем `12:00:00` — в отчёте появится третья группа.

## Справочная реализация

Готовый проект — в папке `project/`. Написаны семь тестов: поиск уровня по имени, разбор записи, отказ на плохих строках, номер строки в сообщении об ошибке, пропуск пустых строк, подсчёты по уровням и замерам, разбиение по часам. Прочитайте их: тесты описывают правила, о которых шла речь на этапах.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Замыкания и итераторы — в книге | [Книга, гл. 13.1](https://doc.rust-lang.org/book/ch13-01-closures.html) ([перевод](https://doc.rust-lang.ru/book/ch13-01-closures.html)) · [гл. 13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html) ([перевод](https://doc.rust-lang.ru/book/ch13-02-iterators.html)) |
| Итераторы в настоящей программе | [Книга, гл. 13.3](https://doc.rust-lang.org/book/ch13-03-improving-our-io-project.html) ([перевод](https://doc.rust-lang.ru/book/ch13-03-improving-our-io-project.html)) |
| Типажи и методы | [std: `Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html) · [`IntoIterator`](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html) · [`slice::Iter`](https://doc.rust-lang.org/std/slice/struct.Iter.html) |
| Коллекции и строки | [std: `HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) · [`String`](https://doc.rust-lang.org/std/string/struct.String.html) · [`str::lines`](https://doc.rust-lang.org/std/primitive.str.html#method.lines) |
| Аргументы и коды завершения | [std: `env::args`](https://doc.rust-lang.org/std/env/fn.args.html) · [`ExitCode`](https://doc.rust-lang.org/std/process/struct.ExitCode.html) · [`fs::read_to_string`](https://doc.rust-lang.org/std/fs/fn.read_to_string.html) |

## Задания для самостоятельного расширения

1. **Фильтр по уровню.** Примите второй аргумент — уровень, например `ERROR`, — и оставьте в списке ошибок и в отчёте по часам только записи этого уровня. Подсказка: `level_from` уже умеет превращать текст в уровень.
2. **Самая частая ошибка.** Найдите сообщение об ошибке, которое встречается чаще других: свёртка в `HashMap<String, usize>` и метод `max_by_key`.
3. **Паузы между записями.** Напишите итератор `Pairs`, который отдаёт соседние записи парами, и выведите пары, между которыми прошло больше минуты. Устройте его по образцу `HourGroups`.
4. **Порог медленности.** Добавьте в отчёт список сообщений «Медленный ответ», у которых число больше заданного, — через `filter_map`.
5. **Дата в журнале.** Расширьте разбор на формат с датой: `2026-12-20 10:15:02 INFO …`. Журналы старого формата должны читаться по-прежнему.
