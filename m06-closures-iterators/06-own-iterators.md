# 6.6. Свои итераторы

**Модуль:** 6. Замыкания и итераторы · **Урок 6 из 6**  
**Предыдущий урок:** [6.5. Потребители](05-consumers.md) · **Следующий:** [Проект «Анализатор логов»](project.md)

## Цель урока

После этого урока вы сможете:

- реализовывать типаж `Iterator` для собственной структуры;
- добавлять своей коллекции обход через `iter`, `iter_mut` и `into_iter`;
- включать цикл `for` по своей коллекции через типаж `IntoIterator`;
- возвращать итераторы из функций через `impl Trait`;
- объяснять, когда итератору нужен параметр времени жизни.

## Теория

### Свой итератор: типаж `Iterator`

Любая структура может стать итератором — достаточно реализовать типаж `Iterator`. Ему нужны две вещи: тип элемента `Item` и метод `next`. Вот обратный отсчёт:

```rust
struct Countdown {
    remaining: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            None
        } else {
            let value = self.remaining;
            self.remaining -= 1;
            Some(value)
        }
    }
}

fn main() {
    let mut countdown = Countdown { remaining: 3 };
    println!("{:?}", countdown.next());
    for value in countdown {
        print!("{} ", value);
    }
    println!();
}
```

```text
Some(3)
2 1
```

Разберём, что здесь происходит.

- `type Item = u32;` — связанный тип: итератор отдаёт числа `u32`.
- `next` получает `&mut self`: чтобы сдвинуться к следующему элементу, итератор меняет своё состояние.
- Пока `remaining` больше нуля, метод отдаёт текущее число и уменьшает счётчик; когда счётчик обнулён — `None`.

В `main` первый вызов `next` вручную забрал тройку, поэтому цикл `for` начал с двойки. Итератор — это состояние плюс правило перехода к следующему элементу, и ничего больше.

После реализации `next` структура получает **все** остальные методы типажа — адаптеры и потребители из двух предыдущих уроков:

```rust
struct Countdown {
    remaining: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            None
        } else {
            let value = self.remaining;
            self.remaining -= 1;
            Some(value)
        }
    }
}

fn main() {
    let countdown = Countdown { remaining: 5 };
    let doubled: Vec<u32> = countdown.map(|value| value * 2).collect();
    println!("{:?}", doubled);
    let sum: u32 = Countdown { remaining: 4 }.sum();
    println!("{}", sum);
}
```

```text
[10, 8, 6, 4, 2]
10
```

Ни `map`, ни `collect`, ни `sum` для `Countdown` никто не писал — все они написаны один раз для типажа и умеют работать с любым итератором через `next`.

| Правило | Что это значит на практике |
|---|---|
| укажите `type Item` | тип одного элемента |
| реализуйте `next(&mut self)` | `Some(элемент)` или `None` в конце |
| состояние храните в полях | `next` изменяет поля и тем самым двигает итератор |
| после `None` возвращайте `None` | повторный вызов `next` не должен «оживать» |

### Итератор может быть бесконечным

Если `next` никогда не возвращает `None`, итератор бесконечен. Это допустимо — только перебор нужно ограничить:

```rust
struct Fibonacci {
    current: u64,
    next_value: u64,
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let value = self.current;
        let upcoming = self.current + self.next_value;
        self.current = self.next_value;
        self.next_value = upcoming;
        Some(value)
    }
}

fn main() {
    let fib = Fibonacci {
        current: 0,
        next_value: 1,
    };
    for value in fib.take(10) {
        print!("{} ", value);
    }
    println!();
}
```

```text
0 1 1 2 3 5 8 13 21 34
```

Цикл `for` по такому итератору без `take` никогда бы не закончился.

> **Внимание.** Никогда не вызывайте потребители `collect` или `sum` для бесконечного итератора: программа зависнет, пытаясь получить все элементы. Сначала ограничьте перебор — `take` или условием в самом `next`.

### Обход своей коллекции: `iter`, `iter_mut`, `into_iter`

Своей коллекции — структуре, которая хранит элементы внутри, — полезно дать те же три метода, что есть у `Vec` (урок 6.3). Внутренний `Vec` уже умеет всё нужное, поэтому методы просто возвращают его итераторы. Тип возвращаемого итератора не называют — пишут `impl Iterator<Item = …>`:

