# 5.2. Типажи

**Модуль:** 5. Дженерики и типажи · **Урок 2 из 7**  
**Предыдущий урок:** [5.1. Обобщённые типы](01-generics.md) · **Следующий урок:** [5.3. Стандартные типажи](03-standard-traits.md)

## Цель урока

После этого урока вы сможете:

- объявлять типаж — список методов, которые тип обещает иметь;
- реализовывать типаж для собственного типа;
- пользоваться методами по умолчанию и переопределять их;
- требовать типаж от аргумента функции — через `impl Trait`, ограничение параметра и `where`;
- объяснять, почему компилятор запрещает вызывать метод типажа у типа без его реализации.

## Теория

### Типаж — описание умений

В уроке 5.1 ограничение `T: PartialOrd` обещало компилятору, что тип умеет сравниваться. Само это умение описано типажом. Типаж (trait) — список методов, которые тип обязуется иметь.

```rust
trait Summary {
    fn summarize(&self) -> String;
}
```

Читается так: «у всего, что умеет `Summary`, есть метод `summarize`, который возвращает `String`». Как метод устроен внутри, типаж не уточняет: статья перескажет заголовок, сообщение — автора и текст.

### Реализация

Типаж реализуют для конкретного типа — в отдельном блоке `impl`:

`ignore`: блок продолжает пример выше — типаж `Summary` определён в предыдущем блоке, а док-тест проверяет каждый блок отдельно.

```rust,ignore
struct Article {
    title: String,
    author: String,
}

struct Message {
    author: String,
    text: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("«{}», автор: {}", self.title, self.author)
    }
}

impl Summary for Message {
    fn summarize(&self) -> String {
        format!("{} пишет: {}", self.author, self.text)
    }
}

fn main() {
    let article = Article {
        title: String::from("Владение"),
        author: String::from("Анна"),
    };
    let message = Message {
        author: String::from("Борис"),
        text: String::from("Жду ревью"),
    };
    println!("{}", article.summarize());
    println!("{}", message.summarize());
}
```

```text
«Владение», автор: Анна
Борис пишет: Жду ревью
```

- Запись `impl Summary for Article` читается «реализую `Summary` для `Article`».
- Сигнатуры методов должны совпадать с объявлением в типаже в точности: те же имена, те же параметры, тот же возвращаемый тип.
- После реализации методы вызывают как обычные: `article.summarize()`.

Оба блока нужны по отдельности: реализовав типаж для статьи, вы ничего не пообещали о сообщении. Компилятор следит за этим строго:

```rust,compile_fail,E0277
struct Comment {
    text: String,
}

trait Summary {
    fn summarize(&self) -> String;
}

fn main() {
    let comment = Comment {
        text: String::from("Согласен"),
    };
    let summary = comment.summarize();
    let _ = summary;
}
```

```text
error[E0277]: the trait bound `Comment: Summary` is not satisfied
```

Ошибка E0277 — самая частая в Rust. Она сообщает: «этот тип не умеет того, о чём вы просите». Лечится реализацией: `impl Summary for Comment { … }`.

> **Частая ошибка.** Поместить в блок `impl Summary for …` метод, которого нет в типаже. Блок задаёт только методы типажа; всё остальное в него класть нельзя:

```rust,compile_fail,E0407
trait Summary {
    fn summarize(&self) -> String;
}

struct Comment {
    text: String,
}

impl Summary for Comment {
    fn summarize(&self) -> String {
        self.text.clone()
    }

    fn short(&self) -> String {
        String::from("…")
    }
}

fn main() {}
```

```text
error[E0407]: method `short` is not a member of trait `Summary`
```

Обычные методы описывают в собственном блоке `impl Comment { … }` (урок 3.2).

### Методы по умолчанию

У метода типажа может быть тело. Тогда реализация вправе его не писать — метод достанется готовым:

```rust
struct Article {
    author: String,
}

struct Message {
    author: String,
    text: String,
}

trait Summary {
    fn author(&self) -> String;

    fn summarize(&self) -> String {
        format!("Автор: {}", self.author())
    }
}

impl Summary for Article {
    fn author(&self) -> String {
        self.author.clone()
    }
}

impl Summary for Message {
    fn author(&self) -> String {
        self.author.clone()
    }

    fn summarize(&self) -> String {
        format!("{} пишет: {}", self.author, self.text)
    }
}

fn main() {
    let article = Article {
        author: String::from("Анна"),
    };
    let message = Message {
        author: String::from("Борис"),
        text: String::from("Жду ревью"),
    };
    println!("{}", article.summarize());
    println!("{}", message.summarize());
}
```

