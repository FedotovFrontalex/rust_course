# 9.3. Ассоциированные типы

**Модуль:** 9. Продвинутые типажи, времена жизни и проектирование API · **Урок 3 из 7**  
**Предыдущий урок:** [9.2. Вариантность](02-variance.md) · **Следующий:** [9.4. Ограничения и маркеры](04-constraints-markers.md)

## Цель урока

После этого урока вы сможете:

- объяснять разницу между параметром-типом и ассоциированным типом;
- реализовывать типажи с ассоциированными типами и использовать их в обобщённых функциях;
- объявлять ассоциированные константы;
- писать супертрейты и понимать, что они требуют;
- узнавать blanket-реализации и создавать свои;
- вызывать метод полным синтаксисом `<Type as Trait>::method`, когда имён несколько.

## Теория

### Зачем типажу «дырка» для типа

Вы уже встречали связанный тип: `type Error` у `TryFrom` (урок 5.4), `type Output` у `Add` (урок 5.7), `type Item` у `Iterator` (урок 6.3). В документации его называют **ассоциированным типом**. Идея простая: типаж объявляет имя типа, а каждая реализация выбирает для него конкретный тип.

```rust
struct Parcel {
    weight: u32,
}

struct Scales;
struct Tape;

trait Measure {
    /// Единица, в которой прибор отдаёт результат.
    type Unit;

    /// Показание прибора для посылки.
    fn reading(&self, parcel: &Parcel) -> (u32, Self::Unit);
}

#[derive(Debug)]
struct Grams;
#[derive(Debug)]
struct Centimetres;

impl Measure for Scales {
    type Unit = Grams;

    fn reading(&self, parcel: &Parcel) -> (u32, Self::Unit) {
        (parcel.weight, Grams)
    }
}

impl Measure for Tape {
    type Unit = Centimetres;

    fn reading(&self, _parcel: &Parcel) -> (u32, Self::Unit) {
        (30, Centimetres)
    }
}

fn main() {
    let parcel = Parcel {
        weight: 1200,
    };
    let (weight, unit) = Scales.reading(&parcel);
    println!("{weight} {unit:?}");
}
```

```text
1200 Grams
```

Разбор:

- `type Unit;` в типаже — обещание: «у каждой реализации есть тип `Unit`»;
- `type Unit = Grams;` в реализации — выполнение обещания; записывается до методов;
- `Self::Unit` — «тот `Unit`, который выбран в этой реализации»;
- у весов `Scales.reading(&parcel)` возвращает `(u32, Grams)`, у рулетки — `(u32, Centimetres)`.

Чем это отличается от типажа с параметром-типом вроде `AsRef<T>`?

| | Параметр-тип `T` | Ассоциированный тип |
|---|---|---|
| Кто выбирает тип | тот, кто вызывает: `AsRef<str>` или `AsRef<[u8]>` | тот, кто реализует типаж |
| Реализаций для одного типа | сколько нужно — по одной на каждый `T` | ровно одна |
| Примеры | `From<T>`, `AsRef<T>`, `TryFrom<T>` | `Iterator::Item`, `Deref::Target` |

Правило выбора: если для типа ответ единственный («итератор по строкам отдаёт `String`») — ассоциированный тип; если вариантов много (`&str` можно представить и как `&str`, и как `&[u8]`) — параметр-тип.

### Обобщённый код с ассоциированным типом

Функция, которой всё равно, какой передали прибор, записывает тип через `D::Unit`:

```rust
use std::fmt::Debug;

struct Parcel {
    weight: u32,
}

struct Scales;

struct Grams;

trait Measure {
    /// Единица прибора.
    type Unit: Debug;

    /// Показание прибора для посылки.
    fn reading(&self, parcel: &Parcel) -> (u32, Self::Unit);
}

impl Measure for Scales {
    type Unit = Grams;

    fn reading(&self, parcel: &Parcel) -> (u32, Self::Unit) {
        (parcel.weight, Grams)
    }
}

impl Debug for Grams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "г")
    }
}

fn print_reading(device: &impl Measure, parcel: &Parcel) {
    let (value, unit) = device.reading(parcel);
    println!("{value} {unit:?}");
}

fn unit_of<D: Measure>(device: &D, parcel: &Parcel) -> D::Unit {
    device.reading(parcel).1
}

fn main() {
    let parcel = Parcel { weight: 1200 };
    print_reading(&Scales, &parcel);
    println!("{:?}", unit_of(&Scales, &parcel));
}
```