```rust
struct Playlist {
    tracks: Vec<String>,
}

impl Playlist {
    fn iter(&self) -> impl Iterator<Item = &String> {
        self.tracks.iter()
    }

    fn iter_mut(&mut self) -> impl Iterator<Item = &mut String> {
        self.tracks.iter_mut()
    }

    fn into_iter(self) -> impl Iterator<Item = String> {
        self.tracks.into_iter()
    }
}

fn main() {
    let mut playlist = Playlist {
        tracks: vec![String::from("Утро"), String::from("Дорога")],
    };
    for track in playlist.iter() {
        print!("{} ", track);
    }
    println!();
    for track in playlist.iter_mut() {
        track.push('!');
    }
    for track in playlist.into_iter() {
        print!("{} ", track);
    }
    println!();
}
```

```text
Утро Дорога
Утро! Дорога!
```

Три метода ведут себя так же, как у `Vec`: `iter` даёт ссылки, `iter_mut` — изменяемые ссылки, `into_iter` забирает плейлист целиком.

### `IntoIterator`: включаем цикл `for`

Методы `iter` и `into_iter` — обычные методы. Чтобы работала запись `for track in &playlist`, нужен типаж `IntoIterator`. Для коллекции его реализуют для самой коллекции и для ссылок на неё — три реализации:

```rust
struct Playlist {
    tracks: Vec<String>,
}

impl IntoIterator for Playlist {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.tracks.into_iter()
    }
}

impl<'a> IntoIterator for &'a Playlist {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.tracks.iter()
    }
}

impl<'a> IntoIterator for &'a mut Playlist {
    type Item = &'a mut String;
    type IntoIter = std::slice::IterMut<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.tracks.iter_mut()
    }
}

fn main() {
    let mut playlist = Playlist {
        tracks: vec![String::from("Утро"), String::from("Дорога")],
    };
    for track in &playlist {
        print!("{} ", track);
    }
    println!();
    for track in &mut playlist {
        track.push('!');
    }
    for track in playlist {
        print!("{} ", track);
    }
    println!();
}
```

```text
Утро Дорога
Утро! Дорога!
```

| Реализация | Что стоит после `in` | `Item` | `IntoIter` |
|---|---|---|---|
| `impl IntoIterator for Playlist` | `playlist` | `String` | `std::vec::IntoIter<String>` |
| `impl<'a> IntoIterator for &'a Playlist` | `&playlist` | `&'a String` | `std::slice::Iter<'a, String>` |
| `impl<'a> IntoIterator for &'a mut Playlist` | `&mut playlist` | `&'a mut String` | `std::slice::IterMut<'a, String>` |

Типаж `IntoIterator` требует два связанных типа. `Item` — что отдаёт итератор, `IntoIter` — какой именно тип итератора получается; здесь он называется явно, потому что возвращается готовый итератор стандартной библиотеки.

Параметр `'a` в `impl<'a> IntoIterator for &'a Playlist` — время жизни из урока 2.5. Он связывает элементы с заимствованием: пока жива ссылка на плейлист, живут и отданные им `&String`.

> **Запомните.** Хотите писать `for x in &своя_коллекция` — реализуйте `IntoIterator` для `&Тип`. Одних методов `iter` и `iter_mut` для этого мало.

Без реализации цикл откажется работать:

```rust,compile_fail,E0277
struct Playlist {
    tracks: Vec<String>,
}

fn main() {
    let playlist = Playlist {
        tracks: vec![String::from("Утро")],
    };
    for track in &playlist {
        println!("{}", track);
    }
}
```

```text
error[E0277]: `&Playlist` is not an iterator
```

### `impl Trait` в сигнатурах: возвращаем итератор

Функция может вернуть не готовую коллекцию, а итератор — тогда вычисления останутся ленивыми, а вызывающий код сам решит, что делать с элементами. Тип возвращаемого итератора не называют: пишут `impl Iterator<Item = …>`.

```rust
fn even_numbers(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|value| value % 2 == 0)
}

fn main() {
    for value in even_numbers(7) {
        print!("{} ", value);
    }
    println!();
    let doubled: Vec<u32> = even_numbers(4).map(|value| value * 10).collect();
    println!("{:?}", doubled);
}
```

```text
0 2 4 6
[0, 20]
```

Запись читается так: «функция возвращает один конкретный тип, который реализует `Iterator` с элементом `u32`; какой именно тип — внутреннее дело функции».

Слово «один» здесь важное. `impl Trait` в позиции возврата скрывает один тип, поэтому разные ветки функции обязаны вернуть одно и то же:

