# 5.6. Собственные ошибки

**Модуль:** 5. Дженерики и типажи · **Урок 6 из 7**  
**Предыдущий урок:** [5.5. Динамическая диспетчеризация](05-trait-objects.md) · **Следующий урок:** [5.7. Перегрузка операторов](07-operator-overloading.md)

## Цель урока

После этого урока вы сможете:

- описывать ошибки своего кода перечислением, которое хранит подробности;
- писать для ошибки сообщение для человека — через `Display`;
- реализовывать типаж `std::error::Error` и указывать причину ошибки через `source`;
- писать `From`, чтобы оператор `?` превращал чужие ошибки в свои;
- выбирать между собственным типом ошибки и `Box<dyn Error>`.

## Теория

### Зачем нужен свой тип ошибки

До сих пор ошибкой у нас была строка с сообщением. Для учебных программ это годится, но у строки три слабости.

- Вызывающий код не может отличить одну ошибку от другой — только разбирать текст.
- Некуда положить подробности: номер строки, само неверное значение.
- Одинаковые сообщения разбросаны по программе строковыми литералами.

В уроке 4.5 появилось лекарство: перечисление, где каждый вариант — своя ошибка. Теперь дополним его до настоящего типа ошибки. Пусть функция читает из файла числа по одному в строке:

```rust
#[derive(Debug)]
enum ConfigError {
    Io(std::io::Error),
    BadLine {
        line: usize,
        text: String,
    },
}
```

Два варианта — два разных происшествия, и каждый хранит то, что важно знать о нём: первая причина — ошибка ввода-вывода, вторая — номер строки и её текст.

### `Display`: сообщение для человека

У ошибки должно быть два вида печати. `Debug` уже получен через `derive` — он показывает устройство значения и нужен разработчику. Для пользователя пишут `Display` (урок 5.3):

```rust
use std::fmt;

#[derive(Debug)]
enum ConfigError {
    Io(std::io::Error),
    BadLine {
        line: usize,
        text: String,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Io(error) => write!(f, "не удалось прочитать файл: {}", error),
            ConfigError::BadLine { line, text } => {
                write!(f, "в строке {} не число: «{}»", line, text)
            }
        }
    }
}

fn main() {
    let error = ConfigError::BadLine {
        line: 3,
        text: String::from("кот"),
    };
    println!("{}", error);
}
```

```text
в строке 3 не число: «кот»
```

Сопоставление идёт по ссылке `self`, поэтому `line` и `text` — ссылки на поля ошибки: их остаётся только напечатать, ничего не перемещается.

### `Error`: метка «это ошибка»

Типаж `std::error::Error` сообщает остальным инструментам, что тип является ошибкой. Чаще всего его реализация пуста:

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    BadLine {
        line: usize,
        cause: ParseIntError,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::BadLine { line, cause } => {
                write!(f, "в строке {} не число: {}", line, cause)
            }
        }
    }
}

impl Error for ConfigError {}
```

- Реализовать `Error` можно только для типа, у которого уже есть `Debug` и `Display`. У них всё готово.
- Остальные методы типажа имеют тела по умолчанию, поэтому пустого блока хватает.
- Что это даёт: ошибка становится «своей» для всего, что умеет работать с ошибками, — например, для `Box<dyn Error>` из конца этого урока.

### `source`: причина ошибки

Ошибка часто оказывается обёрткой: «не удалось прочитать настройки, потому что не разобралась строка, потому что `parse` вернул ошибку». Метод `source` показывает причину — ошибку уровнем ниже:

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    NotFound,
    BadLine {
        line: usize,
        cause: ParseIntError,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::NotFound => write!(f, "файл настроек не найден"),
            ConfigError::BadLine { line, cause } => {
                write!(f, "в строке {} не число: {}", line, cause)
            }
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::BadLine { cause, .. } => Some(cause as &(dyn Error + 'static)),
            ConfigError::NotFound => None,
        }
    }
}

fn main() {
    let error = ConfigError::BadLine {
        line: 3,
        cause: "кот".parse::<i32>().expect_err("это точно ошибка"),
    };
    println!("{}", error);
    let cause = error.source().expect("у ошибки есть причина");
    println!("{}", cause);
}
```

