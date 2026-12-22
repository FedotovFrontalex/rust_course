//! Тесты к задачам урока 7.5.

use super::*;

fn item(name: &str) -> Rc<Item> {
    Rc::new(Item {
        name: String::from(name),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

#[test]
fn observer_is_alive_while_strong_owner_exists() {
    let settings = Rc::new(Settings {
        host: String::from("example.com"),
    });
    let observer = make_observer(&settings);
    assert_eq!(Rc::strong_count(&settings), 1);
    assert_eq!(Rc::weak_count(&settings), 1);
    assert!(is_alive(&observer));
    drop(settings);
    assert!(!is_alive(&observer));
}

#[test]
fn alive_text_reports_value_and_its_absence() {
    let value = Rc::new(String::from("кот"));
    let observer = Rc::downgrade(&value);
    assert_eq!(alive_text(&observer), "кот");
    drop(value);
    assert_eq!(alive_text(&observer), "значение уничтожено");
}

#[test]
fn tree_node_finds_parent_without_owning_it() {
    let root = Rc::new(TreeNode {
        name: String::from("корень"),
        parent: RefCell::new(Weak::new()),
    });
    let child = Rc::new(TreeNode {
        name: String::from("ветка"),
        parent: RefCell::new(Weak::new()),
    });
    set_parent(&child, &root);
    assert_eq!(parent_name(&child), Some(String::from("корень")));
    assert_eq!(Rc::strong_count(&root), 1);
    drop(root);
    assert_eq!(parent_name(&child), None);
}

#[test]
fn alive_names_skips_destroyed_loggers() {
    let first = Rc::new(Logger {
        name: String::from("первый"),
    });
    let second = Rc::new(Logger {
        name: String::from("второй"),
    });
    let observers = vec![Rc::downgrade(&first), Rc::downgrade(&second)];
    drop(first);
    assert_eq!(alive_names(&observers), vec![String::from("второй")]);
    assert_eq!(alive_names(&[]).len(), 0);
}

#[test]
fn item_links_children_and_parents_without_a_cycle() {
    let root = item("корень");
    let child = item("ветка");
    attach(&root, &child);
    assert_eq!(child_names(&root), vec![String::from("ветка")]);
    assert_eq!(item_parent_name(&child), Some(String::from("корень")));
    assert_eq!(Rc::strong_count(&root), 1);
    assert_eq!(Rc::strong_count(&child), 2);
    drop(root);
    assert_eq!(item_parent_name(&child), None);
    assert_eq!(Rc::strong_count(&child), 1);
}
