# Проект модуля 11. «Параллельный поиск по файлам»

**Модуль:** 11. Многопоточность · **Проект**  
**Предыдущий урок:** [11.8. Проектирование](08-design.md) · **Дальше:** [Экзамен по модулю 11](exam.md)

## Постановка

Нужна утилита командной строки: найти все вхождения слова в текстовых файлах папки — вместе с подпапками. Файлов тысячи, каждый небольшой. Одним потоком поиск работает честно, но медленно: пока читается один файл, остальные ядра простаивают.

Программа выполняет поиск дважды — по очереди и параллельно — и печатает оба времени с отношением между ними. Польза многопоточности показывается числами, а не убеждением.

```text
search
|-- src
|   |-- lib.rs          корень библиотеки: что видно снаружи
|   |-- matching.rs     подсчёт вхождений в одном тексте
|   |-- scan.rs         обход папки
|   |-- search.rs       два способа поиска и замер
|   `-- main.rs         программа командной строки
|-- tests
|   `-- search.rs       тесты на настоящих файлах
`-- Cargo.toml
```

Проект собирает приёмы всего модуля:

- параллелизм данных без ручного управления потоками — параллельный итератор Rayon (урок 11.7);
- порядок результатов и ошибки ввода-вывода при параллельной обработке (уроки 11.3 и 11.4);
- замер ускорения и его честная интерпретация (урок 11.8).

Главная идея проекта: **одна работа — две реализации.** Последовательный и параллельный поиск возвращают одинаковый результат, и это проверяет тест. Поэтому параллелизм можно включать спокойно: он меняет только время.

## Что понадобится

- Крейт `rayon` для параллельного итератора (урок 11.7).
- Крейт `tempfile` для тестов на настоящих файлах (урок 10.3): папка создаётся во временном каталоге системы и исчезает вместе со значением `TempDir`.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте новый крейт командой `cargo new search` и добавляйте файлы по этапам. После каждого этапа запускайте `cargo test`: тесты должны оставаться зелёными.

## Этап 1. Манифест

Зависимости две: `rayon` для библиотеки и `tempfile` для тестов. Таблица линтов требует у открытых функций разделов `# Errors` и `# Panics` (урок 10.6) — в этом проекте функций, которые паникуют, нет, а разделы `# Errors` будут у всех, кто читает файлы.

**Файл `Cargo.toml`**

```toml
[package]
name = "search"
version = "0.1.0"
edition = "2024"

[dependencies]
rayon = "1"

[dev-dependencies]
tempfile = "3"

[lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"
```

## Этап 2. Подсчёт вхождений

Самая маленькая функция проекта — и единственная, которая знает, что такое вхождение:

**Файл `src/matching.rs`**

```rust,ignore
//! Подсчёт вхождений образца в тексте.

/// Возвращает число непересекающихся вхождений `needle` в `text`.
///
/// Пустой образец не встречается ни разу.
///
/// # Examples
///
/// ```
/// use search::matching::count;
///
/// assert_eq!(count("банан ананас", "ан"), 4);
/// assert_eq!(count("банан ананас", ""), 0);
/// ```
pub fn count(text: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    text.match_indices(needle).count()
}

#[cfg(test)]
mod tests {
    use super::count;

    #[test]
    fn matches_do_not_overlap() {
        assert_eq!(count("ааа", "аа"), 1);
    }

    #[test]
    fn letters_outside_ascii_are_counted() {
        assert_eq!(count("ёжик ёж", "ёж"), 2);
    }
}
```

Метод `match_indices` ищет непересекающиеся вхождения: найдя «ан» в слове «банан» на первом месте, он продолжает с конца найденного. Пустой образец обработан отдельно — иначе `match_indices` находил бы пустое вхождение между каждыми двумя символами. Doc-тест и два модульных теста охраняют именно эти два правила.

Функция чистая: ни файлов, ни потоков. Её тесты мгновенны и не зависят от системы — на таком фундаменте остальное строится легче.

## Этап 3. Обход папки

**Файл `src/scan.rs`**

```rust,ignore
//! Обход папки и сбор текстовых файлов.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Возвращает все файлы с расширением `.txt` в папке и её подпапках.
///
/// Пути отсортированы, поэтому результат не зависит от порядка, в котором
/// файловая система отдаёт записи.
///
/// # Errors
///
/// Возвращает ошибку, если папку `root` или одну из её подпапок не удаётся прочитать.
pub fn text_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect(root, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect(directory: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "txt") {
            files.push(path);
        }
    }
    Ok(())
}
```

Рекурсивный обход собирает файлы с расширением `.txt`. Записи папки приходят в порядке файловой системы, поэтому список сортируется: от него зависит порядок результата, а значит, и возможность сравнить последовательный поиск с параллельным. Ошибка чтения любой папки останавливает обход через `?` и возвращается вызывающему.

## Этап 4. Два способа поиска и замер

**Файл `src/search.rs`**

```rust,ignore
//! Поиск по списку файлов двумя способами и замер ускорения.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rayon::prelude::*;

