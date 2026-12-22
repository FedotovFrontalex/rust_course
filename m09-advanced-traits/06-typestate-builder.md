# 9.6. Шаблоны со статусами

**Модуль:** 9. Продвинутые типажи, времена жизни и проектирование API · **Урок 6 из 7**  
**Предыдущий урок:** [9.5. Проектирование API](05-api-design.md) · **Следующий:** [9.7. Чтение сложных сигнатур](07-reading-signatures.md)

## Цель урока

После этого урока вы сможете:

- объяснять принцип «недопустимые состояния нельзя выразить в типах»;
- превращать проверки во время выполнения в параметры-состояния типа;
- писать переходы между состояниями, которые забирают значение;
- создавать построитель с цепочкой вызовов и объяснять разницу между потребляющим и непотребляющим вариантами;
- закрывать построителем пропуск обязательного шага.

## Теория

### Статус, который нельзя забыть

Соединением можно пользоваться только после подключения. Обычное решение — флаг и проверка в каждом методе:

```rust
struct Connection {
    address: String,
    connected: bool,
}

impl Connection {
    fn new(address: impl Into<String>) -> Self {
        Connection {
            address: address.into(),
            connected: false,
        }
    }

    fn connect(&mut self) {
        self.connected = true;
    }

    fn send(&self, message: &str) -> Result<(), String> {
        if !self.connected {
            return Err(String::from("соединение не установлено"));
        }
        println!("{message} → {}", self.address);
        Ok(())
    }
}

fn main() {
    let mut connection = Connection::new("example.org");
    let _ = connection.send("привет");
    connection.connect();
    let _ = connection.send("привет");
}
```

```text
привет → example.org
```

Первый вызов `send` молча вернул ошибку: флаг ещё не поднят. Здесь одна строка вывода — а в большой программе забытый `connect` ищут часами. Каждый новый метод обязан помнить о проверке, а компилятор ничем не помогает.

### Typestate: состояние — это тип

Шаблон **typestate** («тип-состояние») убирает флаг. Каждое состояние получает собственный тип, а основной тип — параметр:

```rust
struct Closed;

struct Connected;

struct Connection<S> {
    address: String,
    state: S,
}

impl Connection<Closed> {
    fn open(address: impl Into<String>) -> Self {
        Connection {
            address: address.into(),
            state: Closed,
        }
    }

    fn connect(self) -> Connection<Connected> {
        println!("подключаемся к {}", self.address);
        Connection {
            address: self.address,
            state: Connected,
        }
    }
}

impl Connection<Connected> {
    fn send(&self, message: &str) {
        println!("{message} → {}", self.address);
    }

    fn close(self) -> Connection<Closed> {
        println!("соединение с {} закрыто", self.address);
        Connection {
            address: self.address,
            state: Closed,
        }
    }
}

fn main() {
    let connection = Connection::open("example.org").connect();
    connection.send("привет");
    connection.close();
}
```

```text
подключаемся к example.org
привет → example.org
соединение с example.org закрыто
```

Три ингредиента шаблона:

1. **Типы-состояния.** `Closed` и `Connected` — пустые структуры. Места они не занимают и существуют только для проверщика типов.
2. **Основной тип с параметром.** `Connection<Closed>` и `Connection<Connected>` — с точки зрения компилятора разные типы, хотя данные в них одни и те же.
3. **Переходы.** Методы объявляются в своём блоке `impl` для каждого состояния. Переход забирает `self` и возвращает значение с другим параметром.

Вывод типа делает запись короткой: `Connection::open("example.org")` имеет тип `Connection<Closed>`, потому что `open` объявлен только для этого состояния. Переменная после `.connect()` уже имеет тип `Connection<Connected>`.

Теперь ошибки порядка ловит компилятор. Отправить данные до подключения нельзя:

```rust,compile_fail,E0599
struct Closed;

struct Connected;

struct Connection<S> {
    address: String,
    state: S,
}

impl Connection<Closed> {
    fn open(address: impl Into<String>) -> Self {
        Connection {
            address: address.into(),
            state: Closed,
        }
    }

    fn connect(self) -> Connection<Connected> {
        Connection {
            address: self.address,
            state: Connected,
        }
    }
}

impl Connection<Connected> {
    fn send(&self, message: &str) {
        println!("{message} → {}", self.address);
    }
}

fn main() {
    let connection = Connection::open("example.org");
    connection.send("привет");
}
```

