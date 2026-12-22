# 7.4. `RefCell<T>`

**Модуль:** 7. Умные указатели · **Урок 4 из 7**  
**Предыдущий урок:** [7.3. `Rc<T>`](03-rc.md) · **Следующий урок:** [7.5. `Weak<T>`](05-weak.md)

## Цель урока

После этого урока вы сможете:

- объяснять, что такое внутренняя изменяемость;
- читать и изменять значение внутри `RefCell<T>`;
- предсказывать, какие заимствования `RefCell` допустит, а какие приведут к панике;
- избегать паники с помощью `try_borrow` и `try_borrow_mut`;
- соединять `Rc` и `RefCell`, чтобы получить общее изменяемое значение;
- держать заимствования короткими.

## Теория

### Правила, которые переезжают в рантайм

Правила заимствования из Модуля 2 компилятор проверяет во время компиляции: либо одна изменяемая ссылка, либо сколько угодно общих. Проверка бесплатна, но иногда мешает.

Например, у структуры есть счётчик обращений, и метод, принимающий `&self`, должен этот счётчик увеличить. Через `&self` менять поле нельзя — так скажет компилятор. Объявлять метод с `&mut self` тоже не выход: тогда функциям, которым нужно только читать, придётся получать изменяемую ссылку.

**Внутренняя изменяемость** — способ обойти это ограничение честно: структура снаружи неизменяемая, но внутри у неё есть значение, которое можно менять через общую ссылку. Правила заимствования при этом никуда не деваются — они проверяются во время выполнения. Нарушил — получишь панику, а не ошибку компиляции.

### `RefCell<T>`

`RefCell<T>` — обёртка, которая хранит значение и следит, кто его сейчас читает или изменяет. Значение из неё не достают разыменованием — его берут взаймы методами:

| Метод | Возвращает | Смысл |
|---|---|---|
| `borrow()` | `Ref<T>` | как `&T`: чтение |
| `borrow_mut()` | `RefMut<T>` | как `&mut T`: изменение |

`Ref` и `RefMut` — умные указатели с `Deref` (урок 7.2), поэтому с ними работают как с обычными ссылками:

```rust
use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(5);
    *cell.borrow_mut() += 1;
    println!("{}", cell.borrow());
}
```

```text
6
```

Обратите внимание: переменная `cell` объявлена **без** `mut`, а значение изменилось. Методы `borrow` и `borrow_mut` берут `&self` — в этом и состоит внутренняя изменяемость.

### Правила действуют — но во время выполнения

Несколько читателей — можно. Писатель — только один и только когда нет читателей. Всё как с обычными ссылками:

```rust
use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(String::from("кот"));
    let first = cell.borrow();
    let second = cell.borrow();
    println!("{} {}", first.len(), second.len());
    drop(first);
    drop(second);
    let writer = cell.borrow_mut();
    println!("{}", writer.len());
}
```

```text
3 3
3
```

Пока живы `first` и `second`, значение читают двое. Оба читателя уничтожены функцией `drop` — заимствование закончилось, и только теперь разрешён писатель.

Нарушение правила превращается в панику:

```rust,should_panic
use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(String::from("кот"));
    let reader = cell.borrow();
    let writer = cell.borrow_mut();
    println!("{}", writer.len());
}
```

```text
thread 'main' panicked at …:
already borrowed: BorrowMutError
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Место паники — внутри стандартной библиотеки, в методе `borrow_mut`, поэтому здесь оно заменено многоточием. Причина — «уже занято»: читатель `reader` жив; второй читатель не помешал бы, а вот писатель — нельзя.

И в обратную сторону — читатель при живом писателе:

```rust,should_panic
use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(1);
    let writer = cell.borrow_mut();
    let reader = cell.borrow();
    println!("{}", reader);
}
```

```text
thread 'main' panicked at …:
already mutably borrowed: BorrowError
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

И снова правило: пока есть писатель, читателей быть не может.

### Заимствование живёт, пока жив `Ref`

