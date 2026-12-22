# Проект модуля 4. «Записная книжка»

**Модуль:** 4. Коллекции и обработка ошибок · **Проект**  
**Предыдущий урок:** [4.7. Практикум](07-practicum.md) · **Дальше:** [Экзамен по модулю 4](exam.md)

## Постановка

Консольная записная книжка. Пользователь добавляет заметки с именами, ищет их, удаляет, просматривает список, сохраняет книжку в файл и загружает её обратно. Программа работает в диалоге: печатает приглашение `книжка>`, читает строку, выполняет команду — и так до команды «выход».

Проект собирает вместе всё, что вы прошли в Модуле 4:

- `HashMap<String, String>` — заметки по именам;
- `Vec` — список имён и строки файла;
- `split_once` — разбор команды и записи файла на части;
- `Result` с понятным сообщением — для каждого отказа;
- граница программы: разбор ввода отделён от выполнения команд;
- файлы: `fs::write` и `fs::read_to_string`;
- `print!`, `flush` и `ExitCode`.

Главная идея проекта: **ни один ввод не должен уронить программу.** Опечатка в команде, забытый аргумент, отсутствующий файл, знак `;` в имени — всё это ожидаемые ситуации, и каждая получает своё сообщение.

## Что понадобится

Уроки 4.1–4.7. Новых приёмов четыре:

- `map.keys()` — перебор всех ключей отображения;
- `string.as_str()` — превращает `&String` в `&str`;
- `option.is_some()` — `true`, если в `Option` есть значение;
- `io::stdout().flush()` — немедленно выводит на экран то, что напечатано через `print!`.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте проект у себя на компьютере и повторяйте каждый шаг. Готовая реализация лежит в папке `project/`: сначала пройдите проект сами, а готовый код используйте для сверки.

## Этап 1. Создание проекта

```console
$ cd C:\projects
$ cargo new notebook
$ cd notebook
```

Внешних библиотек не нужно.

## Этап 2. Книжка: данные и методы

Книжка — это отображение «имя — текст». Все действия с заметками собраны в методах, и каждый метод сам решает, допустимо ли действие.

```rust,ignore
use std::collections::HashMap;

/// Книжка: имя заметки — её текст.
struct Notebook {
    notes: HashMap<String, String>,
}

impl Notebook {
    /// Создаёт пустую книжку.
    fn new() -> Self {
        Notebook {
            notes: HashMap::new(),
        }
    }

    /// Число заметок.
    fn len(&self) -> usize {
        self.notes.len()
    }

    /// Добавляет заметку. Отказывает, если имя пустое, содержит знак `;`
    /// или такая заметка уже есть.
    fn add(&mut self, name: String, note: String) -> Result<(), String> {
        if name.is_empty() {
            return Err(String::from("имя заметки не может быть пустым"));
        }
        if name.contains(';') {
            return Err(String::from("имя заметки не может содержать знак ;"));
        }
        if self.notes.contains_key(&name) {
            return Err(format!("заметка «{}» уже есть", name));
        }
        self.notes.insert(name, note);
        Ok(())
    }
}
```

Метод `add` возвращает `Result<(), String>`. У отказа три причины, и у каждой своё сообщение. Метод ничего не печатает: он возвращает решение, а показывать его пользователю будет `main`. Так одно и то же правило работает и в диалоге, и при чтении из файла, и в тестах.

Знак `;` запрещён в имени, потому что файл хранит записи в виде «имя;текст», — об этом на следующем этапе. Это и есть граница: правило проверяется там, где данные попадают в книжку, а не в каждой команде по отдельности.

Поиск, удаление и список имён:

```rust,ignore
    /// Текст заметки по имени.
    fn find(&self, name: &str) -> Option<&str> {
        match self.notes.get(name) {
            Some(note) => Some(note.as_str()),
            None => None,
        }
    }

    /// Удаляет заметку. Возвращает `false`, если её не было.
    fn remove(&mut self, name: &str) -> bool {
        self.notes.remove(name).is_some()
    }

    /// Имена заметок по алфавиту.
    fn names(&self) -> Vec<&str> {
        let mut names = Vec::new();
        for name in self.notes.keys() {
            names.push(name.as_str());
        }
        names.sort();
        names
    }
```

