//! Анализатор текста.
//!
//! Читает строки с клавиатуры до пустой строки, собирает их в один текст
//! и печатает статистику. Одна строка — владелец текста, остальные функции
//! только заимствуют его через `&str`.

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

/// Читает строки до первой пустой и собирает их в один текст.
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

/// Читает одну строку и убирает крайние пробелы.
fn read_line() -> String {
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .expect("Не удалось прочитать строку");
    line.trim().to_string()
}

/// Возвращает число строк, слов и символов в тексте.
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

/// Возвращает самую длинную строку текста. При равенстве — первую.
fn longest_line(text: &str) -> &str {
    let mut longest = "";
    for line in text.lines() {
        if line.chars().count() > longest.chars().count() {
            longest = line;
        }
    }
    longest
}

/// Возвращает самое длинное слово текста. При равенстве — первое.
fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.chars().count() > longest.chars().count() {
            longest = word;
        }
    }
    longest
}

/// Считает, сколько раз слово встречается в тексте. Регистр не важен.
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

/// Возвращает среднее число символов в слове. Для текста без слов — 0.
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

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "кот пёс\nбегемот кит\n";

    #[test]
    fn statistics_counts_lines_words_and_characters() {
        assert_eq!(statistics(SAMPLE), (2, 4, 18));
        assert_eq!(statistics(""), (0, 0, 0));
    }

    #[test]
    fn longest_line_prefers_the_first_of_equal() {
        assert_eq!(longest_line(SAMPLE), "бегемот кит");
        assert_eq!(longest_line(""), "");
    }

    #[test]
    fn longest_word_finds_the_longest() {
        assert_eq!(longest_word(SAMPLE), "бегемот");
        assert_eq!(longest_word(""), "");
    }

    #[test]
    fn word_frequency_ignores_case() {
        assert_eq!(word_frequency(SAMPLE, "кит"), 1);
        assert_eq!(word_frequency("Кот кот КОТ", "кот"), 3);
        assert_eq!(word_frequency(SAMPLE, "слон"), 0);
    }

    #[test]
    fn average_word_length_divides_letters_by_words() {
        assert_eq!(average_word_length(SAMPLE), 4.0);
        assert_eq!(average_word_length(""), 0.0);
    }
}