use crate::matching::count;
use crate::scan::text_files;

/// Итог поиска в одном файле.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Путь к файлу.
    pub path: PathBuf,
    /// Число вхождений образца.
    pub count: usize,
}

/// Время поиска по очереди и пулом потоков.
#[derive(Clone, Copy, Debug)]
pub struct Measurement {
    /// Время последовательного поиска.
    pub sequential: Duration,
    /// Время параллельного поиска.
    pub parallel: Duration,
}

impl Measurement {
    /// Во сколько раз параллельный поиск быстрее последовательного.
    pub fn speedup(&self) -> f64 {
        self.sequential.as_secs_f64() / self.parallel.as_secs_f64()
    }
}

/// Ищет `needle` во всех текстовых файлах папки `root`.
///
/// Результат отсортирован по пути к файлу. При `parallel`, равном `false`,
/// файлы читаются по очереди; иначе — пулом потоков Rayon.
///
/// # Errors
///
/// Возвращает ошибку, если папку, одну из её подпапок или один из файлов
/// не удаётся прочитать.
pub fn search_directory(root: &Path, needle: &str, parallel: bool) -> io::Result<Vec<Hit>> {
    let files = text_files(root)?;
    if parallel {
        parallel_hits(&files, needle)
    } else {
        sequential_hits(&files, needle)
    }
}

/// Выполняет поиск обоими способами и возвращает время каждого.
///
/// # Errors
///
/// Возвращает ошибку, если папку, одну из её подпапок или один из файлов
/// не удаётся прочитать.
pub fn measure(root: &Path, needle: &str) -> io::Result<Measurement> {
    let files = text_files(root)?;

    let started = Instant::now();
    sequential_hits(&files, needle)?;
    let sequential = started.elapsed();

    let started = Instant::now();
    parallel_hits(&files, needle)?;
    let parallel = started.elapsed();

    Ok(Measurement {
        sequential,
        parallel,
    })
}

fn sequential_hits(files: &[PathBuf], needle: &str) -> io::Result<Vec<Hit>> {
    files.iter().map(|path| count_in_file(path, needle)).collect()
}

fn parallel_hits(files: &[PathBuf], needle: &str) -> io::Result<Vec<Hit>> {
    files.par_iter().map(|path| count_in_file(path, needle)).collect()
}

fn count_in_file(path: &Path, needle: &str) -> io::Result<Hit> {
    let text = fs::read_to_string(path)?;
    Ok(Hit {
        path: path.to_path_buf(),
        count: count(&text, needle),
    })
}
```

Файл устроен симметрично: `sequential_hits` и `parallel_hits` отличаются только одной строкой — `iter` или `par_iter`. Остальное общее:

- `count_in_file` читает файл и превращает его в `Hit`. Ошибка чтения возвращается наружу, а не превращается в ноль: пропавший из поиска файл заметить труднее, чем упавшую программу.
- Обе функции собирают `io::Result`. У последовательного итератора это делает известный вам `collect`; у параллельного — тот же `collect`: Rayon умеет собирать результаты в `Result` и останавливается на первой ошибке.
- Порядок сохраняется при обоих способах, потому что файлы отсортированы заранее.

Функция `measure` выполняет поиск дважды и записывает время каждого. По очереди — первым: холодный кэш достаётся ему, а не параллельной версии (урок 11.8). Отношение времён считает метод `speedup`.

## Этап 5. Корень библиотеки и программа

**Файл `src/lib.rs`**

```rust,ignore
//! Поиск текста в файлах папки: последовательно и параллельно.
//!
//! Библиотека обходит папку, читает текстовые файлы и считает вхождения
//! образца. Одна и та же работа выполняется двумя способами — по очереди и
//! пулом потоков Rayon, — чтобы измерить ускорение и показать его числами.

pub mod matching;
pub mod scan;
pub mod search;

pub use search::{Hit, Measurement, measure, search_directory};
```

Модули объявлены открытыми, а главные имена выданы наружу строкой `pub use`: пользователю не нужно знать, что `search_directory` лежит в модуле `search`.

**Файл `src/main.rs`**

```rust,ignore
//! Программа `search`: ищет образец в текстовых файлах папки
//! и печатает результат вместе с замером ускорения.

use std::env;
use std::io;
use std::path::Path;
use std::process::ExitCode;

