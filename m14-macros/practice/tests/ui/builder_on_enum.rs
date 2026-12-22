// Ошибка: `Builder` выводится только для структур.
// Указатель должен стоять на перечислении, а не на месте вызова.

use m14_derive::Builder;

#[derive(Builder)]
enum Color {
    Red,
    Green,
}

fn main() {}