```rust,compile_fail,E0308
fn numbers(limit: u32, odd: bool) -> impl Iterator<Item = u32> {
    if odd {
        (0..limit).filter(|value| value % 2 == 1)
    } else {
        0..limit
    }
}

fn main() {
    for value in numbers(6, true) {
        println!("{}", value);
    }
}
```

```text
error[E0308]: `if` and `else` have incompatible types
```

В первой ветке получается `Filter<Range<u32>, …>`, во второй — просто `Range<u32>`, а типы должны совпасть. Два способа согласовать ветки.

1. Убрать разницу между ветками: пусть `if` выбирает не итератор, а число, а адаптер один на обе ветки:

```rust,ignore
let remainder = if odd { 1 } else { 0 };
(0..limit).filter(move |value| value % 2 == remainder)
```

2. Вернуть `Box<dyn Iterator<Item = u32>>` — приём из урока 5.5, когда без разных типов не обойтись.

### Итератор, который заимствует данные

Итератор часто ссылается на данные, полученные аргументом. Тогда у функции появляется время жизни:

```rust
fn lines_with<'a>(text: &'a str, keyword: &str) -> impl Iterator<Item = &'a str> {
    text.lines().filter(move |line| line.contains(keyword))
}

fn main() {
    let log = "запуск\nошибка: диск\nработа\nошибка: сеть";
    let numbered = lines_with(log, "ошибка").enumerate();
    for (index, line) in numbered {
        println!("{}. {}", index + 1, line);
    }
}
```

```text
1. ошибка: диск
2. ошибка: сеть
```

Две детали в сигнатуре и теле.

- `'a` связывает результат с аргументом: итератор заимствует `text`, значит, не может жить дольше него. Компилятор это проверит.
- Замыкание написано с `move`. Итератор уходит из функции вместе с замыканием, а замыкание пользуется параметром `keyword`. Без `move` оно заимствовало бы переменную, которая исчезнет вместе с функцией, — ошибка E0373 из урока 6.1.

| Что нужно | Как записать |
|---|---|
| параметр — любой итератор | `items: impl Iterator<Item = i32>` |
| вернуть итератор | `-> impl Iterator<Item = i32>` |
| итератор заимствует аргумент | явное время жизни: `-> impl Iterator<Item = &'a str>` |
| итераторы разных типов в разных ветках | `Box<dyn Iterator<Item = u32>>` |

> **Запомните.** Итератор — это структура с состоянием и методом `next`. Реализовали `next` — получили все адаптеры и потребители. Возвращаете итератор из функции — пишите `impl Iterator<Item = …>`; если он заимствует данные, добавьте время жизни и не забудьте `move` в замыканиях.

## Примеры

### Пример 1. Метод, возвращающий итератор

Метод структуры тоже может вернуть ленивый итератор по своим данным:

```rust
struct Catalog {
    names: Vec<String>,
}

impl Catalog {
    fn starting_with<'a>(&'a self, letter: char) -> impl Iterator<Item = &'a str> {
        self.names
            .iter()
            .filter(move |name| name.starts_with(letter))
            .map(|name| name.as_str())
    }
}

fn main() {
    let catalog = Catalog {
        names: vec![
            String::from("Анна"),
            String::from("Борис"),
            String::from("Алексей"),
        ],
    };
    for name in catalog.starting_with('А') {
        print!("{} ", name);
    }
    println!();
}
```

```text
Анна Алексей
```

Время жизни `'a` относит результат к заимствованию каталога, а `move` позволяет фильтрующему замыканию забрать `letter` с собой.

### Пример 2. Свой итератор поверх другого

Свой итератор может хранить внутри готовый итератор и добавлять к нему состояние. Здесь к каждому элементу приставляется нарастающая сумма:

```rust
struct WithTotals<'a> {
    values: std::slice::Iter<'a, i32>,
    total: i32,
}

impl<'a> WithTotals<'a> {
    fn new(values: &'a [i32]) -> Self {
        WithTotals {
            values: values.iter(),
            total: 0,
        }
    }
}

impl<'a> Iterator for WithTotals<'a> {
    type Item = (i32, i32);

    fn next(&mut self) -> Option<(i32, i32)> {
        let value = self.values.next()?;
        self.total += value;
        Some((*value, self.total))
    }
}

fn main() {
    for (value, total) in WithTotals::new(&[10, 20, 30]) {
        print!("{}→{} ", value, total);
    }
    println!();
}
```

```text
10→10 20→30 30→60
```

Оператор `?` в методе `next` — тот же, что в функциях с `Result` (урок 4.5): если внутренний итератор исчерпан и вернул `None`, наш `next` сразу возвращает `None`.