use search::{measure, search_directory};

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let Some([folder, needle]) = arguments.as_slice() else {
        eprintln!("использование: search <папка> <образец>");
        return ExitCode::from(2);
    };

    match run(Path::new(folder), needle) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ошибка: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(folder: &Path, needle: &str) -> io::Result<()> {
    let hits = search_directory(folder, needle, true)?;
    for hit in &hits {
        println!("{}\t{}", hit.path.display(), hit.count);
    }

    let files = hits.len();
    let total: usize = hits.iter().map(|hit| hit.count).sum();
    println!("файлов: {files}, вхождений: {total}");

    let measurement = measure(folder, needle)?;
    println!(
        "по очереди: {} мс, параллельно: {} мс, ускорение: {:.2}",
        measurement.sequential.as_millis(),
        measurement.parallel.as_millis(),
        measurement.speedup()
    );

    Ok(())
}
```

Аргументы разбираются вручную: крейт для командных интерфейсов появится в Модуле 15. Шаблон `let Some([folder, needle]) = arguments.as_slice() else { … }` требует ровно два аргумента — с тремя или одним программа печатает подсказку и возвращает код 2. Любая ошибка поиска превращается в сообщение и код 1.

Результат печатается построчно: путь, табуляция, число вхождений. Колонки разделены табуляцией, поэтому вывод удобно передавать другим программам.

## Этап 6. Тесты на настоящих файлах

**Файл `tests/search.rs`**

```rust,ignore
//! Интеграционные тесты библиотеки `search`: настоящие файлы
//! во временной папке.

use std::fs;
use std::path::Path;

use search::{measure, search_directory};
use tempfile::TempDir;

/// Папка с двумя текстовыми файлами и одним прочим.
fn sample_folder() -> TempDir {
    let folder = TempDir::new().expect("временная папка создаётся");
    fs::create_dir(folder.path().join("trees")).expect("подпапка создаётся");

    fs::write(folder.path().join("fruit.txt"), "банан ананас\nбанан").expect("файл записан");
    fs::write(folder.path().join("trees/trees.txt"), "банан").expect("файл записан");
    fs::write(folder.path().join("trees/ignore.dat"), "банан").expect("файл записан");
    folder
}

#[test]
fn counts_in_every_text_file() {
    let folder = sample_folder();

    let hits = search_directory(folder.path(), "банан", false).expect("поиск идёт");

    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].count, 2);
    assert_eq!(hits[1].count, 1);
    assert_eq!(
        hits[1].path.file_name().unwrap().to_str(),
        Some("trees.txt")
    );
}

#[test]
fn parallel_and_sequential_agree() {
    let folder = sample_folder();

    let sequential = search_directory(folder.path(), "банан", false).expect("поиск идёт");
    let parallel = search_directory(folder.path(), "банан", true).expect("поиск идёт");

    assert_eq!(sequential, parallel);
}

#[test]
fn empty_needle_matches_nothing() {
    let folder = sample_folder();

    let hits = search_directory(folder.path(), "", true).expect("поиск идёт");

    assert!(hits.iter().all(|hit| hit.count == 0));
}

#[test]
fn missing_folder_is_an_error() {
    let result = search_directory(Path::new("нет-такой-папки"), "банан", true);

    assert!(result.is_err());
}

#[test]
fn measurement_reports_both_runs() {
    let folder = sample_folder();

    let measurement = measure(folder.path(), "банан").expect("замер идёт");

    assert!(measurement.speedup().is_finite());
    assert!(measurement.speedup() > 0.0);
}
```

- `counts_in_every_text_file` — обход находит текстовые файлы в подпапке, не трогает прочие и сортирует результаты;
- `parallel_and_sequential_agree` — главная проверка проекта: обе реализации дают одинаковые списки;
- `empty_needle_matches_nothing` — пустой образец не находит вхождений между каждой парой символов;
- `missing_folder_is_an_error` — несуществующая папка возвращает ошибку, а не пустой список;
- `measurement_reports_both_runs` — замер выдаёт конечное положительное ускорение.

Папку собирает функция `sample_folder`: три файла в двух уровнях, один из них с чужим расширением. Каждый тест получает свою — тесты не делят файлы.

## Этап 7. Прогон и замер ускорения

Создайте рядом с проектом папку `notes`. Положите в неё файл `fruit.txt` со строками «банан ананас» и «банан», а в подпапку `trees` — файл `trees.txt` со словом «банан». Запуск:

```console
$ cargo run -- notes банан
```

Разделители в путях зависят от системы, а числа — от машины. На Windows вывод близок к такому:

```text
notes\fruit.txt   2
notes\trees\trees.txt   1
файлов: 2, вхождений: 3
по очереди: 1 мс, параллельно: 2 мс, ускорение: 0.50
```

Параллельный поиск оказался медленнее — и это честный результат. На двух крошечных файлах запуск пула и деление работы стоят дороже самого чтения. Ускорение — свойство не только кода, но и данных.

Скопируйте любой текстовый файл в новую папку двести раз под разными именами и запустите поиск на ней. Ускорение станет больше единицы и будет расти, пока чтение не упрётся в скорость диска.

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ cargo run -- notes банан
```

