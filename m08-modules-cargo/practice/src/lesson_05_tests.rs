//! Тесты к задачам урока 8.5.

use super::*;

fn names(texts: &[&str]) -> Vec<String> {
    let mut result = Vec::new();
    for text in texts {
        result.push(String::from(*text));
    }
    result
}

fn sample() -> Workspace {
    Workspace {
        crates: names(&["cli", "core", "storage", "text"]),
        uses: vec![vec![1], vec![2, 3], vec![3], vec![]],
    }
}

fn cyclic() -> Workspace {
    Workspace {
        crates: names(&["a", "b", "c"]),
        uses: vec![vec![1], vec![2], vec![0]],
    }
}

#[test]
fn dependency_count_is_found_by_name() {
    assert_eq!(dependency_count(&sample(), "core"), Some(2));
    assert_eq!(dependency_count(&sample(), "text"), Some(0));
    assert_eq!(dependency_count(&sample(), "no-such"), None);
}

#[test]
fn dependents_list_direct_users() {
    assert_eq!(dependents(&sample(), "text"), ["core", "storage"]);
    assert_eq!(dependents(&sample(), "cli"), Vec::<&str>::new());
    assert_eq!(dependents(&sample(), "no-such"), Vec::<&str>::new());
}

#[test]
fn reaches_walks_the_graph() {
    let space = sample();
    assert!(reaches(&space, 0, 1));
    assert!(reaches(&space, 0, 3));
    assert!(reaches(&space, 2, 3));
    assert!(!reaches(&space, 3, 0));
    assert!(!reaches(&space, 0, 0));
}

#[test]
fn uses_crate_checks_names() {
    let space = sample();
    assert!(uses_crate(&space, "cli", "text"));
    assert!(uses_crate(&space, "text", "text"));
    assert!(!uses_crate(&space, "text", "cli"));
    assert!(!uses_crate(&space, "cli", "no-such"));
}

#[test]
fn cycles_are_detected() {
    assert!(!has_cycle(&sample()));
    assert!(has_cycle(&cyclic()));
}
