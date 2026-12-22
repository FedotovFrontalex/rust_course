# Проект модуля 2. «Анализатор текста»

**Модуль:** 2. Владение и заимствование · **Проект**  
**Предыдущий урок:** [2.8. Приёмы владения](08-ownership-patterns.md) · **Дальше:** [Экзамен по модулю 2](exam.md)

## Постановка

Программа читает с клавиатуры несколько строк — до пустой строки, — собирает их в один текст и печатает статистику: число строк, слов и символов, среднюю длину слова, самую длинную строку и самое длинное слово. Затем спрашивает слово и сообщает, сколько раз оно встречается.

Проект собирает вместе всё, что вы прошли в Модуле 2:

- одна переменная `String` — владелец всего текста;
- `push_str` — сборка текста по частям;
- функции-анализаторы принимают `&str` и ничего не копируют;
- самая длинная строка и самое длинное слово возвращаются как заимствованные срезы `&str`;
- методы строк `lines`, `split_whitespace`, `chars`, `to_lowercase`;
- проверки на пустой текст — чтобы программа не паниковала.

## Что понадобится

Уроки 2.1–2.8. Нового два метода: `lines()` перебирает строки текста, а `is_empty()` проверяет строку на пустоту.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте проект у себя на компьютере и повторяйте каждый шаг. Готовая реализация лежит в папке `project/`: сначала пройдите проект сами, а готовый код используйте для сверки.

## Этап 1. Создание проекта

```console
$ cd C:\projects
$ cargo new text_analyzer
$ cd text_analyzer
```

Внешних библиотек не нужно: всё необходимое есть в стандартной библиотеке.

## Этап 2. Чтение текста: один владелец

Текст вводится построчно, но анализировать нужно всё сразу. Значит, все строки должны оказаться в одном месте, которым владеет одна переменная.

```rust,ignore
fn read_text() -> String {
    let mut text = String::new();
    loop {
        let line = read_line();
        if line.is_empty() {
            break;
        }
        text.push_str(&line);
        text.push('\n');
    }
    text
}

fn read_line() -> String {
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .expect("Не удалось прочитать строку");
    line.trim().to_string()
}
```

- `text` — единственный владелец текста. Она создаётся один раз и только растёт.
- `line` — короткоживущий владелец одной строки. В конце каждой итерации цикла область видимости `line` заканчивается, и эта строка уничтожается.
- `text.push_str(&line)` копирует содержимое `line` в `text`. Методу нужна ссылка `&str`, поэтому перед `line` стоит `&`.
- `text.push('\n')` ставит перевод строки в конец каждой строки: по нему метод `lines` позже отделит строки друг от друга.
- Функция возвращает `text` — владение текстом переходит в `main`.

> **Обратите внимание.** В проекте нет ни одного `clone`. Функция `read_text` вернула строку по значению: это перемещение, а не копирование кучи.

## Этап 3. Статистика

```rust,ignore
fn statistics(text: &str) -> (usize, usize, usize) {
    let mut lines = 0;
    let mut characters = 0;
    for line in text.lines() {
        lines = lines + 1;
        characters = characters + line.chars().count();
    }
    let words = text.split_whitespace().count();
    (lines, words, characters)
}
```

Функция читает текст по ссылке и возвращает три числа в кортеже. Переводы строки в счёт символов не входят: символы считаются внутри каждой строки, без них.

## Этап 4. Самая длинная строка и самое длинное слово

```rust,ignore
fn longest_line(text: &str) -> &str {
    let mut longest = "";
    for line in text.lines() {
        if line.chars().count() > longest.chars().count() {
            longest = line;
        }
    }
    longest
}
```

Здесь главное — владение. Функция не создаёт новую строку: она возвращает ссылку на часть `text`. Время жизни результата выводится автоматически, по правилу 2 из урока 2.5, — параметр-ссылка всего один. Явная запись `fn longest_line<'a>(text: &'a str) -> &'a str` означала бы то же самое.

Переменная `longest` начинается с пустой строки. Для текста без строк результатом будет `""` — без паники.

Функция `longest_word` устроена так же, только перебирает не строки, а слова:

```rust,ignore
fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.chars().count() > longest.chars().count() {
            longest = word;
        }
    }
    longest
}
```

## Этап 5. Частота слова

```rust,ignore
fn word_frequency(text: &str, word: &str) -> usize {
    let lower_word = word.to_lowercase();
    let mut count = 0;
    for candidate in text.split_whitespace() {
        if candidate.to_lowercase() == lower_word {
            count = count + 1;
        }
    }
    count
}
```

У функции два параметра-ссылки, а результат — число. Конфликта заимствования нет: обе ссылки только читают. Сравнение не зависит от регистра, потому что обе стороны приведены к нижнему регистру.

## Этап 6. Средняя длина слова и вывод

```rust,ignore
fn average_word_length(text: &str) -> f64 {
    let mut words = 0;
    let mut letters = 0;
    for word in text.split_whitespace() {
        words = words + 1;
        letters = letters + word.chars().count();
    }
    if words == 0 {
        return 0.0;
    }
    letters as f64 / words as f64
}
```

Средняя длина — дробное число, поэтому счётчики превращаются в `f64` приведением `as`. Для текста без слов делить не на что, и функция возвращает `0.0`.