- `find` возвращает не значение, а ссылку на текст внутри книжки: копировать заметку не нужно. Метод `get` даёт `Option<&String>`, а `as_str` превращает его в `&str` — как `&String` превращается в `&str` при передаче.
- `remove` у отображения возвращает `Option` с прежним значением. Здесь само значение не нужно, важен только факт: `is_some` даёт его одним словом.
- `names` собирает ключи и сортирует их. Порядок обхода `HashMap` не обещан (урок 4.2), поэтому список и файл строятся по отсортированным именам.

Печать всех заметок идёт по тому же списку имён:

```rust,ignore
    /// Печатает все заметки.
    fn print_all(&self) {
        let names = self.names();
        if names.is_empty() {
            println!("Записная книжка пуста.");
            return;
        }
        for name in names {
            if let Some(note) = self.notes.get(name) {
                println!("{} — {}", name, note);
            }
        }
    }
```

Пустая книжка — не ошибка, но и молчать негоже: программа сообщает, что заметок нет.

## Этап 3. Файлы: `save` и `load`

Формат файла простой: каждая строка — одна заметка, имя и текст разделены знаком `;`. Функции чтения и записи вы знаете из урока 4.7: они живут в модуле `std::fs`.

```rust,ignore
    /// Записывает книжку в файл: по строке «имя;текст» на заметку.
    fn save(&self, path: &str) -> Result<(), String> {
        let mut lines = Vec::new();
        for name in self.names() {
            if let Some(note) = self.notes.get(name) {
                lines.push(format!("{};{}", name, note));
            }
        }
        let mut text = lines.join("\n");
        if !text.is_empty() {
            text.push('\n');
        }
        fs::write(path, text).map_err(|error| format!("{:?}", error.kind()))
    }
```

Строки собираются в вектор и соединяются через `join` — приём из урока 2.6. Вид ошибки ввода-вывода превращается в текст через `map_err`: `NotFound` или `PermissionDenied` понятнее, чем длинное сообщение операционной системы на английском.

```rust,ignore
    /// Читает книжку из файла. Ошибка в любой строке — отказ целиком.
    fn load(path: &str) -> Result<Self, String> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => return Err(format!("{:?}", error.kind())),
        };
        let mut notebook = Notebook::new();
        let mut number = 1;
        for line in text.lines() {
            if line.is_empty() {
                number += 1;
                continue;
            }
            let Some((name, note)) = line.split_once(';') else {
                return Err(format!("строка {}: нет знака ;", number));
            };
            notebook
                .add(String::from(name), String::from(note))
                .map_err(|message| format!("строка {}: {}", number, message))?;
            number += 1;
        }
        Ok(notebook)
    }
```

- `load` — функция без `self`: она создаёт новую книжку, а `Self` в возвращаемом типе означает «этот же тип, `Notebook`».
- Каждая строка разбирается знакомой конструкцией `let … else`, а отказ получает номер строки: в файле из тысячи записей иначе не найти, какая из них плохая.
- Заметки добавляются через готовый метод `add`. Если он отказывает — например, имя в файле повторяется, — его сообщение присоединяется к номеру строки, а вся загрузка заканчивается отказом. Половинчатая книжка не возвращается.
- Знак `;` внутри текста заметки не мешает: `split_once` режет по первому вхождению, и всё остальное остаётся текстом.
- Пустые строки пропускаются: в конце файла часто стоит лишний перевод строки.

## Этап 4. Разбор команды: граница программы

Главный принцип проекта: строка пользователя превращается в команду отдельно от выполнения. Разбор проверяет всё, что может быть не так, и возвращает либо готовую команду, либо понятный отказ.

```rust,ignore
/// Что пользователь попросил сделать.
#[derive(Debug, PartialEq)]
enum Command {
    Add { name: String, note: String },
    Find(String),
    Remove(String),
    List,
    Save(String),
    Load(String),
    Help,
    Quit,
}

/// Достаёт обязательный аргумент команды.
fn required_argument(text: &str, what: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        Err(format!("укажите {}", what))
    } else {
        Ok(String::from(text))
    }
}

/// Разбирает строку ввода в команду. Любая неверная строка — отказ
/// с объяснением, а не паника.
fn parse_command(line: &str) -> Result<Command, String> {
    let line = line.trim();
    let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
    match word {
        "справка" => Ok(Command::Help),
        "список" => Ok(Command::List),
        "выход" => Ok(Command::Quit),
        "добавить" => {
            let Some((name, note)) = rest.trim().split_once(' ') else {
                return Err(String::from("нужно имя и текст: добавить <имя> <текст>"));
            };
            Ok(Command::Add {
                name: String::from(name.trim()),
                note: String::from(note.trim()),
            })
        }
        "найти" => Ok(Command::Find(required_argument(rest, "имя заметки")?)),
        "удалить" => Ok(Command::Remove(required_argument(rest, "имя заметки")?)),
        "сохранить" => Ok(Command::Save(required_argument(rest, "имя файла")?)),
        "загрузить" => Ok(Command::Load(required_argument(rest, "имя файла")?)),
        _ => Err(format!("неизвестная команда «{}»", word)),
    }
}
```

