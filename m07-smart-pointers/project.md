# Проект модуля 7. «Оргструктура»

**Модуль:** 7. Умные указатели · **Проект**  
**Предыдущий урок:** [7.7. Структуры данных](07-data-structures.md) · **Дальше:** [Экзамен по модулю 7](exam.md)

## Постановка

Оргструктура — дерево подразделений компании. Программа строит образец компании, печатает дерево с отступами, показывает цепочку руководства и суммарный штат, а затем меняет структуру: добавляет отдел и переносит подразделение под другого родителя.

Проект собирает вместе всё пройденное в модуле:

- разделяемое владение через `Rc<T>` (урок 7.3);
- внутренняя изменяемость через `RefCell<T>` (урок 7.4);
- слабая ссылка `Weak<T>` на родителя — без циклов и утечек (урок 7.5);
- обходы и изменения дерева (урок 7.7);
- ошибки-перечисления с `Display` из Модуля 5.

Главная идея проекта: **узел дерева — в общем владении.** Родитель держит детей в `Rc`, ребёнок помнит родителя через `Weak`, а списки детей меняются через `RefCell`. Добавлять и переносить подразделения можно, не трогая остальные узлы, — и без единой аннотации времени жизни.

## Что понадобится

Уроки 7.1–7.7 и проект Модуля 5. Незнакомых приёма два, и оба объяснены там, где появляются: метод `retain` у `Vec` и порядок «сначала `upgrade`, потом изменение» в `detach`.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте проект у себя на компьютере и повторяйте каждый шаг. Готовая реализация лежит в папке `project/`: сначала пройдите проект сами, а готовый код используйте для сверки.

## Этап 1. Создание проекта

```console
$ cd C:\projects
$ cargo new org_structure
$ cd org_structure
```

Внешних библиотек не нужно. В начале файла — импорты всех этапов:

```rust,ignore
use std::cell::RefCell;
use std::fmt;
use std::rc::{Rc, Weak};
```

## Этап 2. Узел дерева и ошибка

Узел — структура `Department`. Кроме названия и штата в ней два служебных поля, и оба знакомы по урокам 7.4 и 7.5:

- `parent` — слабая ссылка. Сильная ссылка на родителя вместе с сильной ссылкой родителя на ребёнка образовала бы цикл, и память не освободилась бы никогда;
- `children` — список детей в `RefCell`: списки меняются уже после того, как узлы попали в общее владение.

Конструктор `department` создаёт узел без родителя и без детей. Ошибка изменения — перечисление `OrgError` с тремя вариантами; текст сообщения даёт `Display`.

```rust,ignore
/// Подразделение: название, штат, слабая ссылка на родителя и дети.
struct Department {
    name: String,
    staff: u32,
    parent: RefCell<Weak<Department>>,
    children: RefCell<Vec<Rc<Department>>>,
}

/// Создаёт подразделение без родителя и без детей.
fn department(name: &str, staff: u32) -> Rc<Department> {
    Rc::new(Department {
        name: String::from(name),
        staff,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

/// Ошибка изменения структуры.
#[derive(Debug)]
enum OrgError {
    NotFound(String),
    Duplicate(String),
    InsideItself(String),
}

impl fmt::Display for OrgError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            OrgError::NotFound(name) => format!("подразделение не найдено: {name}"),
            OrgError::Duplicate(name) => format!("подразделение уже есть: {name}"),
            OrgError::InsideItself(name) => {
                format!("нельзя перенести подразделение внутрь себя: {name}")
            }
        };
        write!(f, "{message}")
    }
}
```

## Этап 3. Связи: подключить и отключить

`attach` ставит обе связи: слабую ссылку ребёнка на родителя и запись ребёнка в списке родителя. `detach` снимает их.

```rust,ignore
/// Подключает потомка к родителю.
fn attach(parent: &Rc<Department>, child: &Rc<Department>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

/// Отключает подразделение от родителя.
fn detach(child: &Rc<Department>) {
    let parent = child.parent.borrow().upgrade();
    if let Some(parent) = parent {
        parent.children.borrow_mut().retain(|sibling| !Rc::ptr_eq(sibling, child));
    }
    *child.parent.borrow_mut() = Weak::new();
}
```

