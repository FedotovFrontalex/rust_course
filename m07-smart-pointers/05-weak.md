# 7.5. `Weak<T>`

**Модуль:** 7. Умные указатели · **Урок 5 из 7**  
**Предыдущий урок:** [7.4. `RefCell<T>`](04-refcell.md) · **Следующий урок:** [7.6. Остальные](06-others.md)

## Цель урока

После этого урока вы сможете:

- объяснять, что такое слабая ссылка и чем она отличается от сильной;
- создавать слабые ссылки через `Rc::downgrade` и пользоваться ими через `upgrade`;
- разрывать циклы ссылок в структурах из `Rc`;
- строить связь «родитель — потомок», не вызывая утечек;
- проверять счётчиками сильных и слабых ссылок, кто кого держит.

## Теория

### Ссылка, которая не держит

В уроке 7.3 `Rc<T>` создал проблему: два узла, которые ссылаются друг на друга, никогда не освобождаются. Каждый держит другого сильной ссылкой — и счётчики не доходят до нуля.

`Weak<T>` — «слабая» ссылка на то же значение. Она знает, где значение лежит, но **не считает себя его владельцем**: не увеличивает сильный счётчик и не мешает значению уничтожиться. Если значение живо — слабая ссылка позволяет добраться до него. Если уничтожено — честно сообщает об этом.

| | `Rc<T>` — сильная | `Weak<T>` — слабая |
|---|---|---|
| увеличивает сильный счётчик | да | нет |
| держит значение живым | да | нет |
| доступ к значению | напрямую, через `Deref` | через `upgrade()` — с проверкой |

### Создание и использование

Слабую ссылку получают из сильной функцией `Rc::downgrade`. Чтобы воспользоваться ею, значение нужно «повысить» обратно до `Rc` методом `upgrade`:

```rust
use std::rc::{Rc, Weak};

fn main() {
    let settings = Rc::new(String::from("настройки"));
    let observer: Weak<String> = Rc::downgrade(&settings);
    println!(
        "сильных: {} слабых: {}",
        Rc::strong_count(&settings),
        Rc::weak_count(&settings)
    );
    match observer.upgrade() {
        Some(shared) => println!("настройки ещё живы: {}", shared),
        None => println!("настроек уже нет"),
    }
    drop(settings);
    println!("{}", observer.upgrade().is_none());
}
```

```text
сильных: 1 слабых: 1
настройки ещё живы: настройки
true
```

Разберём по шагам.

1. `Rc::downgrade(&settings)` создал слабую ссылку. Сильный счётчик остался равен 1, слабый стал 1.
2. `upgrade()` вернул `Some` с обычным `Rc<String>`, пока настройки живы. На время работы с этим `Rc` слабая ссылка «стала сильной»: значение гарантированно не исчезнет.
3. `drop(settings)` уничтожил единственного сильного владельца. Значение уничтожилось — слабая ссылка его не удержала.
4. Теперь `upgrade()` возвращает `None`.

Именно поэтому `upgrade` возвращает `Option<Rc<T>>`, а не `Rc<T>`: значение может исчезнуть в любой момент между вызовами, и проверка обязательна.

> **Совет.** Не храните результат `upgrade` дольше, чем нужно. Полученный `Rc` — полноправный владелец: пока он жив, значение не уничтожится, даже если все остальные владельцы ушли.

### Разрыв цикла

Вернёмся к циклу из урока 7.3 и сделаем одну из двух связей слабой:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: String,
    partners: RefCell<Vec<Weak<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("узел «{}» удалён", self.name);
    }
}