- Перечисление `Command` перечисляет все запросы, какие программа понимает. Варианты без данных (`List`, `Help`) и с данными (`Find`, `Add`) — приёмы из урока 3.3.
- `split_once(' ')` отрезает первое слово — название команды, а `unwrap_or` подставляет всю строку, если пробела нет: так разбираются и «список», и «выход».
- У «добавить» два аргумента, поэтому остаток режется ещё раз. Лишние пробелы убирает `trim`: «добавить  Анна  Привет» разбирается так же, как «добавить Анна Привет».
- `required_argument` — общая проверка для команд с одним аргументом. Второй параметр подставляется в сообщение: «укажите имя заметки», «укажите имя файла». Аргумент `?` после вызова сразу возвращает отказ наверх.
- Ни одна ветка не обращается к элементам по индексу и не вызывает `unwrap`: неверная строка — обычный результат `Err`.

Атрибут `#[derive(Debug, PartialEq)]` понадобится тестам: они сравнивают команды и печатают различия.

## Этап 5. Главный цикл

```rust,ignore
use std::io::{self, Write};
use std::process::ExitCode;

/// Печатает список команд.
fn print_help() {
    println!("Команды:");
    println!("  справка                  — эта подсказка");
    println!("  добавить <имя> <текст>   — новая заметка");
    println!("  найти <имя>              — показать заметку");
    println!("  удалить <имя>            — удалить заметку");
    println!("  список                   — все заметки по именам");
    println!("  сохранить <файл>         — записать книжку в файл");
    println!("  загрузить <файл>         — прочитать книжку из файла");
    println!("  выход                    — закончить работу");
}

fn main() -> ExitCode {
    let mut notebook = Notebook::new();
    println!("Записная книжка. Наберите «справка», чтобы увидеть команды.");
    loop {
        print!("книжка> ");
        io::stdout().flush().expect("не удалось вывести приглашение");
        let mut line = String::new();
        let read = io::stdin().read_line(&mut line).expect("не удалось прочитать ввод");
        if read == 0 {
            break;
        }
        if line.trim().is_empty() {
            continue;
        }
        let command = match parse_command(&line) {
            Ok(command) => command,
            Err(message) => {
                println!("Ошибка: {}.", message);
                continue;
            }
        };
        match command {
            Command::Add { name, note } => match notebook.add(name, note) {
                Ok(()) => println!("Заметка добавлена."),
                Err(message) => println!("Ошибка: {}.", message),
            },
            Command::Find(name) => match notebook.find(&name) {
                Some(note) => println!("{} — {}", name, note),
                None => println!("Заметки «{}» нет.", name),
            },
            Command::Remove(name) => {
                if notebook.remove(&name) {
                    println!("Заметка удалена.");
                } else {
                    println!("Заметки «{}» нет.", name);
                }
            }
            Command::List => notebook.print_all(),
            Command::Save(path) => match notebook.save(&path) {
                Ok(()) => println!("Сохранено заметок: {}.", notebook.len()),
                Err(message) => println!("Не удалось сохранить: {}.", message),
            },
            Command::Load(path) => match Notebook::load(&path) {
                Ok(loaded) => {
                    notebook = loaded;
                    println!("Загружено заметок: {}.", notebook.len());
                }
                Err(message) => println!("Не удалось загрузить: {}.", message),
            },
            Command::Help => print_help(),
            Command::Quit => break,
        }
    }
    ExitCode::SUCCESS
}
```

Разберём главную функцию по частям.