Три места в `detach` требуют пояснений.

1. `retain` проходит по вектору и выбрасывает элементы, для которых замыкание вернуло `false`. Здесь остаются все дети родителя, кроме отключаемого.
2. `Rc::ptr_eq` сравнивает адреса, а не названия: название может повториться, а узел с тем же адресом — только один (урок 7.3).
3. Результат `upgrade` сначала сохраняется в переменную и лишь потом открывается `if let`. Это не стиль, а необходимость. В записи `if let Some(parent) = child.parent.borrow().upgrade() { … }` заимствование `borrow()` живёт до конца блока, и тогда запись `*child.parent.borrow_mut() = Weak::new();` внутри блока привела бы к панике (урок 7.4). Отдельный `let` освобождает заимствование сразу: к моменту `if let` в ячейке заимствований нет.

## Этап 4. Обходы: поиск, проверка цикла, печать, цепочка, штат

Пять функций только читают дерево. Первая и последняя обходят его рекурсивно, остальные идут по ссылкам.

```rust,ignore
/// Ищет подразделение по названию — вглубь от данного узла.
fn find(from: &Rc<Department>, name: &str) -> Option<Rc<Department>> {
    if from.name == name {
        return Some(Rc::clone(from));
    }
    for child in from.children.borrow().iter() {
        if let Some(found) = find(child, name) {
            return Some(found);
        }
    }
    None
}

/// Находится ли `needle` в поддереве `node`, включая сам узел.
fn is_inside(node: &Rc<Department>, needle: &Rc<Department>) -> bool {
    if Rc::ptr_eq(node, needle) {
        return true;
    }
    for child in node.children.borrow().iter() {
        if is_inside(child, needle) {
            return true;
        }
    }
    false
}

/// Дерево в виде текста: два пробела на уровень, штат в скобках.
fn render(node: &Rc<Department>, indent: usize) -> String {
    let mut text = format!("{}{} ({})\n", "  ".repeat(indent), node.name, node.staff);
    for child in node.children.borrow().iter() {
        text.push_str(&render(child, indent + 1));
    }
    text
}

/// Цепочка от подразделения до корня.
fn chain(node: &Rc<Department>) -> Vec<String> {
    let mut names = Vec::new();
    let mut current = Some(Rc::clone(node));
    while let Some(unit) = current {
        names.push(unit.name.clone());
        current = unit.parent.borrow().upgrade();
    }
    names
}

/// Штат подразделения вместе со всеми потомками.
fn total_staff(node: &Rc<Department>) -> u32 {
    let mut total = node.staff;
    for child in node.children.borrow().iter() {
        total += total_staff(child);
    }
    total
}
```

- `find` ищет по названию вглубь: сначала сам узел, затем каждый ребёнок вместе с его поддеревом. Нашедший вызов сразу возвращает сильную ссылку — `Rc::clone`, потому что узел нужен и после того, как обход закончится.
- `is_inside` отвечает на вопрос «лежит ли узел в поддереве», включая вершину поддерева. Функция понадобится при переносе.
- `render` печатает поддерево отступами — приём из урока 7.7.
- `chain` поднимается по родителям до корня: `upgrade` возвращает `None` у корня, и цикл заканчивается. Заимствование `borrow()` здесь живёт ровно один оператор — как в `detach`.
- `total_staff` складывает штат узла и всех потомков.

Во всех рекурсивных функциях заимствование `children.borrow()` держится весь цикл. Это законно: рекурсия читает `children` других узлов.

## Этап 5. Изменения: добавить и перенести

Обе функции возвращают `Result`: прежде чем что-то менять, они проверяют условия.