Начало заимствования — вызов `borrow` или `borrow_mut`. Конец — уничтожение возвращённого `Ref` или `RefMut`: в своём `drop` они сообщают `RefCell`, что заимствование закончилось. Чаще всего это конец области видимости переменной, в которую сохранён результат.

Отсюда — главная практическая ошибка: заимствование держат дольше, чем нужно.

```rust,should_panic
use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(vec![10]);
    let mut writer = cell.borrow_mut();
    writer.push(5);
    let sum: i32 = cell.borrow().iter().sum();
    println!("{}", sum);
}
```

```text
thread 'main' panicked at …:
already mutably borrowed: BorrowError
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

`writer` живёт до конца `main` и всё ещё изменяет вектор, когда программа пытается его прочитать. Достаточно сообщить, что изменение закончено:

```rust
use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(vec![10]);
    {
        let mut writer = cell.borrow_mut();
        writer.push(5);
    }
    let sum: i32 = cell.borrow().iter().sum();
    println!("{}", sum);
}
```

```text
15
```

Внутренний блок ограничил время жизни писателя: после него заимствование закончилось, и чтение прошло.

> **Совет.** Держите заимствование минимально коротким. Если результат заимствования не нужно сохранять — вызывайте `borrow_mut` прямо в выражении: `cell.borrow_mut().push(5);` — заимствование закончится в конце оператора. Если сохранили в переменную — уничтожьте, когда закончили: `drop(writer);`.

### Без паники: `try_borrow` и `try_borrow_mut`

Если «значение занято» — ожидаемая ситуация, паника не нужна. Пара методов с приставкой `try_` возвращает `Result` вместо паники:

```rust
use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(String::from("кот"));
    let reader = cell.borrow();
    match cell.try_borrow_mut() {
        Ok(mut writer) => writer.push_str("ик"),
        Err(_) => println!("значение уже читают"),
    }
    drop(reader);
    if let Ok(mut writer) = cell.try_borrow_mut() {
        writer.push_str("ик");
    }
    println!("{}", cell.borrow());
}
```

```text
значение уже читают
котик
```

Первый вызов не удался — значение читал `reader`. Второй, после `drop(reader)`, прошёл.

| Метод | Возвращает | При нарушении правила |
|---|---|---|
| `borrow()` | `Ref<T>` — как `&T` | паника «already mutably borrowed» |
| `borrow_mut()` | `RefMut<T>` — как `&mut T` | паника «already borrowed» |
| `try_borrow()` | `Result<Ref<T>, BorrowError>` | `Err` |
| `try_borrow_mut()` | `Result<RefMut<T>, BorrowMutError>` | `Err` |

### `Rc<RefCell<T>>`: общее и изменяемое

В уроке 7.3 `Rc` не дал изменить общее значение — и это ограничение снимается парой с `RefCell`: `Rc` отвечает за то, что владельцев много, `RefCell` — за то, что значение можно менять:

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let shared = Rc::new(RefCell::new(String::from("общий")));
    let first = Rc::clone(&shared);
    let second = Rc::clone(&shared);
    first.borrow_mut().push_str(" текст");
    println!("{}", second.borrow());
}
```

```text
общий текст
```

`first` изменил строку, а `second` увидел результат — значение одно. Вызов `first.borrow_mut()` сработал по цепочке `Deref`: `Rc` отдал `RefCell`, тот — `RefMut`.

> **Внимание.** Именно в паре «`Rc` плюс `RefCell`» возникают циклы ссылок и утечки из урока 7.3: теперь узел может начать ссылаться на другой узел. Как разорвать цикл — в уроке 7.5.

### Когда применять

Внутренняя изменяемость нужна, когда без неё нельзя:

- метод с `&self` должен что-то изменить: счётчик обращений, кэш, журнал;
- значение лежит в `Rc`, то есть у него несколько владельцев;
- узлы графа связаны в обе стороны, и каждый должен уметь менять список соседей.

