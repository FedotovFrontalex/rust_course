// Ошибка: неизвестный параметр во вспомогательном атрибуте.
// Указатель должен стоять на `qqq`, а не на всём атрибуте.

use m14_derive::Builder;

#[derive(Builder)]
struct Config {
    #[builder(qqq)]
    host: String,
}

fn main() {}