```rust,ignore
/// Добавляет подразделение под родителем с заданным названием.
fn add_under(
    root: &Rc<Department>,
    parent_name: &str,
    name: &str,
    staff: u32,
) -> Result<Rc<Department>, OrgError> {
    if find(root, name).is_some() {
        return Err(OrgError::Duplicate(String::from(name)));
    }
    let parent = find(root, parent_name).ok_or(OrgError::NotFound(String::from(parent_name)))?;
    let child = department(name, staff);
    attach(&parent, &child);
    Ok(child)
}

/// Переносит подразделение под нового родителя.
fn move_under(root: &Rc<Department>, name: &str, new_parent_name: &str) -> Result<(), OrgError> {
    let unit = find(root, name).ok_or(OrgError::NotFound(String::from(name)))?;
    let new_parent = find(root, new_parent_name)
        .ok_or(OrgError::NotFound(String::from(new_parent_name)))?;
    if is_inside(&unit, &new_parent) {
        return Err(OrgError::InsideItself(String::from(name)));
    }
    detach(&unit);
    attach(&new_parent, &unit);
    Ok(())
}
```

- `add_under` сначала отвергает повторное название, затем ищет родителя. `ok_or` превращает `None` в ошибку — приём из проекта Модуля 6. Функция возвращает сильную ссылку на новый узел.
- `move_under` делает три проверки: подразделение существует, новый родитель существует, новый родитель не лежит внутри переносимого подразделения. Последняя проверка защищает от цикла: офис нельзя перенести внутрь своего же отдела. И только после всех проверок — `detach` и `attach`.

Порядок важен: проверки идут до первого изменения, поэтому отклонённый перенос оставляет дерево нетронутым.

## Этап 6. Главная функция

Программа строит компанию, печатает дерево, выполняет четыре изменения — два успешных и два ошибочных — и печатает результат.

```rust,ignore
fn main() {
    let root = department("Компания", 5);
    let office = department("Офис", 2);
    let development = department("Разработка", 12);
    let sales = department("Продажи", 8);
    attach(&root, &office);
    attach(&office, &development);
    attach(&office, &sales);

    println!("До изменений:");
    print!("{}", render(&root, 0));

    add_under(&root, "Разработка", "Платформа", 6).expect("родитель найден");
    if let Err(error) = add_under(&root, "Продажи", "Продажи", 1) {
        println!("Ошибка: {error}");
    }

    move_under(&root, "Продажи", "Компания").expect("родители найдены");
    if let Err(error) = move_under(&root, "Офис", "Платформа") {
        println!("Ошибка: {error}");
    }

    println!("После изменений:");
    print!("{}", render(&root, 0));
    let platform = find(&root, "Платформа").expect("подразделение добавлено");
    println!("Цепочка для «Платформа»: {}", chain(&platform).join(" → "));
    println!("Штат компании: {}", total_staff(&root));
}
```

Ошибочные изменения не прерывают программу: `if let Err(error)` печатает сообщение и идёт дальше. Разберите вывод построчно:

```text
До изменений:
Компания (5)
  Офис (2)
    Разработка (12)
    Продажи (8)
Ошибка: подразделение уже есть: Продажи
Ошибка: нельзя перенести подразделение внутрь себя: Офис
После изменений:
Компания (5)
  Офис (2)
    Разработка (12)
      Платформа (6)
  Продажи (8)
Цепочка для «Платформа»: Платформа → Разработка → Офис → Компания
Штат компании: 33
```

«Платформа» пристроена под разработку, «Продажи» переехали прямо под компанию — и в дереве это единственные изменения. Отклонённые попытки ничего не сдвинули. Штат 33 — это 5 + 2 + 12 + 6 + 8.

## Этап 7. Программа целиком

Соберите всё в одном файле и сверьте с готовым кодом:

```rust,ignore
//! Оргструктура: дерево подразделений с обходами и изменениями.
//!
//! Программа строит образец компании, печатает дерево,
//! добавляет и переносит подразделения и печатает результат.

use std::cell::RefCell;
use std::fmt;
use std::rc::{Rc, Weak};

/// Подразделение: название, штат, слабая ссылка на родителя и дети.
struct Department {
    name: String,
    staff: u32,
    parent: RefCell<Weak<Department>>,
    children: RefCell<Vec<Rc<Department>>>,
}

/// Создаёт подразделение без родителя и без детей.
fn department(name: &str, staff: u32) -> Rc<Department> {
    Rc::new(Department {
        name: String::from(name),
        staff,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

/// Ошибка изменения структуры.
#[derive(Debug)]
enum OrgError {
    NotFound(String),
    Duplicate(String),
    InsideItself(String),
}

impl fmt::Display for OrgError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            OrgError::NotFound(name) => format!("подразделение не найдено: {name}"),
            OrgError::Duplicate(name) => format!("подразделение уже есть: {name}"),
            OrgError::InsideItself(name) => {
                format!("нельзя перенести подразделение внутрь себя: {name}")
            }
        };
        write!(f, "{message}")
    }
}

/// Подключает потомка к родителю.
fn attach(parent: &Rc<Department>, child: &Rc<Department>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

/// Отключает подразделение от родителя.
fn detach(child: &Rc<Department>) {
    let parent = child.parent.borrow().upgrade();
    if let Some(parent) = parent {
        parent.children.borrow_mut().retain(|sibling| !Rc::ptr_eq(sibling, child));
    }
    *child.parent.borrow_mut() = Weak::new();
}

/// Ищет подразделение по названию — вглубь от данного узла.
fn find(from: &Rc<Department>, name: &str) -> Option<Rc<Department>> {
    if from.name == name {
        return Some(Rc::clone(from));
    }
    for child in from.children.borrow().iter() {
        if let Some(found) = find(child, name) {
            return Some(found);
        }
    }
    None
}

/// Находится ли `needle` в поддереве `node`, включая сам узел.
fn is_inside(node: &Rc<Department>, needle: &Rc<Department>) -> bool {
    if Rc::ptr_eq(node, needle) {
        return true;
    }
    for child in node.children.borrow().iter() {
        if is_inside(child, needle) {
            return true;
        }
    }
    false
}

/// Дерево в виде текста: два пробела на уровень, штат в скобках.
fn render(node: &Rc<Department>, indent: usize) -> String {
    let mut text = format!("{}{} ({})\n", "  ".repeat(indent), node.name, node.staff);
    for child in node.children.borrow().iter() {
        text.push_str(&render(child, indent + 1));
    }
    text
}

/// Цепочка от подразделения до корня.
fn chain(node: &Rc<Department>) -> Vec<String> {
    let mut names = Vec::new();
    let mut current = Some(Rc::clone(node));
    while let Some(unit) = current {
        names.push(unit.name.clone());
        current = unit.parent.borrow().upgrade();
    }
    names
}

/// Штат подразделения вместе со всеми потомками.
fn total_staff(node: &Rc<Department>) -> u32 {
    let mut total = node.staff;
    for child in node.children.borrow().iter() {
        total += total_staff(child);
    }
    total
}

/// Добавляет подразделение под родителем с заданным названием.
fn add_under(
    root: &Rc<Department>,
    parent_name: &str,
    name: &str,
    staff: u32,
) -> Result<Rc<Department>, OrgError> {
    if find(root, name).is_some() {
        return Err(OrgError::Duplicate(String::from(name)));
    }
    let parent = find(root, parent_name).ok_or(OrgError::NotFound(String::from(parent_name)))?;
    let child = department(name, staff);
    attach(&parent, &child);
    Ok(child)
}

/// Переносит подразделение под нового родителя.
fn move_under(root: &Rc<Department>, name: &str, new_parent_name: &str) -> Result<(), OrgError> {
    let unit = find(root, name).ok_or(OrgError::NotFound(String::from(name)))?;
    let new_parent = find(root, new_parent_name)
        .ok_or(OrgError::NotFound(String::from(new_parent_name)))?;
    if is_inside(&unit, &new_parent) {
        return Err(OrgError::InsideItself(String::from(name)));
    }
    detach(&unit);
    attach(&new_parent, &unit);
    Ok(())
}

fn main() {
    let root = department("Компания", 5);
    let office = department("Офис", 2);
    let development = department("Разработка", 12);
    let sales = department("Продажи", 8);
    attach(&root, &office);
    attach(&office, &development);
    attach(&office, &sales);

    println!("До изменений:");
    print!("{}", render(&root, 0));

    add_under(&root, "Разработка", "Платформа", 6).expect("родитель найден");
    if let Err(error) = add_under(&root, "Продажи", "Продажи", 1) {
        println!("Ошибка: {error}");
    }

    move_under(&root, "Продажи", "Компания").expect("родители найдены");
    if let Err(error) = move_under(&root, "Офис", "Платформа") {
        println!("Ошибка: {error}");
    }

    println!("После изменений:");
    print!("{}", render(&root, 0));
    let platform = find(&root, "Платформа").expect("подразделение добавлено");
    println!("Цепочка для «Платформа»: {}", chain(&platform).join(" → "));
    println!("Штат компании: {}", total_staff(&root));
}
```