```text
1200 г
г
```

Здесь три новые записи:

- `type Unit: Debug;` — ограничение на ассоциированный тип: каждая реализация обязана выбрать тип с `Debug`. Без него строка `{unit:?}` не компилировалась бы: компилятор не знает, что за тип скрывается за `Unit`;
- `D::Unit` — путь к ассоциированному типу; читается «`Unit` из реализации `Measure` для `D`». Его можно писать в возвращаемом типе, параметрах, локальных переменных;
- `device.reading(parcel).1` — второй элемент кортежа, он и имеет тип `D::Unit`.

> **Параметр по умолчанию.** У типажа может быть и параметр-тип, и ассоциированный тип одновременно. Так устроен `Add`: `Rhs` — параметр со значением по умолчанию (`Add<Rhs = Self>`), а `Output` — ассоциированный тип. Поэтому для сложения одинаковых типов достаточно написать `impl Add for Money`, а для смешанных — `impl Add<f64> for Money`.

### Ассоциированные константы

Константа может жить в блоке `impl` — рядом с функциями и методами:

```rust
struct Tariff;

impl Tariff {
    const PRICE_PER_KG: u32 = 7;

    fn cost(weight: u32) -> u32 {
        weight * Self::PRICE_PER_KG
    }
}

fn main() {
    println!("{} {}", Tariff::PRICE_PER_KG, Tariff::cost(3));
}
```

```text
7 21
```

Правила те же, что для ассоциированных функций из урока 3.2, плюс одно от констант:

- записывают `Тип::ИМЯ` или `Self::ИМЯ` внутри блока;
- имена записывают заглавными буквами, а слова разделяют подчёркиванием: за строчные буквы компилятор выдаёт предупреждение;
- значение известно на этапе компиляции, его можно подставить в массивы, границы и другие константы.

Константа есть и у типажа. Тогда каждая реализация задаёт свою:

```rust
trait Limit {
    /// Предельная масса в граммах.
    const MAX_WEIGHT: u32;
}

struct Cargo {
    weight: u32,
}

impl Limit for Cargo {
    const MAX_WEIGHT: u32 = 20_000;
}

fn main() {
    let max = <Cargo as Limit>::MAX_WEIGHT;
    println!("{max}");
}
```

```text
20000
```

Запись `<Cargo as Limit>::MAX_WEIGHT` — тот же приём, что `<Type as Trait>::method` ниже: если бы у `Cargo` была ещё константа с именем `MAX_WEIGHT` в собственном блоке `impl`, полная форма избавила бы от спора.

### Супертрейты

Иногда методам типажа нужен ещё один типаж. Строка для журнала аудита печатает значение — значит, нужен `Display`. Требование записывают после двоеточия:

```rust
use std::fmt::Display;

struct Payment {
    amount: u32,
}

impl Display for Payment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "платёж: {}", self.amount)
    }
}

trait Audited: Display {
    /// Строка для журнала аудита.
    fn audit_line(&self) -> String {
        format!("[аудит] {self}")
    }
}

impl Audited for Payment {}

fn main() {
    let payment = Payment { amount: 500 };
    println!("{}", payment.audit_line());
}
```

```text
[аудит] платёж: 500
```

- `trait Audited: Display` читается «`Audited` требует `Display`». Типаж после двоеточия называют **супертрейтом**.
- Благодаря супертрейту тело `audit_line` может печатать `self`.
- `impl Audited for Payment {}` — реализация пустая: метод достался по умолчанию, а `Display` уже реализован выше.

Супертрейтов может быть несколько: `trait Audited: Display + Debug`. То же условие записывают и через `where`: `trait Audited where Self: Display { … }`.

Без супертрейта реализация не проходит:

```rust,compile_fail,E0277
struct Plan {
    name: String,
}

trait Audited: std::fmt::Display {
    fn audit_line(&self) -> String {
        format!("[аудит] {self}")
    }
}

impl Audited for Plan {
    fn audit_line(&self) -> String {
        format!("[аудит] {}", self.name)
    }
}

fn main() {
    let plan = Plan {
        name: String::from("весенний"),
    };
    println!("{}", plan.audit_line());
}
```

```text
error[E0277]: `Plan` doesn't implement `std::fmt::Display`
```

