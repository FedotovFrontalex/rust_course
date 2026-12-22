//! Тесты к практическим задачам экзамена по модулю 7.

use super::*;

#[test]
fn buffer_lends_vector_methods() {
    let buffer = Buffer::new("запас", vec![2, 4, 6]);
    assert_eq!(buffer.len(), 3);
    assert_eq!(buffer[2], 6);
    let total: i32 = buffer.iter().sum();
    assert_eq!(total, 12);
    assert_eq!(buffer.label, "запас");
}

#[test]
fn empty_buffer_has_no_elements() {
    let buffer = Buffer::new("пусто", Vec::new());
    assert!(buffer.is_empty());
}

fn sample_tree() -> Tree {
    Tree::Branch(
        Box::new(Tree::Branch(Box::new(Tree::Leaf(1)), Box::new(Tree::Leaf(2)))),
        Box::new(Tree::Leaf(3)),
    )
}

#[test]
fn tree_total_sums_leaves() {
    assert_eq!(total(&sample_tree()), 6);
    assert_eq!(total(&Tree::Leaf(7)), 7);
}

#[test]
fn tree_depth_counts_levels() {
    assert_eq!(depth(&sample_tree()), 3);
    assert_eq!(depth(&Tree::Leaf(7)), 1);
    let flat = Tree::Branch(Box::new(Tree::Leaf(1)), Box::new(Tree::Leaf(2)));
    assert_eq!(depth(&flat), 2);
}

fn sample_nodes() -> (Rc<Node>, Rc<Node>, Rc<Node>) {
    let root = node("корень");
    let branch = node("ветка");
    let leaf = node("лист");
    attach(&root, &branch);
    attach(&branch, &leaf);
    (root, branch, leaf)
}

#[test]
fn node_parent_and_children_are_listed() {
    let (root, branch, leaf) = sample_nodes();
    assert_eq!(parent_name(&root), None);
    assert_eq!(parent_name(&branch), Some(String::from("корень")));
    assert_eq!(parent_name(&leaf), Some(String::from("ветка")));
    assert_eq!(child_names(&branch), ["лист"]);
    assert_eq!(child_names(&leaf), Vec::<String>::new());
}

#[test]
fn node_depth_counts_steps_to_the_root() {
    let (root, branch, leaf) = sample_nodes();
    assert_eq!(node_depth(&root), 0);
    assert_eq!(node_depth(&branch), 1);
    assert_eq!(node_depth(&leaf), 2);
}

#[test]
fn parent_link_does_not_keep_the_node_alive() {
    let (root, branch, leaf) = sample_nodes();
    let weak_parent = Rc::downgrade(&branch);
    drop(root);
    drop(branch);
    drop(leaf);
    assert!(weak_parent.upgrade().is_none());
}