## Финальная проверка

Перед тем как считать проект законченным, выполните в папке проекта:

```console
$ cargo fmt
$ cargo clippy
$ cargo test
$ cargo run
```

Проект засчитан, если тесты проходят, замечаний нет, а вывод совпадает с приведённым на этапе 6. Проверьте руками, меняя аргументы в `main`:

- повторное название: добавьте «Продажи» под «Офис» ещё раз — сообщение и дерево без изменений;
- перенос внутрь себя: перенесите «Компания» под «Офис» — сообщение об ошибке;
- нет родителя: замените «Разработка» в первом `add_under` на «Бухгалтерия» — паника с сообщением `родитель найден: NotFound("Бухгалтерия")`: `expect` печатает ошибку через `Debug`, а не через `Display`; чтобы напечатать текст сообщения, обработайте `Result` через `if let Err`, как в следующей строке;
- цепочка корня: напечатайте `chain(&root)` — только «Компания»;
- нет утечек: напечатайте `Rc::strong_count(&sales)` до и после переноса — оба раза 2: переменная `sales` и список родителя.

## Справочная реализация

Готовый проект — в папке `project/`. Написаны семь тестов: поиск по названию, цепочка до корня, печать с отступами, суммарный штат, добавление с отказами, перенос с проверкой связей, запрет переносить ветку внутрь себя. Прочитайте их: тесты описывают правила, о которых шла речь на этапах.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Умные указатели — в книге | [Книга, гл. 15](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) ([перевод](https://doc.rust-lang.ru/book/ch15-00-smart-pointers.html)) |
| `Rc<T>` и `Weak<T>` | [Книга, гл. 15.4](https://doc.rust-lang.org/book/ch15-04-rc.html) ([перевод](https://doc.rust-lang.ru/book/ch15-04-rc.html)) · [гл. 15.6](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html) ([перевод](https://doc.rust-lang.ru/book/ch15-06-reference-cycles.html)) |
| `RefCell<T>` | [Книга, гл. 15.5](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html) ([перевод](https://doc.rust-lang.ru/book/ch15-05-interior-mutability.html)) |
| Типы проекта | [std: `Rc`](https://doc.rust-lang.org/std/rc/struct.Rc.html) · [`Weak`](https://doc.rust-lang.org/std/rc/struct.Weak.html) · [`RefCell`](https://doc.rust-lang.org/std/cell/struct.RefCell.html) |
| `Vec` и `Display` | [std: `Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html) · [`Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html) |

## Задания для самостоятельного расширения

1. **Удаление подразделения.** Напишите `remove(root, name) -> Result<(), OrgError>`: узел отключается от родителя. Решите, что делать с его детьми: вернуть ошибку или переподчинить их вышестоящему подразделению.
2. **Крупные подразделения.** Напишите `big_departments(root, min) -> Vec<String>` — названия отделов со штатом не меньше `min`, в порядке обхода.
3. **Самая длинная цепочка.** Найдите глубину дерева и название самого глубокого подразделения.
4. **Всё на индексах.** Перепишите проект на `Vec` и `parent: Option<usize>` (урок 7.7). Сравните: где код стал проще, а где — длиннее.
5. **Проверка утечек.** Добавьте тест: сохраните слабые ссылки на все узлы, удалите корень и остальные сильные ссылки и убедитесь, что каждая `upgrade` возвращает `None`.