```text
error[E0599]: no method named `send` found for struct `Connection<Closed>` in the current scope
```

У `Connection<Closed>` метода `send` нет. Проверка `if !self.connected` больше не нужна: функцию невозможно вызвать там, где она не имеет смысла. И пользоваться закрытым соединением нельзя:

```rust,compile_fail,E0382
struct Closed;

struct Connected;

struct Connection<S> {
    address: String,
    state: S,
}

impl Connection<Closed> {
    fn open(address: impl Into<String>) -> Self {
        Connection {
            address: address.into(),
            state: Closed,
        }
    }

    fn connect(self) -> Connection<Connected> {
        Connection {
            address: self.address,
            state: Connected,
        }
    }
}

impl Connection<Connected> {
    fn close(self) -> Connection<Closed> {
        Connection {
            address: self.address,
            state: Closed,
        }
    }
}

fn main() {
    let connection = Connection::open("example.org").connect();
    let closed = connection.close();
    connection.send("ещё раз");
}
```

```text
error[E0382]: borrow of moved value: `connection`
```

Метод `close` забрал `connection` (урок 2.2), и старое имя больше не указывает на значение. Прочитать старое соединение после закрытия не выйдет.

> **Почему это работает.** Правила владения из урока 2.2 запрещают пользоваться значением после перемещения. Typestate опирается на них: пока переход не выполнен, у значения просто нет методов следующего шага.

Цена и выигрыш:

| Что получаем | Чем платим |
|---|---|
| неверный порядок действий не компилируется | свой блок `impl` для каждого состояния |
| проверки во время выполнения исчезают | тип состояния виден в сигнатурах: `Connection<Connected>` |
| типы-состояния ничего не стоят в памяти | переход перемещает значение целиком; для больших данных их выносят в кучу и переносят поле с ними |
| статус понятен из типа без чтения кода | нельзя положить в одну коллекцию значения разных состояний без обобщённости или `Box<dyn …>` |

> **Граница гарантии.** Typestate опирается на перемещения. Функции `std::mem::swap` и `std::mem::replace` умеют незаметно подменять значения, поэтому против намеренного обхода шаблон не защищает — только от случайных ошибок.

### Шаблон построителя

Другая частая задача — собрать значение с многими настройками. Перечислять все поля в литерале неудобно: нужно знать каждое поле и повторять значения по умолчанию. Конструктор с десятью аргументами ещё хуже. Шаблон **построителя** (builder) собирает значение шаг за шагом (C-BUILDER):

1. Отдельный тип `ReportBuilder` хранит будущие настройки.
2. Статическая функция `Report::builder` создаёт построитель со значениями по умолчанию.
3. Методы-настройщики задают параметры и возвращают построитель — получается цепочка.
4. Завершающий метод `build` собирает готовое значение.

### Непотребляющий построитель

Методы берут построитель по изменяемой ссылке и возвращают её же:

```rust
struct Report {
    title: String,
    lines: usize,
}

struct ReportBuilder {
    title: String,
    lines: usize,
}

impl Report {
    fn builder(title: impl Into<String>) -> ReportBuilder {
        ReportBuilder {
            title: title.into(),
            lines: 10,
        }
    }
}

impl ReportBuilder {
    fn lines(&mut self, lines: usize) -> &mut Self {
        self.lines = lines;
        self
    }

    fn build(&self) -> Report {
        Report {
            title: self.title.clone(),
            lines: self.lines,
        }
    }
}

fn main() {
    let mut builder = Report::builder("Итоги");
    builder.lines(5);
    let short = builder.build();
    builder.lines(100);
    let long = builder.build();
    println!("{} {}", short.lines, long.lines);
}
```

```text
5 100
```

Построитель остался у владельца, поэтому его использовали дважды: собрали короткий отчёт, поменяли настройку и собрали длинный. Плата — в `build`: готовый отчёт владеет собственной строкой, и её приходится клонировать.

### Потребляющий построитель

Методы забирают построитель и возвращают его же:

```rust
struct Report {
    title: String,
    lines: usize,
}

struct ReportBuilder {
    title: String,
    lines: usize,
}

impl Report {
    fn builder(title: impl Into<String>) -> ReportBuilder {
        ReportBuilder {
            title: title.into(),
            lines: 10,
        }
    }
}

impl ReportBuilder {
    fn lines(mut self, lines: usize) -> Self {
        self.lines = lines;
        self
    }

    fn build(self) -> Report {
        Report {
            title: self.title,
            lines: self.lines,
        }
    }
}

fn main() {
    let report = Report::builder("Итоги").lines(5).build();
    println!("{} {}", report.title, report.lines);
}
```

```text
Итоги 5
```

Запись `mut self` в параметре означает: функция забирает построитель и может его изменять. Вернув `self`, она передаёт построитель следующему звену цепочки.

| | Непотребляющий | Потребляющий |
|---|---|---|
| Методы-настройщики | `&mut self` → `&mut Self` | `mut self` → `Self` |
| Использовать построитель повторно | да | нет: после `build` он перемещён |
| Клонирование при сборке | обычно нужно | не нужно |
| Совместимость с typestate | нет: через `&mut` состояние типа не изменить | да |
| Пример в стандартной библиотеке | `std::process::Command` | `std::thread::Builder` |

Rust API Guidelines предпочитает непотребляющий вариант: он удобнее, когда настройки зависят от условий. Потребляющий выбирают, когда завершающий метод должен забрать данные построителя, — и всегда, когда нужен статус.

### Построитель со статусом

Объединим оба шаблона. Пусть запрос нельзя отправить без тела. Построитель получает параметр-состояние, а метод `send` объявлен только для состояния «тело задано»:

```rust
use std::marker::PhantomData;

struct NoBody;

struct WithBody;

struct RequestBuilder<B> {
    url: String,
    body: Option<String>,
    marker: PhantomData<B>,
}

impl RequestBuilder<NoBody> {
    fn new(url: impl Into<String>) -> Self {
        RequestBuilder {
            url: url.into(),
            body: None,
            marker: PhantomData,
        }
    }

    fn body(self, text: impl Into<String>) -> RequestBuilder<WithBody> {
        RequestBuilder {
            url: self.url,
            body: Some(text.into()),
            marker: PhantomData,
        }
    }
}

impl RequestBuilder<WithBody> {
    fn send(self) -> String {
        format!("POST {}: {}", self.url, self.body.unwrap_or_default())
    }
}

fn main() {
    let request = RequestBuilder::new("example.org/api").body("кот");
    println!("{}", request.send());
}
```

```text
POST example.org/api: кот
```

Здесь состояние — не поле с типом-состоянием, а маркер `PhantomData<B>` из урока 9.4: телу запроса незачем зависеть от параметра. Пропуск обязательного шага не компилируется:

```rust,compile_fail,E0599
use std::marker::PhantomData;

struct NoBody;

struct WithBody;

struct RequestBuilder<B> {
    url: String,
    body: Option<String>,
    marker: PhantomData<B>,
}

impl RequestBuilder<NoBody> {
    fn new(url: impl Into<String>) -> Self {
        RequestBuilder {
            url: url.into(),
            body: None,
            marker: PhantomData,
        }
    }

    fn body(self, text: impl Into<String>) -> RequestBuilder<WithBody> {
        RequestBuilder {
            url: self.url,
            body: Some(text.into()),
            marker: PhantomData,
        }
    }
}

impl RequestBuilder<WithBody> {
    fn send(self) -> String {
        format!("POST {}: {}", self.url, self.body.unwrap_or_default())
    }
}

fn main() {
    let request = RequestBuilder::new("example.org/api");
    println!("{}", request.send());
}
```

```text
error[E0599]: no method named `send` found for struct `RequestBuilder<NoBody>` in the current scope
```

Компилятор подскажет выход: у `RequestBuilder<NoBody>` есть только `body`, и только оно приводит к состоянию, где `send` существует.

## Примеры

### Пример 1. Переход с проверкой

Переход может завершиться неудачей — тогда он возвращает `Result`, а следующий шаг доступен только при успехе:

```rust
struct Draft;

struct Reviewed;

struct Document<S> {
    text: String,
    state: S,
}

impl Document<Draft> {
    fn new(text: impl Into<String>) -> Self {
        Document {
            text: text.into(),
            state: Draft,
        }
    }

    fn review(self) -> Result<Document<Reviewed>, String> {
        if self.text.is_empty() {
            return Err(String::from("пустой документ нельзя проверить"));
        }
        println!("документ проверен");
        Ok(Document {
            text: self.text,
            state: Reviewed,
        })
    }
}

impl Document<Reviewed> {
    fn publish(self) {
        println!("опубликовано: {}", self.text);
    }
}

fn main() {
    match Document::new("").review() {
        Ok(_) => println!("не должно было получиться"),
        Err(message) => println!("{message}"),
    }
    match Document::new("инструкция").review() {
        Ok(document) => document.publish(),
        Err(message) => println!("{message}"),
    }
}
```

```text
пустой документ нельзя проверить
документ проверен
опубликовано: инструкция
```

Опубликовать получилось только проверенный непустой документ. Ни одна из проверок не выполняется во время выполнения повторно: тип результата уже всё сказал.

### Пример 2. Построитель запроса

Потребляющий построитель с необязательными настройками:

```rust
struct Query {
    table: String,
    filter: Option<String>,
    limit: Option<usize>,
}

impl Query {
    fn builder(table: impl Into<String>) -> QueryBuilder {
        QueryBuilder {
            table: table.into(),
            filter: None,
            limit: None,
        }
    }

    fn sql(&self) -> String {
        let mut text = format!("SELECT * FROM {}", self.table);
        if let Some(condition) = &self.filter {
            text.push_str(" WHERE ");
            text.push_str(condition);
        }
        if let Some(count) = self.limit {
            text.push_str(" LIMIT ");
            text.push_str(&count.to_string());
        }
        text
    }
}

struct QueryBuilder {
    table: String,
    filter: Option<String>,
    limit: Option<usize>,
}

impl QueryBuilder {
    fn filter(mut self, condition: impl Into<String>) -> Self {
        self.filter = Some(condition.into());
        self
    }

    fn limit(mut self, count: usize) -> Self {
        self.limit = Some(count);
        self
    }

    fn build(self) -> Query {
        Query {
            table: self.table,
            filter: self.filter,
            limit: self.limit,
        }
    }
}

fn main() {
    let plain = Query::builder("users").build();
    let filtered = Query::builder("users").filter("age > 18").limit(5).build();
    println!("{}", plain.sql());
    println!("{}", filtered.sql());
}
```

```text
SELECT * FROM users
SELECT * FROM users WHERE age > 18 LIMIT 5
```

Вызывающий задаёт только нужные настройки и читает цепочку сверху вниз. Внутри `Query` поля приватные: собрать некорректный запрос в обход построителя нельзя (C-STRUCT-PRIVATE).

### Пример 3. Построитель требует получателя

Тема письма — необязательная настройка, а получатель — обязательный шаг. Поэтому метод `summary` объявлен только для состояния `Ready`:

```rust
use std::marker::PhantomData;

struct NoRecipient;

struct Ready;

struct Mail<S> {
    to: Option<String>,
    subject: String,
    marker: PhantomData<S>,
}

impl Mail<NoRecipient> {
    fn draft() -> Self {
        Mail {
            to: None,
            subject: String::new(),
            marker: PhantomData,
        }
    }

    fn to(self, address: impl Into<String>) -> Mail<Ready> {
        Mail {
            to: Some(address.into()),
            subject: self.subject,
            marker: PhantomData,
        }
    }
}

impl<S> Mail<S> {
    fn subject(mut self, text: impl Into<String>) -> Self {
        self.subject = text.into();
        self
    }
}

impl Mail<Ready> {
    fn summary(self) -> String {
        format!(
            "кому: {}, тема: {}",
            self.to.unwrap_or_default(),
            self.subject
        )
    }
}

fn main() {
    let mail = Mail::draft().subject("Отчёт").to("anna@example.org");
    println!("{}", mail.summary());
}
```

```text
кому: anna@example.org, тема: Отчёт
```

Блок `impl<S> Mail<S>` годится для любого состояния: необязательные настройки разрешены на каждом шаге. А вот `summary` без адресата не существует.

## Практика

Задачи этого урока — в `m09-advanced-traits/practice/src/lesson_06.rs`. Проверка — из папки `m09-advanced-traits/practice`: `cargo test lesson_06`.

### Задача 1. Дверь с двумя состояниями

В файле даны типы-состояния `Closed`, `Open` и структура `Door<S>` с конструктором закрытой двери. Напишите переходы: метод `open` для `Door<Closed>` и метод `close` для `Door<Open>`.

