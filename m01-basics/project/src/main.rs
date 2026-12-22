//! «Угадай число»: справочная реализация проекта Модуля 1.

use rand::Rng;
use std::io;

/// Сравнивает догадку с загаданным числом.
///
/// Печатает подсказку и возвращает `true`, если число угадано.
fn check_guess(guess: u32, secret: u32) -> bool {
    if guess < secret {
        println!("Мало!");
    } else if guess > secret {
        println!("Много!");
    } else {
        println!("Угадано!");
    }
    guess == secret
}

fn main() {
    println!("Угадайте число от 1 до 100!");

    let secret = rand::rng().random_range(1..=100);
    let mut attempts = 0;

    loop {
        println!("Введите вашу догадку:");

        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Не удалось прочитать строку");

        let guess: u32 = guess.trim().parse().expect("Введите число!");
        attempts += 1;

        if check_guess(guess, secret) {
            println!("Вы угадали с {}-й попытки!", attempts);
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_guess_detects_equal_numbers() {
        assert!(check_guess(42, 42));
    }

    #[test]
    fn check_guess_detects_wrong_numbers() {
        assert!(!check_guess(41, 42));
        assert!(!check_guess(43, 42));
    }
}