```text
в строке 3 не число: invalid digit found in string
invalid digit found in string
```

- Возвращаемый тип — `Option` со ссылкой на типаж-объект (урок 5.5): подойдёт ошибка любого типа, реализующего `Error`.
- Вариант без причины возвращает `None`.
- Образец `BadLine { cause, .. }` достаёт только нужное поле: `..` обозначает «остальные поля не важны» (урок 3.5).

### `From` для `?`: чужие ошибки становятся своими

Теперь инструмент из урока 5.4 приносит полную пользу. Функция с `?` может возвращать свой тип ошибки, если для него написан `From` от каждой чужой ошибки:

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Io(std::io::Error),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Io(error) => write!(f, "не удалось прочитать файл: {}", error),
        }
    }
}

impl Error for ConfigError {}

impl From<std::io::Error> for ConfigError {
    fn from(error: std::io::Error) -> Self {
        ConfigError::Io(error)
    }
}

fn read_settings(path: &str) -> Result<String, ConfigError> {
    let text = std::fs::read_to_string(path)?;
    Ok(text)
}

fn main() {
    println!("{}", read_settings("rust-course-absent-file.txt").is_err());
}
```

```text
true
```

Вывод получен для отсутствующего файла: функция вернула `Err`. Обратите внимание на строку с `read_to_string`: в ней нет ни `match`, ни `map_err`. Оператор `?` сам обернул ошибку ввода-вывода в `ConfigError::Io` — ведь теперь известно, как это сделать. Без `From` та же строка не компилируется:

```rust,compile_fail,E0277
use std::num::ParseIntError;

#[derive(Debug)]
enum ParseError {
    Empty,
}

fn parse_number(text: &str) -> Result<i32, ParseError> {
    let number = text.parse::<i32>()?;
    Ok(number)
}

fn main() {}
```

```text
error[E0277]: the trait bound `ParseError: From<ParseIntError>` is not satisfied
```

### `Box<dyn Error>`: любая ошибка

Для небольших программ свой тип — лишняя работа. Стандартная библиотека уже реализовала `From` от любой ошибки к типу `Box<dyn Error>` — «ящик с ошибкой» из урока 4.7. Функция с таким типом ошибки принимает через `?` всё подряд:

```rust,ignore
fn load_number(path: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    let number = text.trim().parse::<i32>()?;
    Ok(number)
}
```

Правило выбора:

| Ситуация | Что выбрать |
|---|---|
| небольшая программа, утилита, сценарий | `Box<dyn Error>` |
| библиотека или крупный модуль, где ошибки нужно различать | своё перечисление |
| учебная задача с одной-двумя возможными ошибками | `Result<T, String>` — допустимо |

В настоящих проектах boilerplate сокращают библиотеки: `thiserror` умеет выводить `Display` и `Error` для перечисления ошибок, а `anyhow` даёт удобный «ящик» с любыми ошибками. Вы встретитесь с ними в Модуле 15.

> **Запомните.** Своя ошибка — это перечисление с данными, `Display` для человека, `Error` для инструментов и `From` для каждой чужой ошибки, которую функция встречает через `?`.

## Примеры

### Пример 1. Числа из файла

Функция читает файл и превращает каждую строку в число. Два вида отказов описаны одним перечислением, а файл настроек `numbers.txt` содержит строки «10», «кот», «20».

```rust
use std::error::Error;
use std::fmt;
use std::fs;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Io(std::io::Error),
    BadLine {
        line: usize,
        cause: ParseIntError,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Io(error) => write!(f, "не удалось прочитать файл: {}", error),
            ConfigError::BadLine { line, cause } => {
                write!(f, "в строке {} не число: {}", line, cause)
            }
        }
    }
}

