//! Тесты к задачам урока 24.8. «Сборка и распространение».

use super::*;

#[test]
fn installer_for_maps_platforms() {
    assert_eq!(installer_for("windows"), "MSI или NSIS");
    assert_eq!(installer_for("macos"), "DMG");
    assert_eq!(installer_for("linux"), "deb или AppImage");
    assert_eq!(installer_for("wasm"), "платформа не описана");
}

#[test]
fn metadata_ok_compares_versions() {
    assert!(metadata_ok("1.2.0", "1.2.0"));
    assert!(!metadata_ok("1.2.0", "1.1.0"));
}

#[test]
fn signature_verdict_describes_trust() {
    assert_eq!(signature_verdict(true, true), "доверие ОС");
    assert_eq!(
        signature_verdict(true, false),
        "подпись есть: издатель неизвестен"
    );
    assert_eq!(signature_verdict(false, false), "SmartScreen предупредит");
}

#[test]
fn update_channel_compares_versions() {
    assert_eq!(update_channel("1.2.0", "1.2.0"), "обновлений нет");
    assert_eq!(
        update_channel("1.2.0", "1.3.0"),
        "доступно обновление: 1.3.0"
    );
}

#[test]
fn release_readiness_lists_problems() {
    assert_eq!(release_readiness(true, true, true), vec!["готово к релизу"]);
    let one_problem = release_readiness(false, true, true);
    assert_eq!(one_problem, vec!["тесты не пройдены"]);
    let all_bad = release_readiness(false, false, false);
    assert_eq!(
        all_bad,
        vec![
            String::from("тесты не пройдены"),
            String::from("нет подписи"),
            String::from("метаданные расходятся"),
        ]
    );
}