**Ожидаемый результат:** `Door::closed("склад").open().close().open().name()` даёт «склад».

**Подсказка:** посмотрите на `Connection` из теории: переход забирает `self`, переносит поля и подставляет новый тип-состояние.

### Задача 2. Переход с проверкой

Даны состояния `Draft`, `Reviewed`, `Published` и структура `Document<S>`. Напишите метод `review` для `Document<Draft>`: пустой документ он отклоняет с сообщением «пустой документ», непустой — пропускает в состояние `Reviewed`. Затем напишите `publish` для `Document<Reviewed>`: он возвращает `Document<Published>`.

**Ожидаемый результат:** `Document::draft("").review()` даёт `Err` с сообщением «пустой документ»; для «инструкция» — `Ok`, после чего `publish().text()` даёт «инструкция».

**Подсказка:** у `review` возвращаемый тип — `Result<Document<Reviewed>, String>`. Публикация ничем не отличается от переходов задачи 1.

### Задача 3. Построитель запроса

Даны структура `Query` с готовым методом `sql` и структура `QueryBuilder`. Напишите построитель: методы `filter`, `limit` и `build`.

**Ожидаемый результат:** `Query::builder("users").build().sql()` даёт «SELECT * FROM users»; цепочка `.filter("age > 18").limit(5)` даёт «SELECT * FROM users WHERE age > 18 LIMIT 5».

**Подсказка:** все три метода забирают `self`; первые два возвращают `self`, последний собирает `Query`, перенося поля.

### Задача 4. Обязательный получатель

Даны состояния `NoRecipient`, `Ready` и структура `Mail<S>` с функцией `draft` и готовым методом `summary` для `Mail<Ready>`. Напишите метод `to` — переход из `NoRecipient` в `Ready` — и метод `subject`, доступный в любом состоянии.

**Ожидаемый результат:** `Mail::draft().subject("Отчёт").to("anna@example.org").summary()` даёт «кому: anna@example.org, тема: Отчёт». Тему можно задать и после адресата.

**Подсказка:** `subject` объявляют в блоке `impl<S> Mail<S>`: он меняет поле, но не состояние.

### Задача 5 со звёздочкой. Несколько обязательных шагов

Заказ начинается в состоянии `Empty`. Напишите метод `add` для `Order<Empty>`, который добавляет первый товар и переводит заказ в `WithItems`; метод `add` для `Order<WithItems>`, который добавляет следующий товар; и метод `receipt` для `Order<WithItems>`, который возвращает текст чека.

**Ожидаемый результат:** `Order::empty().add("кот", 100).add("пёс", 50).receipt()` даёт «товары: кот, пёс; сумма: 150».

**Подсказка:** в первом `add` создайте вектор с одним элементом; во втором измените `self` (`mut self`) и верните его. Для чека пригодится `join` (урок 4.3).

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** В чём идея шаблона typestate?

а) хранить статус в поле `bool` и проверять его в каждом методе  
б) проверять статус через `panic!`  
в) хранить статус в `Option`  
г) сделать каждый статус отдельным типом, чтобы неверный порядок не компилировался

**2.** Как метод-переход меняет состояние в typestate?

а) изменяет поле `state` по `&mut self`  
б) забирает `self` и возвращает значение с другим параметром типа  
в) возвращает `Result`  
г) меняет глобальную переменную

**3.** Метод `send` объявлен только для `Connection<Connected>`. Что произойдёт при вызове `send` у `Connection<Closed>`?

а) паника во время выполнения  
б) вернётся `Err`  
в) ошибка компиляции E0599  
г) метод выполнится для обоих состояний

**4.** Почему после `let closed = connection.close();` нельзя вызвать `connection.send(…)`?

а) значение перемещено: ошибка E0382  
б) `send` стал приватным  
в) `close` возвращает `()`  
г) соединение удалено из кучи

**5.** Зачем нужен шаблон построителя?

а) чтобы скрыть поля структуры от самого модуля  
б) чтобы собирать значение с многими необязательными настройками шаг за шагом  
в) чтобы ускорить создание структуры  
г) чтобы обойтись без `String`

**6.** Какой построитель предпочитают Rust API Guidelines?

а) потребляющий: методы забирают `self`  
б) возвращающий `Result`  
в) непотребляющий: методы берут `&mut self` и возвращают `&mut Self`  
г) построитель на макросах