impl Error for ConfigError {}

impl From<std::io::Error> for ConfigError {
    fn from(error: std::io::Error) -> Self {
        ConfigError::Io(error)
    }
}

fn load_numbers(path: &str) -> Result<Vec<i32>, ConfigError> {
    let text = fs::read_to_string(path)?;
    let mut numbers = Vec::new();
    let mut number = 1;
    for line in text.lines() {
        if line.trim().is_empty() {
            number += 1;
            continue;
        }
        let value = line
            .trim()
            .parse::<i32>()
            .map_err(|cause| ConfigError::BadLine { line: number, cause })?;
        numbers.push(value);
        number += 1;
    }
    Ok(numbers)
}

fn main() {
    match load_numbers("numbers.txt") {
        Ok(numbers) => println!("Прочитано чисел: {}", numbers.len()),
        Err(error) => println!("Ошибка настроек: {}", error),
    }
}
```

```console
$ cargo run
Ошибка настроек: в строке 2 не число: invalid digit found in string
```

- Ошибка чтения файла прошла через `?`: её обернул `From`.
- Ошибку разбора пришлось оборачивать через `map_err` — заодно к ней добавился номер строки, которого у чужой ошибки нет.
- В `main` одна строка печатает любое из двух происшествий понятным текстом: `Display` сам выбирает сообщение по варианту.

### Пример 2. Вызывающий различает ошибки

Строка этого не умеет, а перечисление — да: на один вариант реагируем особо, остальные показываем как есть.

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum AgeError {
    NotANumber(ParseIntError),
    OutOfRange(i32),
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AgeError::NotANumber(cause) => write!(f, "возраст должен быть числом: {}", cause),
            AgeError::OutOfRange(value) => write!(f, "возраст вне диапазона: {}", value),
        }
    }
}

impl Error for AgeError {}

impl From<ParseIntError> for AgeError {
    fn from(cause: ParseIntError) -> Self {
        AgeError::NotANumber(cause)
    }
}

fn parse_age(text: &str) -> Result<u8, AgeError> {
    let value: i32 = text.trim().parse()?;
    if value < 0 || value > 150 {
        return Err(AgeError::OutOfRange(value));
    }
    Ok(value as u8)
}

fn main() {
    let inputs = ["30", "300", "кот"];
    for text in inputs {
        match parse_age(text) {
            Ok(age) => println!("Возраст: {}", age),
            Err(AgeError::OutOfRange(value)) => {
                println!("{} не бывает: нужно от 0 до 150", value)
            }
            Err(error) => println!("Ошибка ввода: {}", error),
        }
    }
}
```

```text
Возраст: 30
300 не бывает: нужно от 0 до 150
Ошибка ввода: возраст должен быть числом: invalid digit found in string
```

Ошибка диапазона получает собственную реакцию с подсказкой — из её данных взято само неверное число. Остальные ошибки попадают в общую ветку и печатаются через `Display`.

### Пример 3. `Box<dyn Error>` в маленькой программе

Три шага, три разных ошибки — и ни одного `From`: у ящика они уже есть.

```rust,no_run
use std::error::Error;
use std::fs;
use std::process::ExitCode;

fn double_file(source: &str, target: &str) -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(source)?;
    let number: i32 = text.trim().parse()?;
    fs::write(target, format!("{}\n", number * 2))?;
    Ok(())
}

fn main() -> ExitCode {
    match double_file("number.txt", "doubled.txt") {
        Ok(()) => {
            println!("Готово");
            ExitCode::SUCCESS
        }
        Err(error) => {
            println!("Ошибка: {}", error);
            ExitCode::from(1)
        }
    }
}
```

Ошибка любого из трёх шагов доходит до `main`, где печатается понятное сообщение, а программа завершается с кодом 1. Отличать ошибки здесь не нужно — значит, писать своё перечисление незачем.