Если хватает обычного `&mut` — берите `&mut`: проверка на этапе компиляции надёжнее паники во время выполнения. В многопоточном коде `RefCell` неприменим, как и `Rc`, — там используют `Mutex` и `RwLock` (Модуль 11).

> **Запомните.** `RefCell<T>` переносит правила заимствования с компиляции на время выполнения. Читайте через `borrow`, меняйте через `borrow_mut`, не уверены — `try_borrow`. Заимствование живёт, пока жив `Ref`, — держите его коротким.

## Примеры

### Пример 1. Счётчик обращений

Страница считает, сколько раз её открыли. Метод `open` принимает `&self` — вызывающему коду не нужна изменяемая ссылка на страницу, — а счётчик всё равно растёт:

```rust
use std::cell::RefCell;

struct Page {
    title: String,
    hits: RefCell<u32>,
}

impl Page {
    fn open(&self) {
        *self.hits.borrow_mut() += 1;
    }

    fn hit_count(&self) -> u32 {
        *self.hits.borrow()
    }
}

fn main() {
    let pages = [
        Page {
            title: String::from("Главная"),
            hits: RefCell::new(0),
        },
        Page {
            title: String::from("О нас"),
            hits: RefCell::new(0),
        },
    ];
    for _ in 0..3 {
        pages[0].open();
    }
    pages[1].open();
    for page in &pages {
        println!("{} — {}", page.title, page.hit_count());
    }
}
```

```text
Главная — 3
О нас — 1
```

Заимствования здесь длятся ровно один оператор: счётчик увеличили — и тут же отпустили.

### Пример 2. Кэш

Кэш хранит уже вычисленные ответы. Метод `price` принимает `&self`, но при промахе пополняет кэш:

```rust
use std::cell::RefCell;
use std::collections::HashMap;

struct Cache {
    entries: RefCell<HashMap<String, u32>>,
}

impl Cache {
    fn price(&self, name: &str) -> u32 {
        if let Some(price) = self.entries.borrow().get(name) {
            return *price;
        }
        let price = name.chars().count() as u32 * 10;
        self.entries.borrow_mut().insert(name.to_string(), price);
        price
    }
}

fn main() {
    let cache = Cache {
        entries: RefCell::new(HashMap::new()),
    };
    println!("{}", cache.price("ручка"));
    println!("{}", cache.price("тетрадь"));
    println!("{}", cache.price("ручка"));
    println!("в кэше: {}", cache.entries.borrow().len());
}
```

```text
50
70
50
в кэше: 2
```

Порядок важен: сначала чтение через `borrow`, затем — только если значения нет — запись через `borrow_mut`. Заимствование-чтение закончилось вместе с `if let`, и записи оно не мешает. Третий вызов взял готовую цену из кэша.

### Пример 3. Общий журнал

Две части программы пишут в один журнал. Журнал — общее изменяемое значение, то есть `Rc<RefCell<…>>`:

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn log(journal: &Rc<RefCell<Vec<String>>>, text: &str) {
    journal.borrow_mut().push(String::from(text));
}