В `main` текст один раз читается и затем отдаётся каждой функции по ссылке:

```rust,ignore
let text = read_text();
let (lines, words, characters) = statistics(&text);
println!("Самая длинная строка: {}", longest_line(&text));
```

Владение никуда не уходит: `text` действует до конца `main`, а функции получают от неё лишь временные ссылки.

## Программа целиком

```rust,ignore
use std::io::{self, BufRead};

fn main() {
    println!("Анализатор текста");
    println!("Введите строки текста. Пустая строка заканчивает ввод.");

    let text = read_text();

    println!();
    println!("--- Статистика ---");
    let (lines, words, characters) = statistics(&text);
    println!("Строк: {}", lines);
    println!("Слов: {}", words);
    println!("Символов: {}", characters);
    println!("Байтов: {}", text.len());
    println!("Средняя длина слова: {:.1}", average_word_length(&text));
    println!("Самая длинная строка: {}", longest_line(&text));
    println!("Самое длинное слово: {}", longest_word(&text));

    println!("Введите слово для подсчёта:");
    let word = read_line();
    println!(
        "Слово «{}» встречается {} раз",
        word,
        word_frequency(&text, &word)
    );
}
```

Остальные функции — те, что разобраны на этапах 2–6. Соберите их вместе с `main` в файле `src/main.rs` и запустите.

```text
Анализатор текста
Введите строки текста. Пустая строка заканчивает ввод.
Rust быстрый и безопасный
владение защищает память

--- Статистика ---
Строк: 2
Слов: 7
Символов: 49
Байтов: 91
Средняя длина слова: 6.3
Самая длинная строка: Rust быстрый и безопасный
Самое длинное слово: безопасный
Введите слово для подсчёта:
владение
Слово «владение» встречается 1 раз
```

Пустая строка после текста — это нажатие Enter, которое закончило ввод. Символов 49, а байтов 91: каждая русская буква занимает два байта.

> **Проверьте себя.** Добавьте вызов `longest_line(&text)` в самый конец программы, после подсчёта частоты. Всё скомпилируется: функции только читают `text`, а читать по общим ссылкам могут многие одновременно. Другое дело — объявить `text` без `mut` и попробовать вызвать `text.push_str("...")`: на такое право никто не давал.

## Финальная проверка

Перед тем как считать проект законченным, выполните в папке проекта:

```console
$ cargo fmt
$ cargo clippy
$ cargo run
```

Проект засчитан, если статистика сходится с ручным подсчётом, пустой ввод не приводит к панике, замечаний нет.

## Справочная реализация

Готовый проект — в папке `project/`. К каждой функции-анализатору написан тест: запустите его командой `cargo test`. В тестах текст — обычный строковый литерал, который заимствован на всё время теста, поэтому никаких владений в тестах не нужно.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Владение, ссылки и срезы — вся идея проекта | [Книга, гл. 4.1](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) ([перевод](https://doc.rust-lang.ru/book/ch04-01-what-is-ownership.html)) · [Книга, гл. 4.2](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html) ([перевод](https://doc.rust-lang.ru/book/ch04-02-references-and-borrowing.html)) · [Книга, гл. 4.3](https://doc.rust-lang.org/book/ch04-03-slices.html) ([перевод](https://doc.rust-lang.ru/book/ch04-03-slices.html)) |
| Строки | [Книга, гл. 8.2](https://doc.rust-lang.org/book/ch08-02-strings.html) ([перевод](https://doc.rust-lang.ru/book/ch08-02-strings.html)) · [std: `String`](https://doc.rust-lang.org/std/string/struct.String.html) |
| Методы текста из проекта | [std: `lines`](https://doc.rust-lang.org/std/primitive.str.html#method.lines) · [`split_whitespace`](https://doc.rust-lang.org/std/primitive.str.html#method.split_whitespace) · [`chars`](https://doc.rust-lang.org/std/primitive.str.html#method.chars) · [`to_lowercase`](https://doc.rust-lang.org/std/primitive.str.html#method.to_lowercase) |
| Проверка на пустую строку | [std: `is_empty`](https://doc.rust-lang.org/std/primitive.str.html#method.is_empty) |
| Чтение строки с клавиатуры | [std: `read_line`](https://doc.rust-lang.org/std/io/trait.BufRead.html#method.read_line) |
| Кортеж в возвращаемом значении | [Справочник: кортежи](https://doc.rust-lang.org/reference/types/tuple.html) |
| Краткие примеры | [Rust by Example: `str`](https://doc.rust-lang.org/rust-by-example/std/str.html) |

## Задания для самостоятельного расширения

1. **Самое короткое слово.** Выведите слово с наименьшим числом символов. При равенстве — первое.
2. **Доля длинных слов.** Посчитайте, какой процент слов длиннее среднего. Округлите до целого.
3. **Строки со словом.** После ввода слова напечатайте все строки текста, в которых оно встречается. Пригодится метод `contains`.
4. **Знаки препинания.** Слова вроде «память.» и «память» сейчас считаются разными. Перед подсчётом убирайте из слов запятые, точки, восклицательные и вопросительные знаки — посимвольно, через `chars()` и `push`.
5. **Гистограмма длин.** Для каждой длины от 1 до максимальной выведите, сколько слов имеют такую длину, — в виде числа и строки из символов `#`.