fn main() {
    let first = Rc::new(Node {
        name: String::from("первый"),
        partners: RefCell::new(Vec::new()),
    });
    let second = Rc::new(Node {
        name: String::from("второй"),
        partners: RefCell::new(Vec::new()),
    });
    first.partners.borrow_mut().push(Rc::downgrade(&second));
    second.partners.borrow_mut().push(Rc::downgrade(&first));
    println!(
        "сильных: {} {}",
        Rc::strong_count(&first),
        Rc::strong_count(&second)
    );
}
```

```text
сильных: 1 1
узел «второй» удалён
узел «первый» удалён
```

Теперь ни один узел не держит другой: оба счётчика равны единице — только переменные в `main`. Когда `main` заканчивается, узлы уничтожаются, и деструкторы сообщают об этом. Слабые ссылки остались в списках, но значения, на которые они показывали, больше нет.

> **Запомните.** Цикл рвётся там, где владение не обязательно. Одно направление делается сильным (`Rc`), другое — слабым (`Weak`).

### Связь «родитель — потомок»

Дерево — самый частый случай. Родитель владеет потомками: пока жив родитель, живут и его потомки. А потомок на родителя не владеет — ссылка на родителя лишь путь наверх. Отсюда правило:

| Направление | Ссылка | Почему |
|---|---|---|
| родитель → потомок | сильная, `Rc` | родитель владеет потомками |
| потомок → родитель | слабая, `Weak` | путь наверх не должен удерживать дерево |

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Item {
    name: String,
    parent: RefCell<Weak<Item>>,
    children: RefCell<Vec<Rc<Item>>>,
}

fn attach(parent: &Rc<Item>, child: &Rc<Item>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

fn main() {
    let root = Rc::new(Item {
        name: String::from("корень"),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    });
    let branch = Rc::new(Item {
        name: String::from("ветка"),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    });
    attach(&root, &branch);
    println!("у корня сильных: {}", Rc::strong_count(&root));
    println!("у ветки сильных: {}", Rc::strong_count(&branch));
    let parent = branch.parent.borrow().upgrade();
    match parent {
        Some(item) => println!("родитель ветки: {}", item.name),
        None => println!("родителя нет"),
    }
}
```

```text
у корня сильных: 1
у ветки сильных: 2
родитель ветки: корень
```

Посмотрите на счётчики.

- У корня **один** сильный владелец — переменная `root`. Ветка держит его только слабо.
- У ветки **два** — переменная `branch` и список детей корня.

Если убрать `root`, корень исчезнет — а вместе с ним и его список детей. У ветки останется один владелец. Когда уйдёт и он, исчезнет и ветка. Цикла нет: владение идёт только сверху вниз.

### `Weak::new`: «родителя нет»

У корня дерева родителя нет, и это нужно как-то выразить. `Weak::new()` создаёт слабую ссылку в никуда: её `upgrade()` всегда возвращает `None`. Тот же результат дало бы поле `Option<Weak<Item>>`: выбор — дело вкуса; вариант с `Weak::new()` короче в использовании, потому что проверка одна — `upgrade`.

### Три шага при работе со слабой ссылкой

1. Получите сильную ссылку: `weak.upgrade()`.
2. Проверьте результат — `match` или `if let`: значение могло уже исчезнуть.
3. Не храните полученный `Rc` дольше, чем нужно: с ним вы — владелец.

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Item {
    name: String,
    parent: RefCell<Weak<Item>>,
    children: RefCell<Vec<Rc<Item>>>,
}

fn parent_name(item: &Rc<Item>) -> Option<String> {
    let parent = item.parent.borrow().upgrade();
    parent.map(|parent| parent.name.clone())
}

