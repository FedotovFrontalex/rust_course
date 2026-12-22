//! Тесты к задачам урока 23.6. «Время и сведения о системе».

use super::*;

#[test]
fn clock_for_matches_tasks() {
    assert_eq!(clock_for("duration"), "Instant: монотонные");
    assert_eq!(clock_for("timestamp"), "SystemTime: настенные");
    assert_eq!(clock_for("journal date"), "SystemTime + time");
    assert_eq!(clock_for("speed"), "часы не подобраны");
}

#[test]
fn env_or_falls_back_to_default() {
    assert_eq!(
        env_or(Some(String::from("0.0.0.0")), "127.0.0.1"),
        "0.0.0.0"
    );
    assert_eq!(env_or(None, "127.0.0.1"), "127.0.0.1");
}

#[test]
fn parse_port_falls_back_to_default() {
    assert_eq!(parse_port(Some("9000")), 9000);
    assert_eq!(parse_port(Some("восемьдесят")), 8080);
    assert_eq!(parse_port(None), 8080);
}

#[test]
fn cpu_delta_never_decreases() {
    assert_eq!(cpu_delta(40, 65), 25);
    assert_eq!(cpu_delta(65, 40), 0);
    assert_eq!(cpu_delta(50, 50), 0);
}

#[test]
fn memory_report_guards_zero_total() {
    assert_eq!(memory_report(8192, 4096), "память: 4096/8192 КБ (50%)");
    assert_eq!(memory_report(0, 0), "нет данных");
}