### Пример 3. Конвейер из функций

Функции, принимающие и возвращающие итераторы, соединяются в конвейер — как команды в shell:

```rust
fn words<'a>(text: &'a str) -> impl Iterator<Item = &'a str> {
    text.split_whitespace()
}

fn short<'a>(words: impl Iterator<Item = &'a str>) -> impl Iterator<Item = &'a str> {
    words.filter(|word| word.len() <= 3)
}

fn main() {
    let text = "кот бегемот пёсик бык";
    for word in short(words(text)) {
        print!("{} ", word);
    }
    println!();
}
```

```text
кот бык
```

Каждая функция делает одно дело, а соединяются они без промежуточных коллекций. На этом приёме построен проект модуля — анализатор журналов.

## Практика

Задачи этого урока — в `m06-closures-iterators/practice/src/lesson_06.rs`. Проверка — из папки `m06-closures-iterators/practice`: `cargo test lesson_06`.

### Задача 1. Обратный отсчёт

В файле объявлена структура `Countdown` с полем `remaining` и начата реализация `Iterator`. Допишите метод `next`: пока `remaining` больше нуля, отдавайте текущее число и уменьшайте счётчик; затем — `None`. Ожидаемый результат: отсчёт от 3 даёт числа 3, 2, 1, а затем `None`.

Подсказка: сначала сохраните число в локальную переменную, потом изменяйте поле.

### Задача 2. Обход группы

В файле объявлена структура `Group` — обёртка над `Vec<String>`. Напишите метод `iter`, который возвращает итератор по ссылкам на участников, и доведите реализацию `IntoIterator` для `&Group`, чтобы работал цикл `for name in &group`. Ожидаемый результат: для группы из «Анна» и «Борис» цикл обходит обоих.

Подсказка: оба метода возвращают готовые итераторы поля `members` — `self.members.iter()`.

### Задача 3. Чётные до предела

Напишите функцию `evens_up_to`, которая возвращает итератор по чётным числам от нуля до предела, не включая предел. Ожидаемый результат: для предела 7 — числа 0, 2, 4, 6; для предела 0 — ни одного.

Подсказка: `(0..limit)` и `filter`.

### Задача 4. Длинные слова

Напишите функцию `words_longer_than`, которая возвращает итератор по словам текста длиннее `minimum`. Ожидаемый результат: для «кот бегемот пёсик» и минимума 3 — «бегемот» и «пёсик».

Подсказка: сигнатура — `fn words_longer_than<'a>(text: &'a str, minimum: usize) -> impl Iterator<Item = &'a str>`. Замыкание в `filter` захватывает `minimum` — нужен `move`.

### Задача 5 со звёздочкой. Непустые строки

В файле объявлена структура `NonEmptyLines` — обёртка над итератором `std::str::Lines`. Допишите `next`: итератор отдаёт строки текста, пропуская пустые и состоящие из одних пробелов. Ожидаемый результат: для текста из строк «кот», «», «  », «пёс» — «кот» и «пёс».

Подсказка: в цикле берите строки из `self.lines.next()` через `match`; пустые пропускайте, а при `None` из внутреннего итератора возвращайте `None`. Проверка пустоты — `line.trim().is_empty()`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Какой метод обязана реализовать структура, чтобы стать итератором?

а) `iter`  
б) `collect`  
в) `next`  
г) `for_each`

**2.** Что возвращает `next`, когда элементы закончились?

а) последний элемент  
б) `None`  
в) `Some(0)`  
г) паникует

**3.** Что объявляет строка `type Item = u32;` в реализации `Iterator`?

а) размер структуры  
б) начальное значение  
в) что итератор бесконечен  
г) тип элемента, который отдаёт итератор

**4.** Что получает структура после реализации `Iterator`?

а) все готовые методы: `map`, `filter`, `collect`, `sum` и другие  
б) только возможность участвовать в `for` по значению  
в) метод `len`  
г) ничего, кроме `next`

**5.** Что нужно, чтобы работал цикл `for name in &group`, где `group` — ваша структура?

а) метод `iter`  
б) реализация `Iterator` для `Group`  
в) реализация `IntoIterator` для `&Group`  
г) поле типа `Vec`

**6.** Как вернуть итератор из функции, не называя его тип?

а) `-> dyn Iterator`  
б) `-> impl Iterator<Item = T>`  
в) `-> Box<Iterator>`  
г) никак: тип нужно называть