## Практика

Задачи этого урока — в `m05-generics-traits/practice/src/lesson_06.rs`. Проверка — из папки `m05-generics-traits/practice`: `cargo test lesson_06`.

### Задача 1. Сообщения математических ошибок

Для `MathError` напишите `Display`: «деление на ноль»; для отрицательного числа — «корень из отрицательного числа: -4», где вместо -4 стоит само число. Блок `impl std::error::Error for MathError {}` уже стоит в файле: как только появится `Display`, у ошибки будет всё нужное типажу `Error`. Ожидаемый результат: `to_string()` возвращает эти сообщения.

### Задача 2. Функции с ошибками

Напишите `divide` — деление целых чисел, а на ноль — `DivisionByZero` — и `sqrt` — квадратный корень, а из отрицательного — `NegativeRoot` с самим числом. Ожидаемый результат: `divide(10, 2)` даёт `Ok(5)`; `sqrt(9.0)` даёт `Ok(3.0)`; в остальных случаях — нужные варианты ошибки.

Подсказка: корень считает метод `value.sqrt()` у `f64`.

### Задача 3. Возраст с настоящей ошибкой

Реализуйте `From<ParseIntError> for SettingsError` и функцию `parse_age`: текст разбирается в число через `?`, затем проверяется диапазон от 0 до 150. Ожидаемый результат: «30» даёт `Ok(30)`; «300» — `OutOfRange(300)`; «кот» — `NotANumber` с причиной внутри.

### Задача 4. Печать и причина

Для `SettingsError` напишите `Display` («возраст должен быть числом: …» и «возраст вне диапазона: …») и метод `source`: у `NotANumber` причина есть — ошибка разбора; у `OutOfRange` её нет. Ожидаемый результат: у ошибки разбора `source()` даёт `Some`, у ошибки диапазона — `None`.

Подсказка: в образце `NotANumber(cause)` переменная `cause` — уже ссылка; её и возвращайте в `Some`.

### Задача 5 со звёздочкой. Любая ошибка

Напишите `load_number`: она читает файл и разбирает его содержимое в число, возвращая `Result<i32, Box<dyn Error>>`. Ожидаемый результат: для файла с текстом « 42 » — `Ok(42)`; для отсутствующего файла — `Err`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Почему перечисление лучше строки в роли типа ошибки?

а) оно короче пишется  
б) варианты можно различать в `match` и хранить в них подробности  
в) оно не требует `Debug`  
г) строки в Rust медленные

**2.** Для кого предназначена печать через `Display`?

а) для компилятора  
б) для журнала отладки  
в) для тестов  
г) для пользователя: понятное сообщение

**3.** Что должно быть у типа, чтобы для него можно было реализовать `Error`?

а) `Debug` и `Display`  
б) `Clone` и `Copy`  
в) `PartialEq` и `Hash`  
г) `Default`

**4.** Что означает пустой блок `impl Error for MyError {}`?

а) типаж не реализован  
б) метод `source` вернёт ошибку  
в) обязательные методы уже есть у типа, остальные взяты по умолчанию  
г) ошибку нельзя напечатать

**5.** Для чего нужен метод `source`?

а) чтобы получить исходный текст программы  
б) чтобы показать причину — ошибку уровнем ниже  
в) чтобы превратить ошибку в строку  
г) чтобы удалить ошибку

**6.** Что делает `?`, если ошибка выражения имеет другой тип, чем ошибка функции?

а) превращает её через `From` в тип ошибки функции  
б) паникует  
в) игнорирует ошибку  
г) превращает её в `None`

**7.** Какую ошибку сообщит компилятор, если нужного `From` нет?

а) E0038  
б) E0184  
в) E0308  
г) E0277

**8.** Когда выбирают `Box<dyn Error>`?

а) в библиотеках с десятком ошибок  
б) всегда  
в) в небольших программах, где ошибки не нужно различать  
г) когда ошибки нет