```text
Автор: Анна
Борис пишет: Жду ревью
```

- `author` обязан реализовать каждый тип: тела по умолчанию у него нет.
- `summarize` по умолчанию вызывает `author`. Это разрешено: раз тип реализует типаж, метод `author` у него точно будет.
- Статья оставила `summarize` по умолчанию, сообщение переопределило его под себя.

Так типаж задаёт общее поведение, а типам оставляет свободу уточнить детали.

### Типаж как параметр функции

Функция может принять любое значение, у которого есть нужные умения. Пишут это двумя равносильными способами:

```rust
struct Article {
    title: String,
    author: String,
}

struct Message {
    author: String,
    text: String,
}

trait Summary {
    fn summarize(&self) -> String;
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("«{}», автор: {}", self.title, self.author)
    }
}

impl Summary for Message {
    fn summarize(&self) -> String {
        format!("{} пишет: {}", self.author, self.text)
    }
}

fn notify(item: &impl Summary) {
    println!("Уведомление: {}", item.summarize());
}

fn notify_all<T: Summary>(items: &[T]) {
    for item in items {
        println!("- {}", item.summarize());
    }
}

fn main() {
    let article = Article {
        title: String::from("Владение"),
        author: String::from("Анна"),
    };
    notify(&article);
    let messages = [
        Message {
            author: String::from("Борис"),
            text: String::from("Жду ревью"),
        },
        Message {
            author: String::from("Вера"),
            text: String::from("Готово"),
        },
    ];
    notify_all(&messages);
}
```

```text
Уведомление: «Владение», автор: Анна
- Борис пишет: Жду ревью
- Вера пишет: Готово
```

- `&impl Summary` — короткая запись: «ссылка на любой тип, реализующий `Summary`».
- `<T: Summary>` — то же самое через параметр типа с ограничением. Запись длиннее, зато `T` можно использовать несколько раз.

Разница видна там, где тип повторяется:

| Запись | Что означает |
|---|---|
| `fn f(first: &T, second: &T)` при `T: Summary` | один и тот же тип у обоих аргументов |
| `fn f(first: &impl Summary, second: &impl Summary)` | типы могут быть разными |

Ограничений бывает несколько — они соединяются знаком «плюс»: `T: Summary + Clone`.

### Условие `where`

Когда параметров и ограничений много, сигнатура становится длинной. Ограничения выносят в условие `where`:

```rust
trait Named {
    fn name(&self) -> String;
}

struct Pet {
    name: String,
}

impl Named for Pet {
    fn name(&self) -> String {
        self.name.clone()
    }
}

fn roll_call<T>(items: &[T]) -> String
where
    T: Named,
{
    let mut names = Vec::new();
    for item in items {
        names.push(item.name());
    }
    names.join(", ")
}

fn main() {
    let pets = [
        Pet {
            name: String::from("кот"),
        },
        Pet {
            name: String::from("пёс"),
        },
    ];
    println!("{}", roll_call(&pets));
}
```

```text
кот, пёс
```

Смысл тот же, что у `fn roll_call<T: Named>(items: &[T]) -> String`; выбирайте ту запись, которая легче читается. `where` уместен, когда ограничений три и больше или параметров несколько. Пример с двумя ограничениями — в третьем примере урока.

### Реализация для обобщённого типа

Реализовать типаж можно не только для структуры, но и для обобщённого типа — сразу для всех его разновидностей:

```rust
trait Counted {
    fn count(&self) -> usize;
}

impl<T> Counted for Vec<T> {
    fn count(&self) -> usize {
        self.len()
    }
}

fn main() {
    let numbers = vec![1, 2, 3];
    println!("{}", numbers.count());
    let words: Vec<String> = Vec::new();
    println!("{}", words.count());
}
```

```text
3
0
```

`impl<T> Counted for Vec<T>` срабатывает для любого вектора. Так стандартная библиотека подключает типажи к готовым типам: например, любой тип, который умеет печататься через `{}`, получает метод `to_string`.