fn main() {
    let journal = Rc::new(RefCell::new(Vec::new()));
    let server_journal = Rc::clone(&journal);
    let database_journal = Rc::clone(&journal);
    log(&server_journal, "сервер запущен");
    log(&database_journal, "база данных готова");
    println!("записей: {}", journal.borrow().len());
    for line in journal.borrow().iter() {
        println!("- {}", line);
    }
}
```

```text
записей: 2
- сервер запущен
- база данных готова
```

Каждая часть пишет через своего владельца, а записи попадают в один список.

## Практика

Задачи этого урока — в `m07-smart-pointers/practice/src/lesson_04.rs`. Проверка — из папки `m07-smart-pointers/practice`: `cargo test lesson_04`.

### Задача 1. Счётчик обращений

В файле объявлена структура `Counter` с полем `hits: RefCell<u32>` и конструктором. Допишите метод `hit`, который увеличивает счётчик, и `hit_count`, который возвращает его значение. Ожидаемый результат: новый счётчик даёт 0; после трёх обращений — 3.

Подсказка: запись — `*self.hits.borrow_mut() += 1;`, чтение — `*self.hits.borrow()`.

### Задача 2. Список имён

В файле объявлена структура `Names` с полем `inner: RefCell<Vec<String>>`. Допишите методы: `add` добавляет имя, `count` возвращает количество имён, `longest` возвращает самое длинное имя. Ожидаемый результат: после добавления «кот» и «бегемот» счётчик равен 2, а `longest` даёт «бегемот»; для пустого списка — `None`.

Подсказка: все три метода принимают `&self`. Для `longest` заимствуйте список через `borrow`, выберите самое длинное имя и превратите его в `String` через `clone`.

### Задача 3. Безопасное удвоение

Напишите `safe_double`, которая удваивает значение в `RefCell`, если оно никем не занято, и возвращает `true`; если занято — ничего не делает и возвращает `false`. Паниковать нельзя. Ожидаемый результат: для свободного значения 21 получается 42 и `true`; при живом читателе — `false`, значение не меняется.

Подсказка: `try_borrow_mut` возвращает `Result`; разберите его в `match`.

### Задача 4. Общий список

Напишите `push_shared`, которая добавляет число в общий список `Rc<RefCell<Vec<i32>>>`, и `sum_shared`, которая возвращает сумму его чисел. Ожидаемый результат: один владелец добавил 3 к `[1, 2]`, второй видит сумму 6.

Подсказка: `list.borrow_mut().push(value)` и `list.borrow().iter().sum()`.

### Задача 5 со звёздочкой. Двусторонние связи

В файле объявлена структура `Node`: имя и список соседей `Vec<Rc<RefCell<Node>>>`. Напишите `connect`, которая связывает два узла в обе стороны, `degree` — число соседей узла — и `neighbour_names` — имена соседей. Ожидаемый результат: после связи «первый» и «второй» у каждого один сосед, и у «первого» это «второй».

Подсказка: в `connect` сначала добавьте `second` в список соседей `first`, затем наоборот. Каждое заимствование — отдельным оператором.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что такое внутренняя изменяемость?

а) изменение значения без всяких правил  
б) изменение через `mut`-переменную  
в) изменение значения через общую ссылку; правила заимствования проверяются во время выполнения  
г) любая структура с полем `Vec`

**2.** Что возвращает `cell.borrow_mut()`?

а) `&mut T`  
б) `RefMut<T>` — умный указатель, аналог `&mut T`  
в) `Option<T>`  
г) `Box<T>`

**3.** Что произойдёт, если вызвать `borrow_mut()`, пока жив результат `borrow()`?

а) метод вернёт `None`  
б) запись пройдёт, чтение прервётся  
в) ошибка компиляции  
г) паника «already borrowed»

**4.** Как взять значение взаймы и не паниковать, если оно занято?

а) использовать `try_borrow` или `try_borrow_mut` — они возвращают `Result`  
б) обернуть значение в `Box`  
в) объявить `RefCell` с `mut`  
г) сначала вызвать `borrow`, затем `borrow_mut`

**5.** Что напечатает этот код?

```rust,ignore
let cell = RefCell::new(5);
*cell.borrow_mut() += 1;
*cell.borrow_mut() += 1;
println!("{}", cell.borrow());
```

а) `5`  
б) `6`  
в) `7`  
г) паника: второе `borrow_mut` незаконно

**6.** Когда заканчивается заимствование у `RefCell`?

а) в конце оператора, всегда  
б) когда уничтожен `Ref` или `RefMut`  
в) при следующем вызове `borrow`  
г) в конце программы

**7.** Зачем соединяют `Rc` и `RefCell`?

а) чтобы у значения было много владельцев и его можно было менять  
б) чтобы значение попало в кучу  
в) чтобы избежать паники  
г) чтобы значение стало `Copy`

**8.** Что произойдёт с этим кодом?

```rust,ignore
let cell = RefCell::new(1);
let writer = cell.borrow_mut();
let reader = cell.borrow();
```

а) напечатается 1  
б) `reader` будет равен `None`  
в) ошибка компиляции  
г) паника «already mutably borrowed»

**9.** Можно ли пользоваться `RefCell<T>` в нескольких потоках?

а) да, он для этого и создан  
б) да, если внутри `Copy`-тип  
в) нет: для потоков нужны `Mutex` и `RwLock`  
г) только для чтения

**10.** Чем является `Ref<T>`?

а) обычной ссылкой `&T`  
б) умным указателем с `Deref` на `T`, который освобождает заимствование при уничтожении  
в) копией значения  
г) типажом

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `RefCell::new(value)` | обёртка с проверкой заимствования во время выполнения |
| `cell.borrow()` | чтение; возвращает `Ref<T>` |
| `cell.borrow_mut()` | изменение; возвращает `RefMut<T>` |
| `cell.borrow_mut().push(x);` | короткое заимствование — на один оператор |
| `try_borrow()`, `try_borrow_mut()` | то же самое, но `Result` вместо паники |
| `drop(writer);` | закончить заимствование досрочно |
| `Rc<RefCell<T>>` | много владельцев и возможность изменять |

### Что вы теперь умеете

- [ ] объяснять, что такое внутренняя изменяемость;
- [ ] читать и изменять значение внутри `RefCell<T>`;
- [ ] предсказывать, какие заимствования приведут к панике;
- [ ] избегать паники через `try_borrow` и `try_borrow_mut`;
- [ ] соединять `Rc` и `RefCell` и держать заимствования короткими;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Внутренняя изменяемость — в книге | [Книга, гл. 15.5](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html) ([перевод](https://doc.rust-lang.ru/book/ch15-05-interior-mutability.html)) |
| Стандартная библиотека | [std: `RefCell`](https://doc.rust-lang.org/std/cell/struct.RefCell.html) · [`Ref`](https://doc.rust-lang.org/std/cell/struct.Ref.html) · [`RefMut`](https://doc.rust-lang.org/std/cell/struct.RefMut.html) · [модуль `std::cell`](https://doc.rust-lang.org/std/cell/index.html) |
| Ошибки заимствования | [std: `BorrowError`](https://doc.rust-lang.org/std/cell/struct.BorrowError.html) · [`BorrowMutError`](https://doc.rust-lang.org/std/cell/struct.BorrowMutError.html) |
| Краткие примеры | [Rust by Example: `RefCell`](https://doc.rust-lang.org/rust-by-example/scope/borrow/ref.html) |
| Потокобезопасные аналоги — на будущее | [std: `Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html) · [Книга, гл. 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html) ([перевод](https://doc.rust-lang.ru/book/ch16-03-shared-state.html)) |

---

<details>
<summary>Ответы на тест</summary>

**1.** в) — снаружи значение выглядит неизменяемым, а меняется через `&self`; правила проверяет не компилятор, а сам тип во время выполнения.

**2.** б) — `RefMut<T>` ведёт себя как `&mut T` и держит заимствование, пока жив.

**3.** г) — писатель не может появиться, пока есть читатель; нарушение правила — паника.

**4.** а) — `try_borrow` и `try_borrow_mut` возвращают `Err`, если значение занято.

**5.** в) — каждое заимствование живёт один оператор, поэтому они не пересекаются: 5 + 1 + 1 = 7.

**6.** б) — в деструкторе `Ref` и `RefMut` сообщают `RefCell`, что заимствование закончилось.

**7.** а) — `Rc` даёт много владельцев, `RefCell` — возможность изменять; по отдельности чего-то не хватает.

**8.** г) — читатель при живом писателе — нарушение правила, паника во время выполнения.

**9.** в) — `RefCell` не потокобезопасен; для потоков — `Mutex` и `RwLock`.

**10.** б) — `Ref<T>` реализует `Deref`, а его уничтожение освобождает заимствование.
</details>