Проект засчитан, если первые три команды молчат или заканчиваются строками `test result: ok`, а последняя печатает таблицу и ускорение. Проверьте руками:

- одинаковый результат: вызовите `search_directory` с `false` и `true` на одной папке — списки совпадают до порядка;
- ускорение растёт с объёмом: на двух файлах оно ниже единицы, на двухстах — выше;
- число потоков: запустите с `RAYON_NUM_THREADS=1` — ускорение упадёт до единицы или ниже. В PowerShell переменную задают командой `$env:RAYON_NUM_THREADS=1`;
- аргументы: без аргументов программа печатает подсказку и возвращает код 2, с несуществующей папкой — сообщение об ошибке и код 1. Код возвращает `$LASTEXITCODE` в PowerShell и `$?` в bash;
- расширения: файл `.dat` с тем же словом в результат не попадает — это проверяет тест `counts_in_every_text_file`.

## Справочная реализация

Готовый проект — в папке `project/`: библиотека из четырёх модулей, программа командной строки и пять интеграционных тестов. Вместе с двумя модульными тестами и doc-тестом получается восемь проверок, и главная из них — равенство последовательного и параллельного результатов.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Многопоточность в книге | [Книга, гл. 16](https://doc.rust-lang.org/book/ch16-00-concurrency.html) ([перевод](https://doc.rust-lang.ru/book/ch16-00-concurrency.html)) · [гл. 16.4: `Send` и `Sync`](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html) ([перевод](https://doc.rust-lang.ru/book/ch16-04-extensible-concurrency-sync-and-send.html)) |
| Параллелизм данных | [Rayon](https://docs.rs/rayon/latest/rayon/) · [`ParallelIterator`](https://docs.rs/rayon/latest/rayon/iter/trait.ParallelIterator.html) · [`IntoParallelRefIterator`](https://docs.rs/rayon/latest/rayon/iter/trait.IntoParallelRefIterator.html) |
| Файлы и пути | [`fs::read_dir`](https://doc.rust-lang.org/std/fs/fn.read_dir.html) · [`fs::read_to_string`](https://doc.rust-lang.org/std/fs/fn.read_to_string.html) · [`Path`](https://doc.rust-lang.org/std/path/struct.Path.html) · [`str::match_indices`](https://doc.rust-lang.org/std/primitive.str.html#method.match_indices) |
| Замеры и запуск | [`Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html) · [`thread::available_parallelism`](https://doc.rust-lang.org/std/thread/fn.available_parallelism.html) · [`env::args`](https://doc.rust-lang.org/std/env/fn.args.html) · [`ExitCode`](https://doc.rust-lang.org/std/process/struct.ExitCode.html) |

## Задания для самостоятельного расширения

1. **Кривая ускорения.** Добавьте третий аргумент — число потоков. Перед поиском настройте пул: `ThreadPoolBuilder::new().num_threads(n).build_global()`. Прогоните папку из двухсот файлов на 1, 2, 4 и 8 потоках и запишите ускорение в таблицу. Подсказка: глобальный пул настраивается один раз — аргумент обрабатывают до первого вызова Rayon (урок 11.7).
2. **Без учёта регистра.** Добавьте флаг `--ignore-case`: пока флаг не задан, вхождения различаются по регистру. Подсказка: приведите обе строки методом `to_lowercase` и считайте по приведённому тексту — у некоторых букв длина при этом меняется.
3. **Большие файлы.** Не читайте файл целиком: пройдите по строкам через `BufReader` и считайте вхождения в каждой. Подсказка: вхождение, разорванное концом строки, теперь не найдётся — опишите это ограничение в документации функции.
4. **Прогресс.** Покажите, сколько файлов обработано: работники увеличивают `AtomicUsize`, а главный поток печатает прогресс. Подсказка: у параллельного итератора нет главного цикла — запустите печать в отдельном потоке с интервалом (урок 11.5).
5. **Каналы вместо Rayon.** Реализуйте параллельный поиск пулом работников на канале и сравните время с Rayon на той же папке. Подсказка: чтобы сохранить порядок, работники отправляют пары `(index, Hit)` (урок 11.3).
