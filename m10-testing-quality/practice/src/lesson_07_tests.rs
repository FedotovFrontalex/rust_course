//! Тесты к задачам урока 10.7: помощники применяются так, как они будут
//! применяться в настоящих тестах.

use super::*;

#[test]
fn config_text_lists_sections() {
    let text = config_text(2, 8080);

    assert_eq!(text, "[section0]\nport = 8080\n[section1]\nport = 8080\n");
    assert_eq!(config_text(0, 80), "");
}

#[test]
fn temp_file_is_readable_and_temporary() {
    let (dir, path) = temp_file("заметка.txt", "привет").expect("файл создан");
    assert_eq!(
        std::fs::read_to_string(&path).expect("файл читается"),
        "привет"
    );
    assert!(path.starts_with(dir.path()));

    let leftover = path.clone();
    drop((dir, path));

    assert!(!leftover.exists());
}

#[test]
fn shared_dictionary_is_built_once() {
    assert!(shared_dictionary().contains("кот"));
    assert_eq!(shared_dictionary().len(), 3);
    assert!(std::ptr::eq(shared_dictionary(), shared_dictionary()));
}

#[test]
fn restore_guard_brings_the_old_value_back() {
    let counter = Cell::new(10);
    {
        let _restore = Restore::new(&counter);
        counter.set(99);
        assert_eq!(counter.get(), 99);
    }
    assert_eq!(counter.get(), 10);
}

#[test]
fn starred_workspace_holds_files() {
    let files = [("a.txt", "первый"), ("b.txt", "второй")];
    let workspace = Workspace::new(&files).expect("папка создана");

    assert_eq!(workspace.read("a.txt").expect("файл читается"), "первый");
    assert_eq!(workspace.read("b.txt").expect("файл читается"), "второй");
    assert!(workspace.path("a.txt").starts_with(workspace.path("")));
    assert!(!workspace.path("c.txt").exists());
}

#[test]
#[ignore = "учебный пример: проверка намеренно неверна, чтобы показать атрибут ignore"]
fn shows_how_ignored_tests_work() {
    assert_eq!(config_text(1, 80).lines().count(), 100);
}