**7.** Сколько разных конкретных типов может вернуть функция с `-> impl Iterator<Item = u32>`?

а) один  
б) два  
в) сколько угодно  
г) ни одного

**8.** Зачем замыканию внутри возвращаемого итератора пишут `move`?

а) для скорости  
б) чтобы замыкание стало функцией  
в) чтобы итератор можно было вызвать один раз  
г) чтобы итератор владел захваченным, а не заимствовал переменные функции

**9.** Что означает `'a` в записи `impl<'a> IntoIterator for &'a Group`?

а) группу нельзя изменить  
б) у группы один элемент  
в) время жизни заимствования: элементы живут, пока жива ссылка на группу  
г) группа живёт всю программу

**10.** Может ли итератор никогда не возвращать `None`?

а) нет: это ошибка компиляции  
б) да: это бесконечный итератор, и перебор ограничивают снаружи, например `take`  
в) да, но только для диапазонов  
г) нет: программа сразу паникует

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `impl Iterator for T` с `type Item` и `next` | свой итератор |
| `fn iter(&self) -> impl Iterator<Item = &T>` | обход своей коллекции по ссылкам |
| `impl IntoIterator for T`, `for &T`, `for &mut T` | цикл `for` по значению, по ссылке, по изменяемой ссылке |
| `fn f(…) -> impl Iterator<Item = T>` | возврат итератора из функции |
| `fn f<'a>(x: &'a str) -> impl Iterator<Item = &'a str>` | итератор, заимствующий аргумент |
| `iter.take(n)` | ограничить перебор, в том числе бесконечный |

### Что вы теперь умеете

- [ ] реализовывать типаж `Iterator` для своей структуры;
- [ ] давать своей коллекции методы `iter`, `iter_mut` и `into_iter`;
- [ ] включать цикл `for` по своей коллекции через `IntoIterator`;
- [ ] возвращать итераторы из функций и методов через `impl Trait`;
- [ ] объяснять, зачем итератору нужны время жизни и `move`;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Свои итераторы — в книге | [Книга, гл. 13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html) ([перевод](https://doc.rust-lang.ru/book/ch13-02-iterators.html)) |
| Типажи | [std: `Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html) · [`IntoIterator`](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html) |
| `impl Trait` | [Справочник: `impl Trait`](https://doc.rust-lang.org/reference/types/impl-trait.html) · [std: ключевое слово `impl`](https://doc.rust-lang.org/std/keyword.impl.html) |
| Готовые итераторы, которым можно делегировать | [std: `slice::Iter`](https://doc.rust-lang.org/std/slice/struct.Iter.html) · [`vec::IntoIter`](https://doc.rust-lang.org/std/vec/struct.IntoIter.html) · [`Lines`](https://doc.rust-lang.org/std/str/struct.Lines.html) |
| Готовые источники итераторов | [std: `iter::once`](https://doc.rust-lang.org/std/iter/fn.once.html) · [`iter::repeat`](https://doc.rust-lang.org/std/iter/fn.repeat.html) · [`iter::from_fn`](https://doc.rust-lang.org/std/iter/fn.from_fn.html) |
| Ошибки из урока | [Индекс ошибок: E0277](https://doc.rust-lang.org/error_codes/E0277.html) · [E0308](https://doc.rust-lang.org/error_codes/E0308.html) · [E0373](https://doc.rust-lang.org/error_codes/E0373.html) |

---

<details>
<summary>Ответы на тест</summary>

**1.** в) — `next` — единственный обязательный метод типажа; всё остальное написано поверх него.

**2.** б) — `None` — сигнал конца; хорошее правило и дальше возвращать `None`.

**3.** г) — связанный тип `Item` называет тип элемента: `u32`, `String`, `&str`.

**4.** а) — адаптеры и потребители написаны для типажа один раз и работают с любым итератором.

**5.** в) — цикл `for` вызывает `into_iter`; для ссылки на группу нужна своя реализация.

**6.** б) — запись `impl Iterator<Item = T>` в позиции возврата скрывает конкретный тип.

**7.** а) — все ветки функции обязаны вернуть один и тот же тип, иначе E0308.

**8.** г) — итератор уходит из функции вместе с замыканием; без `move` оно заимствовало бы её переменные — ошибка E0373.

**9.** в) — параметр времени жизни связывает отдаваемые ссылки с заимствованием группы.

**10.** б) — бесконечные итераторы допустимы; их нельзя исчерпывать `collect` или `sum`, но `take` и цикл с `break` работают.
</details>
