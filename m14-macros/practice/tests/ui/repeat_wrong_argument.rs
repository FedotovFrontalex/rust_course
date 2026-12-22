// Ошибка: первый аргумент `repeat!` должен быть строковым литералом.
// Указатель должен стоять на `name`, а не на всём вызове.

use m14_derive::repeat;

fn main() {
    let name = "localhost";
    let text = repeat!(name, 3);
    println!("{text}");
}
