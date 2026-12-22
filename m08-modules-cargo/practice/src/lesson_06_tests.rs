//! Тесты к задачам урока 8.6.

use super::*;

/// Здоровый крейт: с ним всё в порядке.
fn good(name: &str) -> CrateInfo {
    CrateInfo {
        name: String::from(name),
        downloads: 10_000,
        days_since_release: 30,
        open_issues: 5,
        closed_issues: 120,
        has_docs: true,
        has_repo: true,
        dependencies: 3,
    }
}

#[test]
fn mature_crate_has_docs_repo_and_fresh_release() {
    assert!(is_mature(&good("alpha")));
    let silent = CrateInfo {
        downloads: 50,
        ..good("alpha")
    };
    assert!(!is_mature(&silent));
    let stale = CrateInfo {
        days_since_release: 400,
        ..good("alpha")
    };
    assert!(!is_mature(&stale));
}

#[test]
fn open_share_is_a_fraction_of_all_issues() {
    let info = good("alpha");
    let share = open_share(&info).expect("вопросы есть");
    assert!((share - 5.0 / 125.0).abs() < 0.001);
    let no_issues = CrateInfo {
        open_issues: 0,
        closed_issues: 0,
        ..info
    };
    assert_eq!(open_share(&no_issues), None);
}

#[test]
fn risk_flags_list_what_is_wrong() {
    assert_eq!(risk_flags(&good("alpha")), Vec::<&str>::new());
    let stale = CrateInfo {
        days_since_release: 800,
        has_docs: false,
        ..good("beta")
    };
    assert_eq!(
        risk_flags(&stale),
        ["нет документации", "давно не обновлялся"]
    );
}

#[test]
fn verdict_counts_the_flags() {
    assert_eq!(verdict(&good("alpha")), "подходит");
    let stale = CrateInfo {
        days_since_release: 800,
        has_docs: false,
        ..good("beta")
    };
    assert_eq!(verdict(&stale), "с осторожностью");
    let bad = CrateInfo {
        has_docs: false,
        has_repo: false,
        dependencies: 40,
        ..good("gamma")
    };
    assert_eq!(verdict(&bad), "ищите другой");
}

#[test]
fn pick_returns_the_crate_with_fewest_flags() {
    let best = good("alpha");
    let stale = CrateInfo {
        days_since_release: 800,
        ..good("beta")
    };
    let bad = CrateInfo {
        has_docs: false,
        has_repo: false,
        ..good("gamma")
    };
    assert_eq!(pick(&[stale, bad, best]), Some("alpha"));
    assert_eq!(pick(&[]), None);
}
