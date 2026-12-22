//! Тесты к задачам урока 7.3.

use super::*;

#[test]
fn make_settings_builds_expected_settings() {
    let settings = make_settings();
    assert_eq!(settings.host, "example.com");
    assert_eq!(settings.port, 8080);
}

#[test]
fn same_settings_tells_shared_from_equal() {
    let settings = make_settings();
    assert!(same_settings(&settings, &Rc::clone(&settings)));
    assert!(!same_settings(&settings, &make_settings()));
}

#[test]
fn share_adds_owner_of_same_settings() {
    let server = Server {
        settings: make_settings(),
    };
    let shared = share(&server);
    assert!(Rc::ptr_eq(&shared, &server.settings));
    assert_eq!(Rc::strong_count(&server.settings), 2);
}

#[test]
fn counts_reads_counter_inside_and_after_block() {
    assert_eq!(counts(), (2, 1));
}

#[test]
fn describe_mentions_address_and_owners() {
    let settings = make_settings();
    assert_eq!(describe(&settings), "example.com:8080, владельцев: 1");
    let _second = Rc::clone(&settings);
    assert_eq!(describe(&settings), "example.com:8080, владельцев: 2");
}

#[test]
fn total_counts_shared_subtree_each_time_it_is_used() {
    let leaf = Rc::new(Tree::Leaf(10));
    let subtree = Rc::new(Tree::Node(vec![Rc::clone(&leaf), Rc::clone(&leaf)]));
    let root = Tree::Node(vec![
        Rc::clone(&subtree),
        Rc::clone(&subtree),
        Rc::new(Tree::Leaf(5)),
    ]);
    assert_eq!(total(&root), 45);
    assert_eq!(total(&Tree::Leaf(7)), 7);
    assert_eq!(Rc::strong_count(&subtree), 3);
}
