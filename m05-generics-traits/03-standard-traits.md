# 5.3. Стандартные типажи

**Модуль:** 5. Дженерики и типажи · **Урок 3 из 7**  
**Предыдущий урок:** [5.2. Типажи](02-traits.md) · **Следующий урок:** [5.4. Преобразования типов](04-conversions.md)

## Цель урока

После этого урока вы сможете:

- перечислять стандартные типажи и объяснять, что даёт каждый из них;
- получать их реализации атрибутом `derive` и знать пределы этой возможности;
- вручную писать `Display`, `PartialEq`, `Ord`, `Hash` и `Default`;
- объяснять, почему тип с полем `String` не может быть `Copy`;
- выполнять действие при уничтожении значения через `Drop`.

## Теория

### Атрибут `derive`: реализации на заказ

Вы много раз писали `#[derive(Debug)]` и `#[derive(Debug, Clone, Copy)]`. Атрибут `derive` — это заказ: «компилятор, реализуй для моего типа вот эти типажи». Компилятор выполняет его по единому правилу — поле за полем.

| Типаж | Что даёт | Есть ли `derive` |
|---|---|---|
| `Debug` | печать через `{:?}` | есть |
| `Display` | печать через `{}` | только вручную |
| `Clone` | метод `clone()` — явная копия | есть |
| `Copy` | копирование вместо перемещения | есть |
| `PartialEq`, `Eq` | сравнение через `==` и `!=` | есть |
| `PartialOrd`, `Ord` | сравнение через `<` и `>`, сортировка | есть |
| `Hash` | хеширование — ключи `HashMap` и `HashSet` | есть |
| `Default` | значение «по умолчанию» | есть |
| `Drop` | действие при уничтожении значения | только вручную |

`derive` покрывает большинство случаев. Когда поведение должно отличаться от стандартного — сравнение по другому признаку, печать в своём формате, другие значения по умолчанию, — типаж реализуют вручную.

### `Debug` и `Display`: два вида печати

`Debug` предназначен разработчику: он показывает внутреннее устройство значения. `Display` предназначен пользователю: это обычный текст. Поэтому `Debug` выводится автоматически, а над `Display` приходится поработать.

```rust
use std::fmt;

#[derive(Debug)]
struct Temperature {
    celsius: f64,
}

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1} °C", self.celsius)
    }
}

fn main() {
    let warm = Temperature { celsius: 18.46 };
    println!("{}", warm);
    println!("{:?}", warm);
}
```

```text
18.5 °C
Temperature { celsius: 18.46 }
```

- Метод `fmt` получает два аргумента: само значение и `f` — приёмник текста.
- Запись `write!(f, …)` работает как `format!`, только отправляет результат в `f`, а не возвращает строку.
- Возвращаемый тип — `fmt::Result`: операция вывода может не удаться, и это её `Result`.

Тип без `Display` нельзя напечатать через `{}`:

```rust,compile_fail,E0277
#[derive(Debug)]
struct Temperature {
    celsius: f64,
}

fn main() {
    let warm = Temperature { celsius: 18.0 };
    println!("{}", warm);
}
```

```text
error[E0277]: `Temperature` doesn't implement `std::fmt::Display`
```

### `Clone` и `Copy`

Оба типажа о копировании, но по-разному.

- `Clone` — явная копия: вы вызываете `clone()` и видите, где копируются данные. Доступен и для владельцев кучевых данных: `String`, `Vec`.
- `Copy` — неявное копирование: присваивание и передача копируют значение, а перемещения не происходит. Разрешён только типам из простых значений: числа, `bool`, `char`, кортежи и массивы из таких же.

У `Copy` два условия, и оба проверяет компилятор.

1. Каждое поле типа само должно быть `Copy`. Тип с полем `String` им стать не может.
2. Тип не должен реализовывать `Drop`. Молчаливое копирование не совместимо с действием при уничтожении: непонятно, какая из копий должна его выполнить.

```rust,compile_fail,E0184
#[derive(Copy, Clone)]
struct Handle {
    id: u32,
}

impl Drop for Handle {
    fn drop(&mut self) {
        println!("закрываем {}", self.id);
    }
}

fn main() {}
```

```text
error[E0184]: cannot implement both `Copy` and `Drop`
```