### Возврат `impl Trait`

Функция может вернуть «что-то, реализующее типаж», не называя тип:

```rust,ignore
fn sample() -> impl Summary {
    Message {
        author: String::from("Анна"),
        text: String::from("Пример"),
    }
}
```

Внутри может быть только один конкретный тип: по условию выбирать между статьёй и сообщением нельзя. Когда разных типов действительно много, пользуются типажами-объектами — урок 5.5.

> **Запомните.** Типаж описывает, что умеет тип, а не как он устроен. Ограничение `T: Trait` — обещание компилятору, что методы типажа у `T` есть.

## Примеры

### Пример 1. Фигуры

Одна функция печатает площадь любой фигуры, другая складывает площади нескольких фигур одного типа.

```rust
use std::f64::consts::PI;

struct Rect {
    width: f64,
    height: f64,
}

struct Circle {
    radius: f64,
}

trait Shape {
    fn name(&self) -> String;

    fn area(&self) -> f64;
}

impl Shape for Rect {
    fn name(&self) -> String {
        format!("прямоугольник {} на {}", self.width, self.height)
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }
}

impl Shape for Circle {
    fn name(&self) -> String {
        format!("круг радиуса {}", self.radius)
    }

    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

fn print_area(shape: &impl Shape) {
    println!("Площадь {}: {:.2}", shape.name(), shape.area());
}

fn total_area<T: Shape>(shapes: &[T]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}

fn main() {
    let rects = [
        Rect {
            width: 2.0,
            height: 5.0,
        },
        Rect {
            width: 1.0,
            height: 1.0,
        },
    ];
    print_area(&rects[0]);
    print_area(&Circle { radius: 1.0 });
    println!("Сумма площадей: {}", total_area(&rects));
}
```

```text
Площадь прямоугольник 2 на 5: 10.00
Площадь круг радиуса 1: 3.14
Сумма площадей: 11
```

Функции `print_area` и `total_area` ничего не знают о прямоугольниках и кругах: им нужно только умение из типажа. Добавьте треугольник с реализацией `Shape` — обе функции заработают с ним без единой правки.

### Пример 2. Счёт: два метода по умолчанию

Типаж `Account` требует двух методов и на их основе предлагает ещё два готовых.

```rust
trait Account {
    fn owner(&self) -> String;
    fn balance(&self) -> i32;

    fn report(&self) -> String {
        format!("{}: {} руб.", self.owner(), self.balance())
    }

    fn is_empty(&self) -> bool {
        self.balance() == 0
    }
}

struct Card {
    owner: String,
    balance: i32,
}

struct Deposit {
    owner: String,
    balance: i32,
    rate: u8,
}

impl Account for Card {
    fn owner(&self) -> String {
        self.owner.clone()
    }

    fn balance(&self) -> i32 {
        self.balance
    }
}

impl Account for Deposit {
    fn owner(&self) -> String {
        self.owner.clone()
    }

    fn balance(&self) -> i32 {
        self.balance
    }

    fn report(&self) -> String {
        format!(
            "{}: {} руб. под {}%",
            self.owner(),
            self.balance(),
            self.rate
        )
    }
}

fn main() {
    let card = Card {
        owner: String::from("Анна"),
        balance: 0,
    };
    let deposit = Deposit {
        owner: String::from("Борис"),
        balance: 1000,
        rate: 12,
    };
    println!("{}", card.report());
    println!("{}", card.is_empty());
    println!("{}", deposit.report());
}
```

```text
Анна: 0 руб.
true
Борис: 1000 руб. под 12%
```

Карточка реализовала только обязательные методы и получила `report` и `is_empty` даром. Вкладу стандартный отчёт не подошёл — он добавил ставку — и переписал один метод, оставив второй по умолчанию.

### Пример 3. Два ограничения и `where`

Нужно отсортировать результаты и вернуть их описания. Для сортировки требуется умение располагаться по порядку, для описания — типаж `Summary`. Оба умения записываются в одном условии:

```rust
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Score {
    points: u32,
    team: String,
}

trait Summary {
    fn summarize(&self) -> String;
}

impl Summary for Score {
    fn summarize(&self) -> String {
        format!("{} — {}", self.team, self.points)
    }
}

fn describe_sorted<T>(items: &mut [T]) -> Vec<String>
where
    T: Summary + Ord,
{
    items.sort();
    let mut descriptions = Vec::new();
    for item in items {
        descriptions.push(item.summarize());
    }
    descriptions
}

fn main() {
    let mut results = [
        Score {
            points: 3,
            team: String::from("Зенит"),
        },
        Score {
            points: 5,
            team: String::from("Спартак"),
        },
        Score {
            points: 1,
            team: String::from("Локомотив"),
        },
    ];
    for line in describe_sorted(&mut results) {
        println!("{}", line);
    }
}
```

```text
Локомотив — 1
Зенит — 3
Спартак — 5
```

- `Ord` — умение располагаться по порядку; метод `sort` среза требует его. Атрибут `derive` добавляет его автоматически: записи сравниваются по первому полю, `points`.
- `Summary` нужен, чтобы вызвать `summarize`. Без любого из двух ограничений код не компилируется: E0277 напомнит, какого именно умения не хватает.

## Практика

Задачи этого урока — в `m05-generics-traits/practice/src/lesson_02.rs`. Проверка — из папки `m05-generics-traits/practice`: `cargo test lesson_02`. Заготовки блоков `impl` уже стоят в файле — вам нужно вписать тела методов.

### Задача 1. Как описать себя

В файле объявлен типаж `Describe` с методом `describe`. Реализуйте его для структур `Student` и `Teacher`. Студент описывается как «студент Анна», преподаватель — как «преподаватель Борис, математика»: предмет берётся из поля. Ожидаемый результат: `describe` возвращает эти строки.

### Задача 2. Объявление: готовое и своё

У типажа `Titled` метод `announcement` уже имеет тело по умолчанию. Реализуйте `Titled` для структуры `Film`, написав только `title`, — тогда объявление выйдет по умолчанию: «Объявление: Метель». Для структуры `Urgent` напишите `title` и переопределите `announcement`, чтобы он возвращал «Срочно: Пожар». Ожидаемый результат: два разных объявления из одного типажа.

### Задача 3. Самое длинное имя

Функция `longest_name` получает срез значений, у которых есть имя. Типаж `Named` уже реализован для структуры `Pet`. Верните самое длинное имя. Ожидаемый результат: для питомцев «кот», «бегемот», «пёс» — «бегемот».

Подсказка: ограничение — `T: Named`. Метод типажа вызывается как обычный: `item.name()`.

### Задача 4. Приветствие всем

Функция `greet_all` получает срез значений с именами и возвращает вектор приветствий вида «Привет, кот». Ожидаемый результат: для «кот» и «пёс» — `["Привет, кот", "Привет, пёс"]`.

Подсказка: ограничение уже вынесено в условие `where` — потренируйтесь с этой формой. Каждое приветствие собирает `format!`.

### Задача 5 со звёздочкой. Умение для чужих типов

Реализуйте типаж `Counted` для `Vec<T>` — число элементов — и для `String` — число символов. Ожидаемый результат: у вектора из трёх чисел `count` даёт 3; у строки «кот» — 3.

Подсказка: оба блока `impl` уже стоят в файле. Такая реализация разрешена: типаж объявлен в вашем проекте, и вы вправе подключить его к готовым типам. Число символов даёт `chars().count()`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что такое типаж?

а) структура с обязательными полями  
б) описание методов, которые тип обязуется иметь  
в) способ хранить данные в куче  
г) сокращённая запись перечисления

**2.** Как записывается реализация типажа `Summary` для типа `Article`?

а) `trait Summary for Article`  
б) `Article impl Summary`  
в) `impl Article: Summary`  
г) `impl Summary for Article`

**3.** Что такое метод по умолчанию?

а) метод с готовым телом: тип может оставить его или переопределить  
б) метод, который нельзя вызывать  
в) первый метод в списке  
г) метод, обязательный для каждого типа

**4.** Может ли метод по умолчанию вызывать другой метод того же типажа?

а) нет, это запрещено  
б) только если тот тоже с телом по умолчанию  
в) да: у любого типа, реализующего типаж, этот метод обязательно будет  
г) только внутри `main`

**5.** Чем отличаются записи `fn f(item: &impl Summary)` и `fn f<T: Summary>(item: &T)`?