**7.** Что делает метод `fn lines(mut self, n: usize) -> Self` построителя?

а) забирает построитель и возвращает его же — так получается цепочка  
б) изменяет построитель по ссылке  
в) создаёт готовый объект  
г) копирует построитель

**8.** Чем хорош непотребляющий построитель?

а) по нему получается однострочник  
б) его нельзя использовать дважды  
в) он не требует `mut`  
г) один построитель можно использовать несколько раз

**9.** Что означает тип `RequestBuilder<NoBody>`?

а) построитель, у которого уже есть тело  
б) построитель, которому ещё не задали тело; метод `send` для него не объявлен  
в) построитель без параметров  
г) ошибку компиляции

**10.** Зачем в построителе со статусом нужно поле `PhantomData<B>`?

а) чтобы хранить тело запроса  
б) чтобы построитель стал `Copy`  
в) чтобы параметр `B` считался использованным  
г) чтобы работала цепочка вызовов

## Итоги

### Шпаргалка

| Элемент шаблона | Что делает |
|---|---|
| `struct Closed;` | тип-состояние: пустая структура без размера |
| `struct Connection<S> { …, state: S }` | основной тип: каждое состояние — отдельный тип |
| `impl Connection<Connected> { … }` | методы, доступные только в этом состоянии |
| `fn connect(self) -> Connection<Connected>` | переход: забирает значение, возвращает новое состояние |
| `fn lines(&mut self, n: usize) -> &mut Self` | непотребляющий построитель: можно использовать повторно |
| `fn lines(mut self, n: usize) -> Self` | потребляющий построитель: цепочка без клонирования |
| `fn build(self) -> Report` | завершающий метод: собирает значение |
| `marker: PhantomData<B>` | состояние построителя без поля данных |

### Что вы теперь умеете

- [ ] объяснять, как typestate превращает ошибки порядка в ошибки компиляции;
- [ ] писать переходы между состояниями, в том числе с проверкой;
- [ ] выбирать между потребляющим и непотребляющим построителем;
- [ ] закрывать построителем пропуск обязательного шага;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Построитель: обе разновидности | [API Guidelines: Type safety](https://rust-lang.github.io/api-guidelines/type-safety.html) · [std: `Command`](https://doc.rust-lang.org/std/process/struct.Command.html) — непотребляющий · [`thread::Builder`](https://doc.rust-lang.org/std/thread/struct.Builder.html) — потребляющий |
| Построитель в каталоге шаблонов (неофициальный) | [Builder](https://rust-unofficial.github.io/patterns/patterns/creational/builder.html) · [принципы проектирования](https://rust-unofficial.github.io/patterns/additional_resources/design-principles.html) |
| Маркер состояния | [std: `PhantomData`](https://doc.rust-lang.org/std/marker/struct.PhantomData.html) |
| Функции, обходящие гарантии переходов | [`mem::replace`](https://doc.rust-lang.org/std/mem/fn.replace.html) · [`mem::swap`](https://doc.rust-lang.org/std/mem/fn.swap.html) |
| Ошибки урока | [E0599](https://doc.rust-lang.org/error_codes/E0599.html) · [E0382](https://doc.rust-lang.org/error_codes/E0382.html) |

---

<details>
<summary>Ответы на тест</summary>

**1.** г) — каждое состояние становится типом, и методы следующего шага просто не существуют для предыдущего.

**2.** б) — переход забирает значение: старое имя больше нельзя использовать, остаётся только новое состояние.

**3.** в) — у `Connection<Closed>` нет метода `send`; это и есть ошибка E0599.

**4.** а) — `close` забрал значение, и обращение по старому имени нарушает правила владения (E0382).

**5.** б) — построитель собирает настройки шаг за шагом, освобождая от конструкторов с десятком аргументов.

**6.** в) — непотребляющий вариант удобнее, когда настройки зависят от условий.

**7.** а) — `mut self` забирает построитель, `-> Self` возвращает его следующему звену цепочки.

**8.** г) — построитель остаётся у владельца, и его можно использовать для нескольких значений.

**9.** б) — у состояния `NoBody` нет метода `send`: сначала задайте тело.

**10.** в) — без маркера компилятор счёл бы параметр `B` неиспользуемым (урок 9.4).

</details>