Правило выбора простое: если тип владеет ресурсом, который нужно освобождать, — ему `Clone`, а не `Copy`. Если это пара чисел или флагов — `Copy` удобнее.

### `PartialEq` и `Eq`: своё равенство

`derive(PartialEq)` считает значения равными, когда равны все их поля. Иногда равенство нужно другое. Логины «Anna» и «ANNA» — один и тот же логин, хотя строки различаются:

```rust
struct Login {
    value: String,
}

impl PartialEq for Login {
    fn eq(&self, other: &Self) -> bool {
        self.value.to_lowercase() == other.value.to_lowercase()
    }
}

fn main() {
    let first = Login {
        value: String::from("Anna"),
    };
    let second = Login {
        value: String::from("ANNA"),
    };
    println!("{}", first == second);
    println!("{}", first != second);
}
```

```text
true
false
```

- В типаже два метода: `eq` (равно) и `ne` (не равно). У `ne` есть тело по умолчанию — «не `eq`», поэтому написан только `eq`.
- `Self` — имя типа, для которого пишется реализация: здесь это `Login`.

`Eq` — метка «равенство ведёт себя честно: значение равно самому себе». Для целых и строковых типов она есть; у чисел с плавающей точкой её нет из-за `NaN` (урок 4.2). Она нужна, чтобы тип стал ключом `HashMap`.

### `PartialOrd` и `Ord`: свой порядок

`derive(PartialOrd, Ord)` упорядочивает поля по очереди, а варианты перечисления — сверху вниз. Ручная реализация нужна, когда порядок другой. Метод `cmp` возвращает `Ordering` — одно из трёх значений: `Less`, `Equal` или `Greater`:

```rust
use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq)]
struct Score {
    points: i32,
}

impl Ord for Score {
    fn cmp(&self, other: &Self) -> Ordering {
        other.points.cmp(&self.points)
    }
}

impl PartialOrd for Score {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let mut results = [
        Score { points: 3 },
        Score { points: 5 },
        Score { points: 1 },
    ];
    results.sort();
    println!("{:?}", results);
    println!("{}", Score { points: 5 } > Score { points: 3 });
}
```

```text
[Score { points: 5 }, Score { points: 3 }, Score { points: 1 }]
true
```

- В таблице результатов больше очков — выше место. Поэтому операнды поменяны местами: набравший больше считается «меньшим» и встаёт в начало.
- `Ord` и `PartialOrd` реализуют парой: второй просто обращается к первому. Для полной согласованности `PartialEq` должен соглашаться с `cmp`: равные очки — `Equal`.

### `Hash`: согласованность с равенством

`derive(Hash)` есть у большинства типов, и для обычных ключей его достаточно. Помнить нужно одно правило: **равные значения обязаны давать одинаковый хеш.** Если равенство написано по-своему, как у `Login`, выведенный хеш подведёт: `HashMap` ищет значение по хешу, а у «Anna» и «ANNA» он разный. Хеш тогда пишут вручную — пример 1.

### `Default`: значение по умолчанию

`derive(Default)` даёт каждому полю его пустое значение: ноль, пустую строку, пустой вектор, `false`. Если «по умолчанию» должно быть другим, типаж реализуют вручную:

```rust
#[derive(Debug)]
struct Config {
    host: String,
    port: u16,
    verbose: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            host: String::from("localhost"),
            port: 8080,
            verbose: false,
        }
    }
}

fn main() {
    let config = Config::default();
    println!("{} {}", config.host, config.port);
    let loud = Config {
        verbose: true,
        ..Config::default()
    };
    println!("{}", loud.verbose);
}
```

```text
localhost 8080
true
```

Типаж `Default` уже встречался вам под другими именами: `mem::take` оставляет на месте значение по умолчанию (урок 2.8), метод `unwrap_or_default` подставляет его при отказе. У перечисления `derive(Default)` просит отметить вариант по умолчанию: `#[default]` перед ним.

### `Drop`: действие при уничтожении

Когда значение выходит из области видимости, Rust уничтожает его. Типаж `Drop` позволяет выполнить в этот момент свой код:

```rust
struct Session {
    name: String,
}

impl Drop for Session {
    fn drop(&mut self) {
        println!("Сессия «{}» закрыта", self.name);
    }
}

fn main() {
    {
        let session = Session {
            name: String::from("Анна"),
        };
        println!("Работаем в сессии «{}»", session.name);
    }
    println!("Блок закончен");
}
```