а) вторая работает быстрее  
б) по смыслу ничем; вторая нужна, когда тип используется несколько раз  
в) первая принимает любые типы, вторая — только структуры  
г) первая разрешена только в тестах

**6.** В функции `fn f(first: &impl Summary, second: &impl Summary)` могут ли аргументы иметь разные типы?

а) да: у каждого параметра свой безымянный тип  
б) нет: тип обязан быть одним и тем же  
в) только при `#[derive]`  
г) только если оба — строки

**7.** Для чего нужно условие `where`?

а) чтобы отключить проверку ограничений  
б) чтобы объявить новый типаж  
в) чтобы разрешить рекурсию  
г) чтобы вынести ограничения из сигнатуры, когда их много

**8.** Какую ошибку сообщает компилятор, если вызвать метод типажа у типа без его реализации?

а) E0407  
б) E0369  
в) E0277  
г) E0308

**9.** Какую ошибку сообщает компилятор, если в блоке `impl Trait for Type` описан метод, которого нет в типаже?

а) E0308  
б) E0407  
в) E0277  
г) E0063

**10.** Что означает запись `fn make() -> impl Summary`?

а) функция возвращает один конкретный тип, реализующий `Summary`, не называя его  
б) функция возвращает любой тип по желанию вызывающего  
в) функция ничего не возвращает  
г) функция возвращает типаж, а не значение

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `trait Summary { fn summarize(&self) -> String; }` | объявление типажа |
| `impl Summary for Article { … }` | реализация типажа для типа |
| метод с телом в типаже | метод по умолчанию; можно переопределить |
| `fn f(item: &impl Summary)` | аргумент любого типа с этим умением |
| `fn f<T: Summary>(item: &T)` | то же самое через параметр типа |
| `T: Summary + Clone` | несколько ограничений сразу |
| `where T: Summary` | ограничения вынесены в условие |
| `fn f() -> impl Summary` | возврат одного типа, реализующего типаж |

### Что вы теперь умеете

- [ ] объявлять типажи и реализовывать их для своих типов;
- [ ] писать методы по умолчанию и переопределять их;
- [ ] принимать в функциях значения по их умениям — через `impl Trait`, ограничение параметра и `where`;
- [ ] реализовывать типаж для обобщённого типа;
- [ ] читать ошибки E0277 и E0407;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Типажи — в книге | [Книга, гл. 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html) ([перевод](https://doc.rust-lang.ru/book/ch10-02-traits.html)) |
| Правила языка | [Справочник: типажи](https://doc.rust-lang.org/reference/items/traits.html) |
| Ключевые слова | [std: `trait`](https://doc.rust-lang.org/std/keyword.trait.html) · [`impl`](https://doc.rust-lang.org/std/keyword.impl.html) · [`where`](https://doc.rust-lang.org/std/keyword.where.html) |
| Число π и порядок | [std: `f64::consts`](https://doc.rust-lang.org/std/f64/consts/index.html) · [`Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html) |
| Краткие примеры | [Rust by Example: типажи](https://doc.rust-lang.org/rust-by-example/trait.html) · [`derive`](https://doc.rust-lang.org/rust-by-example/trait/derive.html) |
| Ошибки из урока | [Индекс ошибок: E0277](https://doc.rust-lang.org/error_codes/E0277.html) · [E0407](https://doc.rust-lang.org/error_codes/E0407.html) |

---

<details>
<summary>Ответы на тест</summary>

**1.** б) — типаж перечисляет методы, которые тип обязуется иметь.

**2.** г) — блок начинается с `impl`, за ним идёт имя типажа, затем `for` и тип.

**3.** а) — тело уже написано; реализация может оставить его как есть или заменить.

**4.** в) — у любого типа, реализующего типаж, обязательные методы точно есть.

**5.** б) — смысл один; параметр `T` нужен, чтобы сослаться на тип несколько раз.

**6.** а) — в каждом параметре `impl Trait` подразумевается свой тип. Один тип на оба аргумента даёт запись с `T`.

**7.** г) — условие `where` переносит ограничения ниже, и сигнатура остаётся читаемой.

**8.** в) — E0277: тип не реализует нужный типаж.

**9.** б) — E0407: в блоке реализации могут стоять только методы самого типажа.

**10.** а) — вызывающему известно только умение; конкретный тип скрыт, но внутри функции он один.

</details>