fn main() {
    let root = Rc::new(Item {
        name: String::from("корень"),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    });
    let branch = Rc::new(Item {
        name: String::from("ветка"),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    });
    *branch.parent.borrow_mut() = Rc::downgrade(&root);
    root.children.borrow_mut().push(Rc::clone(&branch));
    println!("у корня детей: {}", root.children.borrow().len());
    println!("{:?}", parent_name(&branch));
    println!("{:?}", parent_name(&root));
}
```

```text
у корня детей: 1
Some("корень")
None
```

У ветки есть родитель, у корня нет — и обе ситуации обработаны одной проверкой.

| Операция | Что делает |
|---|---|
| `Rc::downgrade(&rc)` | слабая ссылка; слабый счётчик + 1, сильный не меняется |
| `weak.upgrade()` | `Option<Rc<T>>`: `Some`, пока значение живо |
| `Rc::weak_count(&rc)` | число слабых ссылок |
| `Weak::new()` | пустая слабая ссылка: «объекта нет» |
| `Rc::strong_count(&rc)` | проверка, кто держит значение |

> **Запомните.** `Weak<T>` — ссылка без владения. Она не удерживает значение и потому не создаёт циклов. Владение в дереве идёт вниз, через `Rc`; путь наверх — через `Weak`.

## Примеры

### Пример 1. Наблюдатели, которые ничего не держат

Список наблюдателей хранит слабые ссылки: исчез подписчик — и его просто нет в списке живых.

```rust
use std::rc::{Rc, Weak};

struct Logger {
    name: String,
}

fn notify(observers: &[Weak<Logger>], text: &str) {
    for observer in observers {
        if let Some(logger) = observer.upgrade() {
            println!("{}: {}", logger.name, text);
        }
    }
}

fn main() {
    let console = Rc::new(Logger {
        name: String::from("консоль"),
    });
    let file = Rc::new(Logger {
        name: String::from("файл"),
    });
    let observers = vec![Rc::downgrade(&console), Rc::downgrade(&file)];
    notify(&observers, "запуск");
    drop(file);
    notify(&observers, "продолжение");
}
```

```text
консоль: запуск
файл: запуск
консоль: продолжение
```

Файловый журнал уничтожен — и второй вызов его не нашёл. Список при этом менять не пришлось.

### Пример 2. Дерево и проверка на утечку

Полная связь «родитель — потомок» и способ убедиться, что утечки нет. Снаружи дерева оставляют слабую ссылку на корень: когда все сильные владельцы ушли, она должна «умереть» вместе с деревом.

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Item {
    name: String,
    parent: RefCell<Weak<Item>>,
    children: RefCell<Vec<Rc<Item>>>,
}

fn item(name: &str) -> Rc<Item> {
    Rc::new(Item {
        name: String::from(name),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

fn attach(parent: &Rc<Item>, child: &Rc<Item>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

fn build_tree() -> Weak<Item> {
    let root = item("корень");
    attach(&root, &item("ветка"));
    attach(&root, &item("лист"));
    Rc::downgrade(&root)
}

fn main() {
    let trace = build_tree();
    println!("дерево освобождено: {}", trace.upgrade().is_none());
}
```

```text
дерево освобождено: true
```

Внутри `build_tree` корень владел веткой и листом; ветка и лист держали корня лишь слабо. После выхода из функции сильных владельцев не осталось, и всё дерево уничтожилось. Будь связь на родителя сильной, корень удерживался бы собственными потомками — и `upgrade` вернул бы `Some`.

### Пример 3. Аудитория канала

Канал хранит подписчиков слабо: подписчик может уйти в любой момент, и канал об этом не спрашивает.

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Subscriber {
    name: String,
}

struct Channel {
    subscribers: RefCell<Vec<Weak<Subscriber>>>,
}

impl Channel {
    fn new() -> Self {
        Channel {
            subscribers: RefCell::new(Vec::new()),
        }
    }

    fn subscribe(&self, subscriber: &Rc<Subscriber>) {
        self.subscribers.borrow_mut().push(Rc::downgrade(subscriber));
    }

    fn audience(&self) -> Vec<String> {
        self.subscribers
            .borrow()
            .iter()
            .filter_map(|weak| weak.upgrade())
            .map(|subscriber| subscriber.name.clone())
            .collect()
    }
}