Компилятор перечисляет недостающее условие и добавляет: `required for `Plan` to implement `Audited``. Лечение одно — реализовать `Display` для `Plan`.

> **Невидимый супертрейт.** У каждого типажа незаметно есть супертрейт `Sized`: по умолчанию методы требуют, чтобы `Self` имел известный размер. Как снять это требование — в уроке 9.4.

### Blanket-реализации

Словом blanket («одеяло») называют реализацию, которая накрывает сразу все типы с указанным ограничением:

```rust
use std::fmt::Display;

trait Braced {
    /// Текст в фигурных скобках.
    fn braced(&self) -> String;
}

impl<T: Display> Braced for T {
    fn braced(&self) -> String {
        format!("{{{self}}}")
    }
}

fn main() {
    println!("{} {}", 255u8.braced(), "кот".braced());
}
```

```text
{255} {кот}
```

- `impl<T: Display> Braced for T` читается «для любого `T` с `Display`».
- Отдельных реализаций писать не пришлось: метод появился у чисел, строк и всего, что умеет печататься.
- В `format!("{{{self}}}")` двойные `{{` и `}}` печатают фигурную скобку, а `{self}` — значение.

В стандартной библиотеке такие реализации встречаются на каждом шагу:

- `impl<T: Display + ?Sized> ToString for T` — поэтому у любого типа с `Display` есть метод `to_string()`;
- `impl<I: Iterator> IntoIterator for I` — поэтому итератор можно передать в цикл `for` напрямую;
- `impl<'a, E: Error + 'a> From<E> for Box<dyn Error + 'a>` — поэтому `?` превращает любую ошибку в `Box<dyn Error>` (урок 5.6).

У blanket-реализации есть следствие: она занимает типаж целиком. Если `Payment` реализует `Display`, написать `impl Braced for Payment` отдельно уже нельзя — компилятор сообщит о конфликтующих реализациях (E0119). Поэтому blanket пишут, когда поведение действительно одинаково для всех типов с данным ограничением. Правило сироты из урока 5.7 действует и здесь: blanket-реализацию чужого типажа для чужих типов добавить нельзя.

### Полный синтаксис вызова

Метод вызывают тремя способами:

| Запись | Когда годится |
|---|---|
| `report.title()` | когда метод находится однозначно |
| `Titled::title(&report)` | короткая форма: удобно, когда метода нет в области видимости или имя нужно уточнить |
| `<Report as Titled>::title(&report)` | полный синтаксис: снимает любую неоднозначность |

Неоднозначность возникает, когда два типажа объявляют метод с одним именем и оба реализованы для одного типа:

```rust,compile_fail,E0034
struct Report;

trait Titled {
    fn title(&self) -> String;
}

trait Logged {
    fn title(&self) -> String;
}

impl Titled for Report {
    fn title(&self) -> String {
        String::from("Отчёт за квартал")
    }
}

impl Logged for Report {
    fn title(&self) -> String {
        String::from("[журнал] отчёт за квартал")
    }
}

fn main() {
    let report = Report;
    println!("{}", report.title());
}
```

```text
error[E0034]: multiple applicable items in scope
```

Точка в `report.title()` не подсказывает, какой из двух методов нужен. Полный синтаксис называет типаж явно:

```rust,ignore
let for_readers = <Report as Titled>::title(&report);
let for_log = <Report as Logged>::title(&report);
```

Запись `<Report as Titled>::title` читается «метод `title` из реализации `Titled` для `Report`». Аргументы перечисляют следом, как у обычного метода: первый — то, что было бы `self`. Короткая форма `Titled::title(&report)` здесь тоже работает: имя типажа уже всё уточнило.

> **Где незаменима только полная форма.** При преобразованиях. Запись `Into::into("кот")` не говорит, во что превращать, а `<String as From<&str>>::from("кот")` называет и исходный тип, и результат (урок 5.4).

## Примеры

### Пример 1. Один типаж — три датчика

Тип показания выбирает реализация, а обобщённые функции работают с любым датчиком:

```rust
use std::fmt::Debug;

trait Device {
    /// Что отдаёт датчик.
    type Reading: Debug;

    /// Текущее показание.
    fn read(&self) -> Self::Reading;
}

struct Thermometer;

struct Counter;

struct Clock;

impl Device for Thermometer {
    type Reading = f64;

    fn read(&self) -> Self::Reading {
        21.5
    }
}

impl Device for Counter {
    type Reading = u32;

    fn read(&self) -> Self::Reading {
        42
    }
}

impl Device for Clock {
    type Reading = String;

    fn read(&self) -> Self::Reading {
        String::from("12:30")
    }
}

fn show<D: Device>(device: &D)
where
    D::Reading: std::fmt::Display,
{
    println!("{}", device.read());
}

fn twice<D: Device>(device: &D) -> (D::Reading, D::Reading) {
    (device.read(), device.read())
}

fn main() {
    show(&Thermometer);
    let (first, second) = twice(&Counter);
    println!("{first} {second}");
    show(&Clock);
}
```

```text
21.5
42 42
12:30
```

Функции `show` и `twice` ничего не знают ни о термометре, ни о часах. Им достаточно обещаний типажа: «показание можно напечатать» и «тип показания называется `Reading`».

### Пример 2. Супертрейт и константа

Типаж `Rated` требует `Display` и приносит собственную константу:

```rust
use std::fmt::Display;

trait Rated: Display {
    /// Годовая ставка.
    const RATE: f64;

    /// Строка для сводки.
    fn summary(&self) -> String {
        format!("{self}: ставка {}", Self::RATE)
    }
}

struct Deposit;

impl Display for Deposit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "вклад")
    }
}

impl Rated for Deposit {
    const RATE: f64 = 0.08;
}

fn main() {
    println!("{}", Deposit.summary());
}
```

```text
вклад: ставка 0.08
```

Метод `summary` написал автор типажа один раз. В нём доступны печать через `Display` и константа через `Self::RATE`, поэтому каждому продукту хватает двух коротких реализаций.

### Пример 3. Разрешаем конфликт имён

Та же ситуация, что с ошибкой E0034, — но с готовым решением:

```rust
struct Report;

trait Titled {
    /// Заголовок для читателей.
    fn title(&self) -> String;
}

trait Logged {
    /// Заголовок для журнала.
    fn title(&self) -> String;
}

impl Titled for Report {
    fn title(&self) -> String {
        String::from("Отчёт за квартал")
    }
}

impl Logged for Report {
    fn title(&self) -> String {
        String::from("[журнал] отчёт за квартал")
    }
}

fn titles(report: &Report) -> (String, String) {
    (
        <Report as Titled>::title(report),
        <Report as Logged>::title(report),
    )
}

fn main() {
    let report = Report;
    let (for_readers, for_log) = titles(&report);
    println!("{for_readers} | {for_log}");
}
```

```text
Отчёт за квартал | [журнал] отчёт за квартал
```

Такие конфликты случаются и со стандартными типажами. У `std::io::Write` и у `std::fmt::Write` есть общий метод `write_fmt`: когда подключены оба типажа, макрос `write!` не может выбрать, какой из них вызвать. Полный синтаксис всегда расставляет всё по местам.

## Практика

Задачи этого урока — в `m09-advanced-traits/practice/src/lesson_03.rs`. Проверка — из папки `m09-advanced-traits/practice`: `cargo test lesson_03`.

В этом уроке вы не только дополняете тела: в нескольких задачах нужно написать блоки `impl` целиком.

### Задача 1. Датчики с разными показаниями

В файле объявлен типаж `Device` с ассоциированным типом `Reading`. Реализация для `Thermometer` начата — допишите метод `read`, чтобы он возвращал 21.5. Для `Counter` напишите реализацию с нуля: показание — число 42 типа `u32`.

**Ожидаемый результат:** `Thermometer.read()` равно 21.5, `Counter.read()` равно 42.

**Подсказка:** начните реализацию со строки `type Reading = u32;`, затем объявите метод с возвращаемым типом `Self::Reading`.

### Задача 2. Константы в структуре и в типаже

В блоке `impl Cargo` объявите константу `MAX_WEIGHT` типа `u32` со значением 20 000. Затем реализуйте для `Cargo` типаж `Limit`: его константа `MAX_WEIGHT` берётся из `Cargo::MAX_WEIGHT`, а метод `is_allowed` возвращает `true`, когда масса груза не больше предела.

**Ожидаемый результат:** `Cargo::MAX_WEIGHT` и `<Cargo as Limit>::MAX_WEIGHT` равны 20 000. Груз массой 19 000 проходит, груз массой 20 001 — нет.

