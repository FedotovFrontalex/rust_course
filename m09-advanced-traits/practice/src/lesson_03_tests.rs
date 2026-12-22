//! Тесты к задачам урока 9.3.

use super::*;

#[test]
fn devices_choose_their_reading_type() {
    assert_eq!(Thermometer.read(), 21.5);
    assert_eq!(Counter.read(), 42u32);
}

#[test]
fn constants_live_in_impls() {
    let light = Cargo { weight: 19_000 };
    let heavy = Cargo { weight: 20_001 };
    assert_eq!(Cargo::MAX_WEIGHT, 20_000);
    assert_eq!(<Cargo as Limit>::MAX_WEIGHT, 20_000);
    assert!(light.is_allowed());
    assert!(!heavy.is_allowed());
}

#[test]
fn supertrait_supplies_display() {
    let payment = Payment { amount: 500 };
    assert_eq!(payment.to_string(), "платёж: 500");
    assert_eq!(payment.audit_line(), "[аудит] платёж: 500");
}

#[test]
fn full_syntax_separates_same_named_methods() {
    let report = Report;
    let (for_readers, for_log) = both_titles(&report);
    assert_eq!(for_readers, "Отчёт за квартал");
    assert_eq!(for_log, "[журнал] отчёт за квартал");
}

#[test]
fn starred_blanket_covers_every_display_type() {
    assert_eq!(255u8.braced(), "{255}");
    assert_eq!("кот".braced(), "{кот}");
    assert_eq!('ж'.braced(), "{ж}");
}