```text
Работаем в сессии «Анна»
Сессия «Анна» закрыта
Блок закончен
```

- Метод `drop` вызывается автоматически, без участия программиста: не нужно помнить, где закрыть файл или соединение.
- Вызвать `drop` вручную нельзя — компилятор запретит. Нужно уничтожить значение раньше времени — вызовите функцию `std::mem::drop(значение)` из урока 2.8.
- На `Drop` держатся все типы, которые владеют ресурсами: файлы, блокировки, умные указатели. С ними вы познакомитесь в Модуле 7.

> **Запомните.** `derive` — для стандартного поведения. Ручная реализация — когда поведение должно быть другим, и тогда следите за согласованностью: `Eq` с `Ord`, `PartialEq` с `Hash`.

## Примеры

### Пример 1. Логин в роли ключа

Равенство без учёта регистра требует такого же хеша — иначе поиск в `HashMap` промахнётся. Оба типажа реализованы вручную и согласованы между собой.

```rust
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

#[derive(Debug, Eq)]
struct Login {
    value: String,
}

impl PartialEq for Login {
    fn eq(&self, other: &Self) -> bool {
        self.value.to_lowercase() == other.value.to_lowercase()
    }
}

impl Hash for Login {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.to_lowercase().hash(state);
    }
}

fn main() {
    let mut ages = HashMap::new();
    ages.insert(
        Login {
            value: String::from("Anna"),
        },
        30,
    );
    let query = Login {
        value: String::from("ANNA"),
    };
    println!("{:?}", ages.get(&query));
    let other = Login {
        value: String::from("Boris"),
    };
    println!("{:?}", ages.get(&other));
}
```

```text
Some(30)
None
```

- Оба метода работают с одной и той же величиной — нижним регистром логина. Поэтому равные ключи всегда попадают в одну ячейку таблицы.
- Запись `fn hash<H: Hasher>` — метод с собственным параметром типа: `H` — любой хеширующий алгоритм. Приём тот же, что у `fn map<U>` в уроке 5.1.
- Атрибут `#[derive(Eq)]` добавил метку честного равенства: без неё тип не пустят в ключи. `PartialEq` при этом не выведен — он написан вручную.

### Пример 2. Значение по умолчанию и `mem::take`

`derive(Default)` — самый короткий способ получить пустое значение. Он нужен, чтобы забирать содержимое из структуры, не уничтожая её (урок 2.8).

```rust
#[derive(Debug, Default)]
struct Report {
    lines: Vec<String>,
}

impl Report {
    fn add(&mut self, line: String) {
        self.lines.push(line);
    }
}

fn main() {
    let mut report = Report::default();
    report.add(String::from("Первая строка"));
    let finished = std::mem::take(&mut report);
    println!("{} {}", finished.lines.len(), report.lines.len());
    report.add(String::from("Новый отчёт"));
    println!("{:?}", report.lines);
}
```

```text
1 0
["Новый отчёт"]
```

`mem::take` забрал готовый отчёт целиком, а на его месте оставил результат `Default::default()` — отчёт без строк. Это стало возможно только потому, что для `Report` есть значение по умолчанию.

### Пример 3. Когда срабатывает `drop`

Метод `drop` вызывается в тот момент, когда значение перестаёт существовать. Это видно по порядку сообщений:

```rust
struct Guard {
    name: String,
}

impl Drop for Guard {
    fn drop(&mut self) {
        println!("Освобождено: {}", self.name);
    }
}

fn main() {
    let guards = [
        Guard {
            name: String::from("первый"),
        },
        Guard {
            name: String::from("второй"),
        },
    ];
    println!("Ресурсов занято: {}", guards.len());
    let temporary = Guard {
        name: String::from("временный"),
    };
    std::mem::drop(temporary);
    println!("Временный больше не нужен");
}
```

```text
Ресурсов занято: 2
Освобождено: временный
Временный больше не нужен
Освобождено: первый
Освобождено: второй
```

Временный ресурс уничтожен посреди работы — вызовом `std::mem::drop`. Два остальных освободились сами, когда `main` подошла к концу: элементы массива уничтожаются по порядку, от первого к последнему.