**Подсказка:** внутри реализации типажа пишите `Self::MAX_WEIGHT` или `Cargo::MAX_WEIGHT` — обе записи равнозначны.

### Задача 3. Супертрейт

В файле объявлен типаж `Audited: Display` с методом `audit_line`. Реализуйте для `Payment` типаж `Display` (строка вида «платёж: 500»), а затем подключите `Audited`.

**Ожидаемый результат:** для платежа в 500 метод `to_string()` даёт «платёж: 500», а `audit_line()` — «[аудит] платёж: 500».

**Подсказка:** реализация `Audited` может быть пустой — метод уже написан в типаже. Сначала `Display`, потом `Audited`: в обратном порядке компилятор укажет на недостающий супертрейт.

### Задача 4. Два метода с одним именем

`Report` реализует два типажа, и в обоих есть метод `title`. Напишите функцию `both_titles`, которая возвращает оба заголовка: для читателей и для журнала.

**Ожидаемый результат:** функция возвращает кортеж из строк «Отчёт за квартал» и «[журнал] отчёт за квартал».

**Подсказка:** обычный вызов `report.title()` неоднозначен. Используйте полный синтаксис `<Report as Titled>::title(report)` — по одному вызову на каждый элемент кортежа.

### Задача 5 со звёздочкой

В файле объявлен типаж `Braced` с методом `braced`. Напишите blanket-реализацию для всех типов с `Display`: метод возвращает текст значения в фигурных скобках.

**Ожидаемый результат:** `255u8.braced()` даёт `{255}`, а `"кот".braced()` даёт `{кот}`.

**Подсказка:** заголовок реализации — `impl<T: Display> Braced for T`. Внутри тела используйте `format!`, а фигурные скобки напечатайте удвоенными `{{` и `}}`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Чем ассоциированный тип отличается от параметра-типа в типаже?

а) ничем: это разные названия одного  
б) ассоциированный тип выбирает реализация, параметр — тот, кто использует типаж  
в) ассоциированный тип работает только с `dyn Trait`  
г) параметр-тип нельзя использовать в структурах

**2.** Дана обобщённая функция `fn unit_of<D: Measure>(device: &D) -> …`. Как записать тип показания прибора?

а) `D::Unit`  
б) `D<Unit>`  
в) `Unit<D>`  
г) `D.unit()`

**3.** Зачем в объявлении типажа пишут `type Reading: Debug;`?

а) это тип по умолчанию, если реализация его не указала  
б) чтобы показание хранилось в куче  
в) чтобы `Reading` стал владеющим типом  
г) чтобы в обобщённом коде показание можно было печатать через `Debug`

**4.** Как правильно назвать ассоциированную константу?

а) `max_weight`  
б) `MaxWeight`  
в) `MAX_WEIGHT`  
г) `_max_weight`

**5.** Что означает запись `trait Audited: Display`?

а) реализовать `Audited` можно только для типов с `Display`  
б) `Audited` — типаж-объект  
в) `Display` наследует методы `Audited`  
г) каждый метод типажа обязан возвращать `String`

**6.** Какая ошибка возникнет, если реализовать `Audited: Display` для типа без `Display`?

а) E0382  
б) E0277  
в) E0106  
г) никакой: `Display` реализуется сам

**7.** Что такое blanket-реализация?

а) реализация с пустым телом  
б) метод с телом по умолчанию  
в) реализация только для `Box<T>`  
г) реализация типажа сразу для всех типов с указанным ограничением

**8.** Какая запись всегда однозначно вызывает метод `title` из типажа `Titled` для значения `report`?

а) `report.title()`  
б) `title(report)`  
в) `<Report as Titled>::title(report)`  
г) `report::Titled.title()`

**9.** Что напечатает программа?

```rust,ignore
use std::fmt::Display;

trait Braced {
    fn braced(&self) -> String;
}

impl<T: Display> Braced for T {
    fn braced(&self) -> String {
        format!("[{self}]")
    }
}

fn main() {
    println!("{}", 7u8.braced());
}
```

а) `[7]`  
б) `{7}`  
в) `7`  
г) ошибку компиляции: у `u8` нет метода `braced`

**10.** Уже есть blanket-реализация `impl<T: Display> Braced for T`. Почему для `Payment` с реализованным `Display` нельзя дописать `impl Braced for Payment`?

