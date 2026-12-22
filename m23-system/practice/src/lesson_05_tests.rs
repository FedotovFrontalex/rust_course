//! Тесты к задачам урока 23.5. «Процессы и сигналы».

use super::*;

#[test]
fn signal_meaning_describes_signals() {
    assert_eq!(signal_meaning("SIGTERM"), "прошба завершиться: docker stop");
    assert_eq!(signal_meaning("SIGINT"), "Ctrl+C");
    assert_eq!(signal_meaning("SIGHUP"), "терминал закрылся");
    assert_eq!(
        signal_meaning("SIGKILL"),
        "нельзя перехватить: мгновенное убийство"
    );
    assert_eq!(signal_meaning("SIGUSR1"), "сигнал не описан");
}

#[test]
fn pipeline_connections_subtracts_one() {
    assert_eq!(pipeline_connections(2), 1);
    assert_eq!(pipeline_connections(3), 2);
    assert_eq!(pipeline_connections(1), 0);
    assert_eq!(pipeline_connections(0), 0);
}

#[test]
fn drain_line_reports_status() {
    assert_eq!(drain_line("SIGTERM", true), "сигнал SIGTERM: дренаж ок");
    assert_eq!(
        drain_line("SIGINT", false),
        "сигнал SIGINT: дренаж не выполнен"
    );
}

#[test]
fn exit_code_prioritizes_failure() {
    assert_eq!(exit_code(true, true), 0);
    assert_eq!(exit_code(true, false), 1);
    assert_eq!(exit_code(false, true), 2);
    assert_eq!(exit_code(false, false), 2);
}

#[test]
fn ctrl_c_protocol_counts_interruptions() {
    let signals = ["SIGINT", "SIGINT", "SIGTERM"];
    assert_eq!(ctrl_c_protocol(&signals, false), 2);
    assert_eq!(ctrl_c_protocol(&["SIGTERM"], true), 0);
    assert_eq!(ctrl_c_protocol(&[], true), 0);
}
