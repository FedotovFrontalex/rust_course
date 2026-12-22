//! Печать плана релиза для примера.

use release_kit::{asset_names, changelog_entry, next_version, release_steps};

fn main() {
    let current = "1.2.0";
    let next = next_version(current, false, true).expect("номер версии");
    let changes = ["добавили parse_v2", "пометили parse устаревшим"];
    let targets = ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-musl"];

    println!("релиз: {current} -> {next}");
    let entry = changelog_entry(&next, "2026-12-21", &changes);
    print!("{}", entry.trim_end());
    println!();
    for step in release_steps(&next) {
        println!("- {step}");
    }
    for asset in asset_names("demo", &next, &targets) {
        println!("  артефакт: {asset}");
    }
}