**9.** Почему библиотека должна возвращать конкретный тип ошибки, а не `Box<dyn Error>`?

а) чтобы код был длиннее  
б) вызывающий код сможет реагировать на варианты по-разному  
в) чтобы не писать `Display`  
г) так требует компилятор

**10.** Что печатает `println!("{}", error)` для своего типа ошибки?

а) внутреннее устройство значения  
б) имя файла, где произошла ошибка  
в) адрес в памяти  
г) сообщение из реализации `Display`

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `#[derive(Debug)] enum ConfigError { … }` | перечисление ошибок с подробностями |
| `impl fmt::Display for ConfigError` | сообщение для человека |
| `impl Error for ConfigError {}` | метка «это ошибка» |
| `fn source(&self) -> Option<&(dyn Error + 'static)>` | причина ошибки уровнем ниже |
| `impl From<ЧужаяОшибка> for ConfigError` | `?` превращает чужие ошибки в свои |
| `Box<dyn Error>` | любая ошибка; `?` работает без вашего `From` |

### Что вы теперь умеете

- [ ] описывать ошибки перечислением с данными;
- [ ] писать `Display` и реализовывать типаж `Error`;
- [ ] указывать причину ошибки через `source`;
- [ ] писать `From`, чтобы `?` превращал чужие ошибки в свои;
- [ ] выбирать между своим типом ошибки и `Box<dyn Error>`;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Ошибки — в книге | [Книга, гл. 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) ([перевод](https://doc.rust-lang.ru/book/ch09-02-recoverable-errors-with-result.html)) |
| Сам типаж | [std: `Error`](https://doc.rust-lang.org/std/error/trait.Error.html) · [модуль `error`](https://doc.rust-lang.org/std/error/index.html) |
| Печать ошибки | [std: `Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html) · [`Debug`](https://doc.rust-lang.org/std/fmt/trait.Debug.html) |
| Превращение ошибок | [std: `From`](https://doc.rust-lang.org/std/convert/trait.From.html) · [`ParseIntError`](https://doc.rust-lang.org/std/num/struct.ParseIntError.html) |
| Любая ошибка | [std: `Box`](https://doc.rust-lang.org/std/boxed/struct.Box.html) |
| Краткие примеры | [Rust by Example: несколько типов ошибок](https://doc.rust-lang.org/rust-by-example/error/multiple_error_types.html) · [свой тип ошибки](https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/define_error_type.html) |
| Готовые библиотеки | [`thiserror`](https://docs.rs/thiserror/latest/thiserror/) · [`anyhow`](https://docs.rs/anyhow/latest/anyhow/) |
| Надёжные интерфейсы | [Руководство по API Rust: надёжность](https://rust-lang.github.io/api-guidelines/dependability.html) |
| Ошибки из урока | [Индекс ошибок: E0277](https://doc.rust-lang.org/error_codes/E0277.html) |

---

<details>
<summary>Ответы на тест</summary>

**1.** б) — у каждого варианта своё имя и свои данные; строку можно только показать.

**2.** г) — `Display` пишет понятное сообщение; `Debug` показывает устройство значения разработчику.

**3.** а) — `Error` требует `Debug` и `Display`, остальным методам хватает тел по умолчанию.

**4.** в) — пустой блок — тоже реализация: все методы типажа у типа уже есть.

**5.** б) — `source` ведёт к ошибке, которая вызвала данную; так собирается цепочка причин.

**6.** а) — перед возвратом `?` превращает ошибку через `From` в тип ошибки функции.

**7.** г) — E0277: компилятор не находит нужного `From`.

**8.** в) — когда ошибки достаточно показать; в библиотеках нужен конкретный тип.

**9.** б) — по вариантам перечисления вызывающий выбирает свою реакцию; ящик этого не позволяет.

**10.** г) — `{}` вызывает `Display`; устройство значения показал бы `{:?}`.

</details>