## Практика

Задачи этого урока — в `m05-generics-traits/practice/src/lesson_03.rs`. Проверка — из папки `m05-generics-traits/practice`: `cargo test lesson_03`.

### Задача 1. Печать точки

Реализуйте `Display` для структуры `Point`, чтобы точка с координатами 3 и 4 печаталась как `(3, 4)`. Ожидаемый результат: `to_string()` возвращает строку «(3, 4)».

Подсказка: заготовка `impl fmt::Display for Point` уже стоит в файле. Запишите `write!(f, "({}, {})", self.x, self.y)`.

### Задача 2. Настройки по умолчанию

Реализуйте `Default` для структуры `Config`: хост — «localhost», порт — 8080. Ожидаемый результат: `Config::default()` даёт эти значения; запись `Config { port: 9000, ..Config::default() }` сохраняет хост.

### Задача 3. Равенство без регистра

Реализуйте `PartialEq` для структуры `Login`: логины равны, если совпадают без учёта регистра. Ожидаемый результат: «Anna» и «ANNA» равны; «Anna» и «Boris» — нет.

### Задача 4. Порядок версий

Реализуйте `Ord` и `PartialOrd` для структуры `Version`: версия меньше, если у неё меньше номер, начиная со старшего. Ожидаемый результат: версия 1.2.3 меньше версии 1.10.0; после сортировки массива версии идут по возрастанию.

Подсказка: кортежи сравниваются по очереди, поэтому хватит одного выражения — `(self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch))`.

### Задача 5 со звёздочкой. Логин в роли ключа

Реализуйте `Hash` для `Login` так, чтобы он соглашался с равенством из задачи 3. Ожидаемый результат: в отображении `HashMap<Login, i32>` запись с ключом «Anna» находится по ключу «ANNA».

Подсказка: хешируйте ту же строку, по которой сравниваете: `self.value.to_lowercase().hash(state)`. Сигнатура метода уже стоит в файле: параметр типа `H` с ограничением `Hasher` — приём из урока 5.1, применённый к методу.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что делает атрибут `#[derive(Debug)]`?

а) подключает макрос из внешней библиотеки  
б) просит компилятор самому реализовать типаж `Debug`  
в) выключает предупреждения  
г) превращает структуру в перечисление

**2.** Какой типаж нельзя получить через `derive`?

а) `Clone`  
б) `Default`  
в) `PartialEq`  
г) `Display`

**3.** Какую сигнатуру имеет метод типажа `Display`?

а) `fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result`  
б) `fn print(&self) -> String`  
в) `fn fmt(self) -> String`  
г) `fn display(&self, text: &str)`

**4.** Почему структура с полем `String` не может быть `Copy`?

а) потому что `String` слишком велика  
б) потому что у структуры нет `Debug`  
в) потому что `Copy` требует, чтобы каждое поле было `Copy`, а `String` им не является  
г) потому что `Copy` доступен только перечислениям

**5.** Когда вызывается метод `drop` типажа `Drop`?

а) только вручную  
б) автоматически, когда значение уничтожается  
в) при каждом копировании значения  
г) в начале работы программы

**6.** Можно ли реализовать для одного типа и `Copy`, и `Drop`?

а) нет: компилятор сообщает E0184  
б) да, без ограничений  
в) только в отладочной сборке  
г) только если все поля — числа

**7.** Что возвращает метод `cmp` типажа `Ord`?

а) `bool`  
б) `i32`  
в) номер варианта  
г) `Ordering`: `Less`, `Equal` или `Greater`

**8.** Что даёт типаж `Default`?

а) пустой вектор для любого типа  
б) нулевое значение только для чисел  
в) значение типа «по умолчанию»: `Config::default()`, `mem::take`, `unwrap_or_default`  
г) значения по умолчанию для аргументов функции

**9.** `PartialEq` сравнивает логины без учёта регистра. Что нужно сделать с `Hash`, чтобы логин стал ключом `HashMap`?

а) оставить `derive(Hash)`  
б) реализовать `Hash` согласованно: равные значения должны давать одинаковый хеш  
в) вообще не реализовывать `Hash`  
г) реализовать `Hash` так, чтобы все значения давали один и тот же хеш