- Приглашение печатается через `print!` — без перевода строки. Программа не обязана выводить текст немедленно, а ждать нельзя: пользователь должен увидеть приглашение до ввода. Метод `flush` заставляет вывести всё накопленное. Он описан в типаже `Write`, поэтому в строке `use std::io::{self, Write};` рядом с модулем `io` подключён и типаж. О типажах — весь Модуль 5.
- Два вызова `expect` здесь не случайны и не нарушают правило проекта. Сбой клавиатуры или экрана — не ошибка пользователя, повлиять на неё он не может. Это уже поломка самой среды, и паника честнее молчаливой работы вслепую.
- Конец ввода — `read == 0` — выходит из цикла, как в уроке 4.6.
- Пустая строка пропускается. Разбор не удался — сообщение и `continue`: цикл начинается заново, программа работает дальше.
- В большом `match` у каждой команды своя реакция. Там, где метод возвращает `Result` или `Option`, реакция разветвляется ещё раз. Обратите внимание: `notebook = loaded` заменяет книжку целиком только после успешной загрузки — при отказе старая книжка остаётся на месте.
- `main` возвращает `ExitCode::SUCCESS`: программа завершилась по команде пользователя и закончилась успешно.

## Этап 6. Программа целиком

```rust,ignore
//! Записная книжка: заметки по именам в консоли.
//!
//! Заметки хранятся в `HashMap` по именам. Программа читает команды,
//! разбирает их на границе программы — с проверкой каждой ошибки ввода —
//! и выполняет. Никакой ввод пользователя не приводит к панике.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

/// Книжка: имя заметки — её текст.
struct Notebook {
    notes: HashMap<String, String>,
}

impl Notebook {
    /// Создаёт пустую книжку.
    fn new() -> Self {
        Notebook {
            notes: HashMap::new(),
        }
    }

    /// Число заметок.
    fn len(&self) -> usize {
        self.notes.len()
    }

    /// Добавляет заметку. Отказывает, если имя пустое, содержит знак `;`
    /// или такая заметка уже есть.
    fn add(&mut self, name: String, note: String) -> Result<(), String> {
        if name.is_empty() {
            return Err(String::from("имя заметки не может быть пустым"));
        }
        if name.contains(';') {
            return Err(String::from("имя заметки не может содержать знак ;"));
        }
        if self.notes.contains_key(&name) {
            return Err(format!("заметка «{}» уже есть", name));
        }
        self.notes.insert(name, note);
        Ok(())
    }

    /// Текст заметки по имени.
    fn find(&self, name: &str) -> Option<&str> {
        match self.notes.get(name) {
            Some(note) => Some(note.as_str()),
            None => None,
        }
    }

    /// Удаляет заметку. Возвращает `false`, если её не было.
    fn remove(&mut self, name: &str) -> bool {
        self.notes.remove(name).is_some()
    }

    /// Имена заметок по алфавиту.
    fn names(&self) -> Vec<&str> {
        let mut names = Vec::new();
        for name in self.notes.keys() {
            names.push(name.as_str());
        }
        names.sort();
        names
    }

    /// Печатает все заметки.
    fn print_all(&self) {
        let names = self.names();
        if names.is_empty() {
            println!("Записная книжка пуста.");
            return;
        }
        for name in names {
            if let Some(note) = self.notes.get(name) {
                println!("{} — {}", name, note);
            }
        }
    }

    /// Записывает книжку в файл: по строке «имя;текст» на заметку.
    fn save(&self, path: &str) -> Result<(), String> {
        let mut lines = Vec::new();
        for name in self.names() {
            if let Some(note) = self.notes.get(name) {
                lines.push(format!("{};{}", name, note));
            }
        }
        let mut text = lines.join("\n");
        if !text.is_empty() {
            text.push('\n');
        }
        fs::write(path, text).map_err(|error| format!("{:?}", error.kind()))
    }

    /// Читает книжку из файла. Ошибка в любой строке — отказ целиком.
    fn load(path: &str) -> Result<Self, String> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => return Err(format!("{:?}", error.kind())),
        };
        let mut notebook = Notebook::new();
        let mut number = 1;
        for line in text.lines() {
            if line.is_empty() {
                number += 1;
                continue;
            }
            let Some((name, note)) = line.split_once(';') else {
                return Err(format!("строка {}: нет знака ;", number));
            };
            notebook
                .add(String::from(name), String::from(note))
                .map_err(|message| format!("строка {}: {}", number, message))?;
            number += 1;
        }
        Ok(notebook)
    }
}

/// Что пользователь попросил сделать.
#[derive(Debug, PartialEq)]
enum Command {
    Add { name: String, note: String },
    Find(String),
    Remove(String),
    List,
    Save(String),
    Load(String),
    Help,
    Quit,
}

/// Достаёт обязательный аргумент команды.
fn required_argument(text: &str, what: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        Err(format!("укажите {}", what))
    } else {
        Ok(String::from(text))
    }
}

/// Разбирает строку ввода в команду. Любая неверная строка — отказ
/// с объяснением, а не паника.
fn parse_command(line: &str) -> Result<Command, String> {
    let line = line.trim();
    let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
    match word {
        "справка" => Ok(Command::Help),
        "список" => Ok(Command::List),
        "выход" => Ok(Command::Quit),
        "добавить" => {
            let Some((name, note)) = rest.trim().split_once(' ') else {
                return Err(String::from("нужно имя и текст: добавить <имя> <текст>"));
            };
            Ok(Command::Add {
                name: String::from(name.trim()),
                note: String::from(note.trim()),
            })
        }
        "найти" => Ok(Command::Find(required_argument(rest, "имя заметки")?)),
        "удалить" => Ok(Command::Remove(required_argument(rest, "имя заметки")?)),
        "сохранить" => Ok(Command::Save(required_argument(rest, "имя файла")?)),
        "загрузить" => Ok(Command::Load(required_argument(rest, "имя файла")?)),
        _ => Err(format!("неизвестная команда «{}»", word)),
    }
}

/// Печатает список команд.
fn print_help() {
    println!("Команды:");
    println!("  справка                  — эта подсказка");
    println!("  добавить <имя> <текст>   — новая заметка");
    println!("  найти <имя>              — показать заметку");
    println!("  удалить <имя>            — удалить заметку");
    println!("  список                   — все заметки по именам");
    println!("  сохранить <файл>         — записать книжку в файл");
    println!("  загрузить <файл>         — прочитать книжку из файла");
    println!("  выход                    — закончить работу");
}

fn main() -> ExitCode {
    let mut notebook = Notebook::new();
    println!("Записная книжка. Наберите «справка», чтобы увидеть команды.");
    loop {
        print!("книжка> ");
        io::stdout().flush().expect("не удалось вывести приглашение");
        let mut line = String::new();
        let read = io::stdin().read_line(&mut line).expect("не удалось прочитать ввод");
        if read == 0 {
            break;
        }
        if line.trim().is_empty() {
            continue;
        }
        let command = match parse_command(&line) {
            Ok(command) => command,
            Err(message) => {
                println!("Ошибка: {}.", message);
                continue;
            }
        };
        match command {
            Command::Add { name, note } => match notebook.add(name, note) {
                Ok(()) => println!("Заметка добавлена."),
                Err(message) => println!("Ошибка: {}.", message),
            },
            Command::Find(name) => match notebook.find(&name) {
                Some(note) => println!("{} — {}", name, note),
                None => println!("Заметки «{}» нет.", name),
            },
            Command::Remove(name) => {
                if notebook.remove(&name) {
                    println!("Заметка удалена.");
                } else {
                    println!("Заметки «{}» нет.", name);
                }
            }
            Command::List => notebook.print_all(),
            Command::Save(path) => match notebook.save(&path) {
                Ok(()) => println!("Сохранено заметок: {}.", notebook.len()),
                Err(message) => println!("Не удалось сохранить: {}.", message),
            },
            Command::Load(path) => match Notebook::load(&path) {
                Ok(loaded) => {
                    notebook = loaded;
                    println!("Загружено заметок: {}.", notebook.len());
                }
                Err(message) => println!("Не удалось загрузить: {}.", message),
            },
            Command::Help => print_help(),
            Command::Quit => break,
        }
    }
    ExitCode::SUCCESS
}
```