а) потому что `Payment` — локальный тип  
б) реализации конфликтуют, компилятор сообщит E0119  
в) blanket-реализации нельзя комбинировать с обычными нигде  
г) можно, если объявить обычную реализацию раньше

## Итоги

### Шпаргалка

| Запись | Что делает |
|---|---|
| `type Reading;` в типаже | объявляет ассоциированный тип: у каждой реализации свой |
| `type Reading = f64;` | выбирает тип для данной реализации |
| `type Reading: Debug;` | ограничение: с показанием можно работать как с `Debug` |
| `D::Reading`, `Self::Reading` | путь к ассоциированному типу |
| `const MAX_WEIGHT: u32 = 20_000;` | ассоциированная константа: заглавные буквы, значения известны на этапе компиляции |
| `trait Audited: Display { … }` | супертрейт: `Audited` требует `Display` |
| `impl<T: Display> Braced for T { … }` | blanket-реализация для всех типов с `Display` |
| `Titled::title(&report)` | короткая форма вызова |
| `<Report as Titled>::title(&report)` | полный синтаксис: всегда однозначно |

### Что вы теперь умеете

- [ ] реализовывать типажи с ассоциированными типами;
- [ ] использовать ассоциированный тип в обобщённых функциях;
- [ ] объявлять ассоциированные константы в структурах и типажах;
- [ ] писать супертрейты и объяснять, что они требуют;
- [ ] узнавать blanket-реализации и создавать свои;
- [ ] вызывать метод полным синтаксисом, когда имён несколько;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Ассоциированные типы | [Книга, гл. 20.2](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html) ([перевод](https://doc.rust-lang.ru/book/ch19-03-advanced-traits.html)) · [Rust by Example: проблема](https://doc.rust-lang.org/rust-by-example/generics/assoc_items/the_problem.html) · [решение](https://doc.rust-lang.org/rust-by-example/generics/assoc_items/types.html) |
| Строгие определения | [Справочник: ассоциированные элементы](https://doc.rust-lang.org/reference/items/associated-items.html) · [типажи](https://doc.rust-lang.org/reference/items/traits.html) · [реализации](https://doc.rust-lang.org/reference/items/implementations.html) |
| Супертрейты и конфликт имён | [Rust by Example: супертрейты](https://doc.rust-lang.org/rust-by-example/trait/supertraits.html) · [разрешение конфликта](https://doc.rust-lang.org/rust-by-example/trait/disambiguating.html) |
| Вызов метода | [Справочник: выражения вызова](https://doc.rust-lang.org/reference/expressions/call-expr.html) |
| Blanket-реализации в стандартной библиотеке | [`IntoIterator`](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html) · [`From`](https://doc.rust-lang.org/std/convert/trait.From.html) · [`ToString`](https://doc.rust-lang.org/std/string/trait.ToString.html) |
| Имена констант | [API Guidelines: Naming](https://rust-lang.github.io/api-guidelines/naming.html) |
| Ошибки урока | [E0277](https://doc.rust-lang.org/error_codes/E0277.html) · [E0034](https://doc.rust-lang.org/error_codes/E0034.html) · [E0119](https://doc.rust-lang.org/error_codes/E0119.html) |

---

<details>
<summary>Ответы на тест</summary>

**1.** б) — параметр-тип выбирает тот, кто вызывает (`AsRef<str>`), а ассоциированный тип — тот, кто реализует типаж.

**2.** а) — `D::Unit` читается «`Unit` из реализации `Measure` для `D`».

**3.** г) — ограничение разрешает обобщённому коду пользоваться методами `Debug`; без него тип показания неизвестен.

**4.** в) — имена констант пишут заглавными буквами с подчёркиваниями; иначе компилятор предупреждает.

**5.** а) — `Display` становится супертрейтом: без него реализацию отклонят с E0277.

**6.** б) — не выполнено условие супертрейта, а E0277 и есть «условие не выполнено».

**7.** г) — одна реализация накрывает все типы с ограничением, как `ToString` для всех типов с `Display`.

**8.** в) — полный синтаксис называет и тип, и типаж; вызов через точку при конфликте имён не проходит.

**9.** а) — blanket-реализация даёт метод любому типу с `Display`, а форматная строка заключает значение в квадратные скобки.

**10.** б) — тип `Payment` уже покрыт blanket-реализацией, и вторая реализация типажа для того же типа конфликтует с ней.

</details>