fn main() {
    let channel = Channel::new();
    let anna = Rc::new(Subscriber {
        name: String::from("Анна"),
    });
    let boris = Rc::new(Subscriber {
        name: String::from("Борис"),
    });
    channel.subscribe(&anna);
    channel.subscribe(&boris);
    println!("{:?}", channel.audience());
    drop(boris);
    println!("{:?}", channel.audience());
}
```

```text
["Анна", "Борис"]
["Анна"]
```

`filter_map` с `upgrade` — типичная связка: слабые ссылки, чьи значения уже уничтожены, молча выпадают из потока (уроки 6.4 и 6.5).

## Практика

Задачи этого урока — в `m07-smart-pointers/practice/src/lesson_05.rs`. Проверка — из папки `m07-smart-pointers/practice`: `cargo test lesson_05`.

### Задача 1. Наблюдатель

В файле объявлена структура `Settings`. Напишите `make_observer`, которая создаёт слабую ссылку на настройки, и `is_alive`, которая проверяет, живы ли ещё настройки. Ожидаемый результат: пока сильный владелец существует — `true`; после его удаления — `false`; сильный счётчик при этом не меняется.

Подсказка: `Rc::downgrade(settings)` и `observer.upgrade().is_some()`.

### Задача 2. Текст значения

Напишите `alive_text`, которая получает слабую ссылку на строку и возвращает текст этой строки, а если строка уже уничтожена — текст «значение уничтожено». Ожидаемый результат: пока `Rc<String>` жив — его текст; после удаления — сообщение.

Подсказка: разберите `upgrade()` в `match`.

### Задача 3. Родитель узла

В файле объявлена структура `TreeNode` с полем `parent: RefCell<Weak<TreeNode>>`. Напишите `set_parent`, которая запоминает родителя узла слабой ссылкой, и `parent_name`, которая возвращает имя родителя. Ожидаемый результат: после `set_parent` имя родителя — «корень», а сильный счётчик родителя не вырос; после уничтожения родителя `parent_name` даёт `None`.

Подсказка: `*child.parent.borrow_mut() = Rc::downgrade(parent);`, а чтение — `child.parent.borrow().upgrade()`.

### Задача 4. Живые журналы

В файле объявлена структура `Logger`. Напишите `alive_names`, которая получает список слабых ссылок на журналы и возвращает имена тех, что ещё живы, — в порядке списка. Ожидаемый результат: из двух журналов после уничтожения первого остаётся имя второго.

Подсказка: `iter()`, затем `filter_map` с `upgrade` и `collect` — как в примере 3.

### Задача 5 со звёздочкой. Полная связь

В файле объявлена структура `Item` с полями `parent` и `children`. Напишите `attach`, которая подключает потомка к родителю в обе стороны: слабая ссылка на родителя и сильная на потомка. Напишите `child_names` — имена потомков — и `item_parent_name` — имя родителя. Ожидаемый результат: после подключения у корня один сильный владелец, у потомка — два; после уничтожения корня у потомка остаётся один владелец, а имени родителя больше нет.

Подсказка: обе записи в `attach` — отдельными операторами; в `item_parent_name` не забудьте `upgrade`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что такое `Weak<T>`?

а) копия значения без владельца  
б) ещё один сильный владелец  
в) ссылка на значение внутри `Rc`, которая им не владеет и не мешает ему уничтожиться  
г) типаж для слабых ссылок

**2.** Как создать слабую ссылку?

а) `Rc::clone(&value)`  
б) `Rc::downgrade(&value)`  
в) `Weak::new(&value)`  
г) `value.weak()`

**3.** Что возвращает `weak.upgrade()`, если значение уже уничтожено?

а) паника  
б) значение по умолчанию  
в) пустой `Rc`  
г) `None`

**4.** Как разорвать цикл «родитель — потомок»?

а) потомок держит родителя через `Weak`, а родитель потомка — через `Rc`  
б) оба держат друг друга через `Rc`  
в) оба держат друг друга через `Weak`  
г) цикл разорвать нельзя

**5.** Что напечатает этот код?

```rust,ignore
let value = Rc::new(1);
let weak = Rc::downgrade(&value);
drop(value);
println!("{}", weak.upgrade().is_some());
```

а) `true`  
б) паника: значение уничтожено  
в) `false`  
г) ничего

**6.** Что происходит со счётчиками при `Rc::downgrade(&value)`?

а) сильный + 1, слабый + 1  
б) слабый + 1, сильный не меняется  
в) сильный − 1  
г) ничего

**7.** Когда `upgrade()` возвращает `Some`?

а) пока у значения есть хоть один сильный владелец  
б) только сразу после `downgrade`  
в) всегда  
г) только если значение `Copy`

**8.** Что означает `Weak::new()`?

а) ссылку на только что созданное значение  
б) ссылку на нулевой указатель с паникой при чтении  
в) ссылку на первый элемент `Vec`  
г) пустую слабую ссылку: `upgrade` всегда даёт `None`

**9.** Кто в дереве держит сильную ссылку?

а) потомок на родителя  
б) оба направления  
в) родитель на потомка  
г) никто

**10.** Что происходит со слабыми ссылками после уничтожения значения?

а) они удаляются автоматически из всех списков  
б) они остаются, но `upgrade` даёт `None`  
в) они превращаются в сильные  
г) программа паникует при обращении

## Итоги

### Шпаргалка

| Конструкция | Что делает |
|---|---|
| `Rc::downgrade(&owner)` | слабая ссылка на значение в `Rc` |
| `weak.upgrade()` | `Option<Rc<T>>`: `Some`, пока значение живо |
| `Rc::weak_count(&owner)` | число слабых ссылок |
| `Weak::new()` | пустая слабая ссылка — «объекта нет» |
| `*item.parent.borrow_mut() = Rc::downgrade(parent);` | путь наверх без владения |
| `filter_map(\|weak\| weak.upgrade())` | пропустить уничтоженные значения |

### Что вы теперь умеете

- [ ] объяснять разницу между сильной и слабой ссылкой;
- [ ] создавать слабые ссылки и добираться до значений через `upgrade`;
- [ ] разрывать циклы из `Rc`;
- [ ] строить связь «родитель — потомок» без утечек;
- [ ] проверять счётчиками, кто кого держит;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| `Weak<T>` и разрыв циклов — в книге | [Книга, гл. 15.6](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html) ([перевод](https://doc.rust-lang.ru/book/ch15-06-reference-cycles.html)) |
| Стандартная библиотека | [std: `Weak`](https://doc.rust-lang.org/std/rc/struct.Weak.html) · [`Rc`](https://doc.rust-lang.org/std/rc/struct.Rc.html) · [модуль `std::rc`](https://doc.rust-lang.org/std/rc/index.html) |
| Наблюдение за уничтожением | [std: `Drop`](https://doc.rust-lang.org/std/ops/trait.Drop.html) · [Справочник: деструкторы](https://doc.rust-lang.org/reference/destructors.html) |
| Краткие примеры | [Rust by Example: `Rc` и `Weak`](https://doc.rust-lang.org/rust-by-example/std/rc.html) |

---

<details>
<summary>Ответы на тест</summary>

**1.** в) — слабая ссылка знает, где значение, но не считает себя его владельцем.

**2.** б) — `Rc::downgrade` создаёт `Weak` из `Rc`; сильный счётчик при этом не растёт.

**3.** г) — `upgrade` возвращает `Option`: `None` означает, что значение уже уничтожено.

**4.** а) — владение идёт вниз, через `Rc`; путь наверх — через `Weak`. Тогда цикла нет.

**5.** в) — единственный сильный владелец ушёл, значение уничтожено, и `upgrade` даёт `None`.

**6.** б) — `downgrade` увеличивает только слабый счётчик.

**7.** а) — значение живёт, пока жив хоть один сильный владелец; слабые ссылки его не удерживают.

**8.** г) — пустая ссылка используется для «родителя нет».

**9.** в) — родитель владеет потомками; потомок лишь знает дорогу к родителю.

**10.** б) — слабые ссылки никуда не исчезают, но работать с ними нельзя: `upgrade` возвращает `None`.
</details>