**10.** Как начать ручную реализацию равенства для структуры `Login`?

а) `impl PartialEq for Login { fn eq(&self, other: &Self) -> bool { … } }`  
б) `impl Login for PartialEq { … }`  
в) `#[derive(PartialEq)]` — это и есть ручная реализация  
г) `fn Login::eq(other: &Login) -> bool { … }`

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `#[derive(…)]` | просит компилятор реализовать стандартные типажи |
| `impl fmt::Display for T { fn fmt(…) }` | печать через `{}` — только вручную |
| `impl PartialEq for T { fn eq(…) }` | своё равенство |
| `impl Ord for T { fn cmp(…) -> Ordering }` | свой порядок |
| `impl Hash for T { fn hash<H: Hasher>(…) }` | свой хеш; должен соглашаться с `eq` |
| `impl Default for T { fn default() -> Self }` | своё значение по умолчанию |
| `impl Drop for T { fn drop(&mut self) }` | действие при уничтожении значения |
| `std::mem::drop(значение)` | уничтожить значение раньше времени |

### Что вы теперь умеете

- [ ] выбирать между `derive` и ручной реализацией;
- [ ] писать `Display` для печати пользователю;
- [ ] реализовывать своё равенство, порядок и хеш — согласованно друг с другом;
- [ ] задавать значение по умолчанию через `Default`;
- [ ] освобождать ресурсы через `Drop`;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Выводимые типажи — приложение книги | [Книга, приложение C](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html) ([перевод](https://doc.rust-lang.ru/book/appendix-03-derivable-traits.html)) |
| Печать | [std: `Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html) · [`Debug`](https://doc.rust-lang.org/std/fmt/trait.Debug.html) · [`Formatter`](https://doc.rust-lang.org/std/fmt/struct.Formatter.html) |
| Копирование | [std: `Clone`](https://doc.rust-lang.org/std/clone/trait.Clone.html) · [`Copy`](https://doc.rust-lang.org/std/marker/trait.Copy.html) |
| Сравнение | [std: `PartialEq`](https://doc.rust-lang.org/std/cmp/trait.PartialEq.html) · [`Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html) · [`Ordering`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html) |
| Хеширование | [std: `Hash`](https://doc.rust-lang.org/std/hash/trait.Hash.html) · [`Hasher`](https://doc.rust-lang.org/std/hash/trait.Hasher.html) |
| Значение по умолчанию | [std: `Default`](https://doc.rust-lang.org/std/default/trait.Default.html) |
| Уничтожение значения | [std: `Drop`](https://doc.rust-lang.org/std/ops/trait.Drop.html) · [`mem::drop`](https://doc.rust-lang.org/std/mem/fn.drop.html) |
| Краткие примеры | [Rust by Example: `derive`](https://doc.rust-lang.org/rust-by-example/trait/derive.html) · [атрибуты](https://doc.rust-lang.org/rust-by-example/attribute.html) |
| Ошибки из урока | [Индекс ошибок: E0277](https://doc.rust-lang.org/error_codes/E0277.html) · [E0184](https://doc.rust-lang.org/error_codes/E0184.html) · [E0204](https://doc.rust-lang.org/error_codes/E0204.html) |

---

<details>
<summary>Ответы на тест</summary>

**1.** б) — `derive` — заказ компилятору: реализовать типаж по единому правилу, поле за полем.

**2.** г) — `Display` требует решения, как показать значение пользователю, — его пишут вручную.

**3.** а) — метод получает значение и приёмник текста `f`, а возвращает `fmt::Result`.

**4.** в) — первое условие `Copy`: каждое поле само должно быть `Copy`. У `String` оно нарушено.

**5.** б) — уничтожение значения вызывается автоматически, когда заканчивается область видимости или срабатывает `mem::drop`.

**6.** а) — эти типажи несовместимы; E0184.

**7.** г) — `cmp` отвечает одним из трёх значений перечисления `Ordering`.

**8.** в) — `Default` даёт значение «по умолчанию»; им пользуются `Config::default()`, `mem::take` и `unwrap_or_default`.

**9.** б) — `HashMap` ищет по хешу: у равных ключей хеш обязан совпадать.

**10.** а) — реализация пишется в блоке `impl PartialEq for Login` и начинается с метода `eq`.

</details>
