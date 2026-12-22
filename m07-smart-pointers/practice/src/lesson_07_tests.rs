//! Тесты к задачам урока 7.7.

use super::*;

fn sample_company() -> Company {
    let mut company = Company::new();
    let root = company.add("Компания", None);
    let office = company.add("Офис", Some(root));
    company.add("Отдел разработки", Some(office));
    company.add("Бухгалтерия", Some(office));
    company
}

fn sample_graph() -> Graph {
    let mut graph = Graph::new();
    for _ in 0..5 {
        graph.add_node();
    }
    graph.connect(0, 1);
    graph.connect(1, 2);
    graph.connect(3, 4);
    graph
}

fn sample_tree() -> Rc<Item> {
    let root = item("корень");
    let branch = item("ветка");
    attach(&root, &item("лист"));
    attach(&root, &branch);
    attach(&branch, &item("почка"));
    root
}

#[test]
fn depth_counts_steps_to_the_top() {
    let company = sample_company();
    assert_eq!(company.depth(0), 0);
    assert_eq!(company.depth(1), 1);
    assert_eq!(company.depth(2), 2);
}

#[test]
fn children_of_lists_direct_children_in_order() {
    let company = sample_company();
    assert_eq!(company.children_of(0), vec![1]);
    assert_eq!(company.children_of(1), vec![2, 3]);
    assert_eq!(company.children_of(2), Vec::<usize>::new());
}

#[test]
fn graph_degree_and_adjacency() {
    let graph = sample_graph();
    assert_eq!(graph.degree(1), 2);
    assert_eq!(graph.degree(0), 1);
    assert!(graph.are_adjacent(0, 1));
    assert!(graph.are_adjacent(1, 0));
    assert!(!graph.are_adjacent(0, 2));
}

#[test]
fn reachable_count_walks_connected_nodes() {
    let graph = sample_graph();
    assert_eq!(reachable_count(&graph, 0), 3);
    assert_eq!(reachable_count(&graph, 3), 2);
    assert_eq!(reachable_count(&graph, 4), 2);
}

#[test]
fn render_tree_indents_by_level() {
    let expected = "корень\n  лист\n  ветка\n    почка\n";
    assert_eq!(render_tree(&sample_tree(), 0), expected);
}

#[test]
fn subtree_size_counts_the_whole_branch() {
    let company = sample_company();
    assert_eq!(company.subtree_size(0), 4);
    assert_eq!(company.subtree_size(1), 3);
    assert_eq!(company.subtree_size(3), 1);
}