Один сеанс работы — строки, которые набрал пользователь, начинаются с приглашения `книжка>`:

```text
Записная книжка. Наберите «справка», чтобы увидеть команды.
книжка> добавить Анна Встреча в пятницу
Заметка добавлена.
книжка> добавить Анна Другой текст
Ошибка: заметка «Анна» уже есть.
книжка> найти Анна
Анна — Встреча в пятницу
книжка> найти Вера
Заметки «Вера» нет.
книжка> добавить Борис Позвонить в мастерскую
Заметка добавлена.
книжка> список
Анна — Встреча в пятницу
Борис — Позвонить в мастерскую
книжка> удалить Вера
Заметки «Вера» нет.
книжка> удалить Борис
Заметка удалена.
книжка> сохранить notes.txt
Сохранено заметок: 1.
книжка> загрузить notes.txt
Загружено заметок: 1.
книжка> загрузить нет-такого-файла.txt
Не удалось загрузить: NotFound.
книжка> лететь
Ошибка: неизвестная команда «лететь».
книжка> добавить Анна
Ошибка: нужно имя и текст: добавить <имя> <текст>.
книжка> выход
```

Из шести ошибочных ситуаций ни одна не остановила программу. Обратите внимание: заметка «Борис» удалена до сохранения, поэтому в файле осталась одна запись, и после загрузки в книжке снова одна заметка.

