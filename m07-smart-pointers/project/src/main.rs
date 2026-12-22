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

#[cfg(test)]
mod tests {
    use super::*;

    /// Образец компании для тестов.
    fn sample_company() -> Rc<Department> {
        let root = department("Компания", 5);
        let office = department("Офис", 2);
        let development = department("Разработка", 12);
        let sales = department("Продажи", 8);
        attach(&root, &office);
        attach(&office, &development);
        attach(&office, &sales);
        root
    }

    #[test]
    fn department_is_found_by_name() {
        let root = sample_company();
        assert_eq!(find(&root, "Продажи").map(|unit| unit.staff), Some(8));
        assert!(find(&root, "Бухгалтерия").is_none());
    }

    #[test]
    fn chain_leads_to_the_root() {
        let root = sample_company();
        let sales = find(&root, "Продажи").expect("подразделение есть");
        assert_eq!(chain(&sales), ["Продажи", "Офис", "Компания"]);
        assert_eq!(chain(&root), ["Компания"]);
    }

    #[test]
    fn tree_is_rendered_with_indents() {
        let root = sample_company();
        let expected = "Компания (5)\n  Офис (2)\n    Разработка (12)\n    Продажи (8)\n";
        assert_eq!(render(&root, 0), expected);
    }

    #[test]
    fn staff_is_summed_over_the_branch() {
        let root = sample_company();
        let office = find(&root, "Офис").expect("подразделение есть");
        assert_eq!(total_staff(&root), 27);
        assert_eq!(total_staff(&office), 22);
    }

    #[test]
    fn departments_are_added_under_a_parent() {
        let root = sample_company();
        let platform = add_under(&root, "Разработка", "Платформа", 6).expect("родитель найден");
        assert_eq!(
            chain(&platform),
            ["Платформа", "Разработка", "Офис", "Компания"]
        );
        let error = add_under(&root, "Разработка", "Продажи", 1).err().expect("дубликат");
        assert!(matches!(error, OrgError::Duplicate(_)));
        let error = add_under(&root, "Бухгалтерия", "Отчёты", 1).err().expect("нет родителя");
        assert_eq!(error.to_string(), "подразделение не найдено: Бухгалтерия");
    }

    #[test]
    fn moving_keeps_parent_links_consistent() {
        let root = sample_company();
        move_under(&root, "Продажи", "Компания").expect("оба подразделения есть");
        let sales = find(&root, "Продажи").expect("подразделение есть");
        assert_eq!(chain(&sales), ["Продажи", "Компания"]);
        let office = find(&root, "Офис").expect("подразделение есть");
        assert_eq!(office.children.borrow().len(), 1);
        let error = move_under(&root, "Бухгалтерия", "Офис").unwrap_err();
        assert_eq!(error.to_string(), "подразделение не найдено: Бухгалтерия");
    }

    #[test]
    fn branch_cannot_move_inside_itself() {
        let root = sample_company();
        add_under(&root, "Разработка", "Платформа", 6).expect("родитель найден");
        let error = move_under(&root, "Офис", "Платформа").unwrap_err();
        assert!(matches!(error, OrgError::InsideItself(_)));
        let office = find(&root, "Офис").expect("подразделение есть");
        assert_eq!(office.children.borrow().len(), 1);
        assert_eq!(
            render(&office, 0),
            "Офис (2)\n    Разработка (12)\n      Платформа (6)\n"
        );
    }
}
