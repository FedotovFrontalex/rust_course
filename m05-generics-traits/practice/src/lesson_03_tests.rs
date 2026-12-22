//! Тесты к задачам урока 5.3.

use super::*;
use std::collections::HashMap;

#[test]
fn display_prints_point() {
    let point = Point { x: 3, y: 4 };
    assert_eq!(point.to_string(), "(3, 4)");
}

#[test]
fn default_config_has_local_settings() {
    let config = Config::default();
    assert_eq!(config.host, "localhost");
    assert_eq!(config.port, 8080);
}

#[test]
fn default_config_works_with_update_syntax() {
    let custom = Config {
        port: 9000,
        ..Config::default()
    };
    assert_eq!(custom.host, "localhost");
    assert_eq!(custom.port, 9000);
}

#[test]
fn login_ignores_case() {
    let first = Login {
        value: String::from("Anna"),
    };
    let second = Login {
        value: String::from("ANNA"),
    };
    let third = Login {
        value: String::from("Boris"),
    };
    assert_eq!(first, second);
    assert_ne!(first, third);
}

#[test]
fn version_orders_by_numbers() {
    let older = Version {
        major: 1,
        minor: 2,
        patch: 3,
    };
    let newer = Version {
        major: 1,
        minor: 10,
        patch: 0,
    };
    assert!(older < newer);
    let mut versions = [
        Version {
            major: 1,
            minor: 10,
            patch: 0,
        },
        Version {
            major: 2,
            minor: 0,
            patch: 0,
        },
        Version {
            major: 1,
            minor: 2,
            patch: 3,
        },
    ];
    versions.sort();
    assert_eq!(versions[0].major, 1);
    assert_eq!(versions[0].minor, 2);
    assert_eq!(versions[2].major, 2);
}

#[test]
fn login_works_as_hash_map_key() {
    let mut ages = HashMap::new();
    ages.insert(
        Login {
            value: String::from("Anna"),
        },
        20,
    );
    let query = Login {
        value: String::from("ANNA"),
    };
    assert_eq!(ages.get(&query), Some(&20));
}
