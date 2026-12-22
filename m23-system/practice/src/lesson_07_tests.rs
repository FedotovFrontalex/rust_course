//! Тесты к задачам урока 23.7. «Демоны и службы».

use super::*;

#[test]
fn daemonizer_depends_on_systemd() {
    assert_eq!(
        daemonizer("linux", true),
        "systemd: сервис на переднем плане"
    );
    assert_eq!(daemonizer("linux", false), "fork вручную + pid-файл");
    assert_eq!(
        daemonizer("windows", true),
        "SCM управляет жизненным циклом"
    );
    assert_eq!(daemonizer("wasm", false), "платформа не описана");
}

#[test]
fn restart_policy_gates_on_zero() {
    assert_eq!(restart_policy(0), "чистый выход: не перезапускать");
    assert_eq!(restart_policy(2), "Restart=on-failure: перезапуск");
    assert_eq!(restart_policy(-1), "Restart=on-failure: перезапуск");
}

#[test]
fn privilege_ok_needs_minimal_rights() {
    assert!(privilege_ok("watcher", false));
    assert!(!privilege_ok("root", false));
    assert!(!privilege_ok("watcher", true));
    assert!(!privilege_ok("root", true));
}

#[test]
fn systemctl_command_formats_actions() {
    assert_eq!(
        systemctl_command("start", "watcher"),
        "systemctl start watcher"
    );
    assert_eq!(
        systemctl_command("status", "watcher"),
        "systemctl status watcher"
    );
    assert_eq!(
        systemctl_command("follow logs", "watcher"),
        "journalctl -u watcher -f"
    );
    assert_eq!(
        systemctl_command("reboot", "watcher"),
        "действие не описано"
    );
}

#[test]
fn unit_problems_lists_violations() {
    assert_eq!(unit_problems(false, true, false), vec!["нет User=..."]);
    let all_bad = unit_problems(false, false, true);
    assert_eq!(
        all_bad,
        vec![
            String::from("нет User=..."),
            String::from("нет Restart=..."),
            String::from("пишет в системные каталоги"),
        ]
    );
    assert!(unit_problems(true, true, false).is_empty());
}