## Финальная проверка

Перед тем как считать проект законченным, выполните в папке проекта:

```console
$ cargo fmt
$ cargo clippy
$ cargo test
$ cargo run
```

Проект засчитан, если команды работают, файл сохраняется и загружается, а ни одна ошибочная ситуация не приводит к панике. Проверьте вручную:

- неизвестная команда: `лететь`;
- команда без аргумента: `найти`;
- повторное добавление: `добавить Анна Ещё одна`;
- загрузка отсутствующего файла: `загрузить нет-такого-файла.txt`;
- загрузка файла с плохой строкой: создайте текстовый файл со строкой `без знака` и загрузите его.

В каждом случае программа печатает сообщение и продолжает работу.

## Справочная реализация

Готовый проект — в папке `project/`. К коду написаны семь тестов: отказ на повторное добавление, отказ на плохое имя, удаление с отчётом, сортировка имён, разбор неверных команд, разбор команды «добавить» и полный круг «сохранил — загрузил». Последний тест создаёт временный файл в папке временных файлов операционной системы и удаляет его после проверки.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Коллекции — в книге | [Книга, гл. 8.1](https://doc.rust-lang.org/book/ch08-01-vectors.html) ([перевод](https://doc.rust-lang.ru/book/ch08-01-vectors.html)) · [Книга, гл. 8.3](https://doc.rust-lang.org/book/ch08-03-hash-maps.html) ([перевод](https://doc.rust-lang.ru/book/ch08-03-hash-maps.html)) |
| Ошибки — в книге | [Книга, гл. 9.1](https://doc.rust-lang.org/book/ch09-01-unrecoverable-errors-with-panic.html) ([перевод](https://doc.rust-lang.ru/book/ch09-01-unrecoverable-errors-with-panic.html)) · [Книга, гл. 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) ([перевод](https://doc.rust-lang.ru/book/ch09-02-recoverable-errors-with-result.html)) · [Книга, гл. 9.3](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html) ([перевод](https://doc.rust-lang.ru/book/ch09-03-to-panic-or-not-to-panic.html)) |
| `HashMap` и разбор строк | [std: `HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) · [`split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once) · [`sort`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort) |
| Файлы и коды завершения | [std: `fs::write`](https://doc.rust-lang.org/std/fs/fn.write.html) · [`read_to_string`](https://doc.rust-lang.org/std/fs/fn.read_to_string.html) · [`ExitCode`](https://doc.rust-lang.org/std/process/struct.ExitCode.html) |
| Стандартный ввод-вывод | [std: `read_line`](https://doc.rust-lang.org/std/io/trait.BufRead.html#method.read_line) · [`flush`](https://doc.rust-lang.org/std/io/trait.Write.html#method.flush) · [`stdout`](https://doc.rust-lang.org/std/io/fn.stdout.html) |
| Похожая программа в книге | [Книга, гл. 12](https://doc.rust-lang.org/book/ch12-00-an-io-project.html) ([перевод](https://doc.rust-lang.ru/book/ch12-00-an-io-project.html)) |

## Задания для самостоятельного расширения

1. **Редактирование.** Добавьте команду `изменить <имя> <текст>`: она заменяет текст существующей заметки, а если заметки нет — сообщает об этом.
2. **Поиск по тексту.** Добавьте команду `искать <слово>`: она печатает имена заметок, в тексте которых встречается слово. Регистр не учитывается — поможет `to_lowercase` из урока 4.3.
3. **Теги.** Пусть у заметки есть тег: `добавить <имя> <тег> <текст>`, а команда `список <тег>` печатает только заметки с этим тегом. Придётся изменить формат файла. Позаботьтесь, чтобы файлы старого формата по-прежнему загружались.
4. **Подтверждение удаления.** Перед удалением программа спрашивает: «Удалить заметку «имя»? (да/нет)» — и читает ещё одну строку. Всё, кроме «да», отменяет удаление.
5. **Ограничение размера.** Имя — не длиннее 30 символов, текст — не длиннее 200. Проверки добавляются в метод `add` и покрываются тестами.
