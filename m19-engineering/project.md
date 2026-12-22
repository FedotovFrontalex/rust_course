# Проект модуля 19. «Полный цикл релиза»

**Модуль:** 19. Инженерные практики · **Проект**  
**Предыдущий урок:** [19.7. Отладка и ревью](07-debugging-review.md) · **Дальше:** [Экзамен по модулю 19](exam.md)

## Постановка

Проект собирает все уроки модуля в один инструмент: крейт `release-kit` готовит план релиза — номер версии по последствиям изменения, запись changelog, шаги публикации и имена артефактов под платформы. Всё это происходит без сети: план печатается в консоль, а CI и Docker остаются в виде описаний этапов.

```text
release-kit
|-- Cargo.toml
|-- src
|   |-- lib.rs         корень: модули и переэкспорты
|   |-- version.rs     номер версии и тег (урок 19.1)
|   |-- changelog.rs   запись changelog (урок 19.2)
|   |-- assets.rs      имена артефактов под цели (уроки 19.4 и 19.5)
|   |-- plan.rs        шаги выпуска версии (уроки 19.1–19.4)
|   `-- main.rs        печать плана для примера
`-- tests
    `-- release.rs     интеграционные тесты плана
```

Главная идея проекта: **план релиза — это данные, а не ритуал.** Одна функция собирает всё, что нужно сделать, в текст, который можно вставить в описание PR: версия, changelog, шаги, артефакты. Ошибки версий обрабатываются через `Result` — как требует чек-лист ревью из урока 19.7.

## Что понадобится

- Крейты: только стандартная библиотека.
- Инструменты урока 19.1–19.6 (`cargo semver-checks`, `cargo audit`, `dist`) описаны в шагах плана, но не запускаются из проекта.

## Как работать

Создайте крейт `cargo new release-kit --lib`. Этапы идут снизу вверх: сначала функции плана, затем корень и тесты.

## Этап 1. Манифест

**Файл `Cargo.toml`**

```toml
[package]
name = "release-kit"
version = "0.1.0"
edition = "2024"

[lints.clippy]
missing_errors_doc = "warn"
```

## Этап 2. Версии

**Файл `src/version.rs`**

```rust
//! Номер версии: выбор по последствиям изменения (урок 19.1).

#[derive(Debug, PartialEq)]
pub enum VersionError {
    BadNumber,
}

/// Новая версия: ломающее — мажор, дополнение — минор, исправление — патч.
pub fn next_version(
    current: &str,
    breaking: bool,
    features: bool,
) -> Result<String, VersionError> {
    let parts: Vec<u32> = current
        .split('.')
        .map(|chunk| chunk.parse::<u32>().map_err(|_| VersionError::BadNumber))
        .collect::<Result<Vec<u32>, VersionError>>()?;
    if parts.len() != 3 {
        return Err(VersionError::BadNumber);
    }
    if breaking {
        Ok(format!("{}.0.0", parts[0] + 1))
    } else if features {
        Ok(format!("{}.{}.0", parts[0], parts[1] + 1))
    } else {
        Ok(format!("{}.{}.{}", parts[0], parts[1], parts[2] + 1))
    }
}

/// Тег релиза: `v` и номер версии.
pub fn tag_for(version: &str) -> String {
    format!("v{version}")
}
```

Номер версии выбирается по последствиям: ломающее изменение — мажор, дополнение — минор, иначе — патч. Битый номер — `VersionError::BadNumber`, а не `expect`: так требует чек-лист ревью (урок 19.7).

## Этап 3. Changelog

**Файл `src/changelog.rs`**

```rust
//! Запись в changelog по соглашению «Keep a Changelog» (урок 19.2).

/// Запись версии: заголовок `## [{version}] — {date}` и по строке на изменение.
pub fn changelog_entry(version: &str, date: &str, changes: &[&str]) -> String {
    let mut entry = format!("## [{version}] — {date}\n");
    for change in changes {
        entry.push_str("- ");
        entry.push_str(change);
        entry.push('\n');
    }
    entry
}
```

Заголовок по «Keep a Changelog» и по строке на каждое изменение — та же запись едет в `CHANGELOG.md` реального крейта.

## Этап 4. Артефакты

**Файл `src/assets.rs`**

```rust
//! Артефакты релиза: имена архивов под цели (уроки 19.4 и 19.5).

/// Имя архива: `{name}-{version}-{target}.zip`.
pub fn release_asset_name(name: &str, version: &str, target: &str) -> String {
    format!("{name}-{version}-{target}.zip")
}

/// Имена архива под каждую цель, в порядке перечисления.
pub fn asset_names(name: &str, version: &str, targets: &[&str]) -> Vec<String> {
    targets
        .iter()
        .map(|target| release_asset_name(name, version, target))
        .collect()
}
```


## Этап 5. Шаги релиза

**Файл `src/plan.rs`**

```rust
//! Шаги релиза после выбора номера версии (уроки 19.1–19.4).

/// Шаги выпуска версии: проверка совместимости, публикация, тег.
pub fn release_steps(next: &str) -> Vec<String> {
    vec![
        String::from("cargo semver-checks"),
        String::from("cargo publish --dry-run"),
        String::from("cargo publish"),
        format!("git tag v{next}"),
        String::from("git push --tags"),
    ]
}
```

Шаги повторяют порядок уроков: проверка совместимости (19.1), сухой прогон и публикация (19.2), тег, запускающий релизный workflow (19.4).

## Этап 6. Корень и запуск

**Файл `src/lib.rs`**

```rust,ignore
//! План релиза: версии, changelog, артефакты и шаги.

pub mod assets;
pub mod changelog;
pub mod plan;
pub mod version;

pub use assets::{asset_names, release_asset_name};
pub use changelog::changelog_entry;
pub use plan::release_steps;
pub use version::{next_version, tag_for, VersionError};
```

**Файл `src/main.rs`**

```rust,ignore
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
```

Запуск печатает готовый план: номер, запись changelog, шаги и артефакты под две цели.

```console
$ cargo run --quiet
релиз: 1.2.0 -> 1.3.0
## [1.3.0] — 2026-12-21
- добавили parse_v2
- пометили parse устаревшим
- cargo semver-checks
- cargo publish --dry-run
- cargo publish
- git tag v1.3.0
- git push --tags
  артефакт: demo-1.3.0-x86_64-pc-windows-msvc.zip
  артефакт: demo-1.3.0-x86_64-unknown-linux-musl.zip
```

## Этап 7. Тесты

**Файл `tests/release.rs`**

```rust,ignore
//! Тесты плана релиза.

use release_kit::{asset_names, changelog_entry, next_version, release_steps, tag_for};

#[test]
fn next_version_bumps_by_kind() {
    assert_eq!(next_version("1.2.3", true, false).expect("номер"), "2.0.0");
    assert_eq!(next_version("1.2.3", false, true).expect("номер"), "1.3.0");
    assert_eq!(next_version("1.2.3", false, false).expect("номер"), "1.2.4");
}

#[test]
fn bad_version_is_an_error() {
    assert!(next_version("один.2.3", true, false).is_err());
    assert!(next_version("1.2", true, false).is_err());
}

#[test]
fn tag_matches_version() {
    assert_eq!(tag_for("1.3.0"), "v1.3.0");
}

#[test]
fn changelog_entry_builds_section() {
    let changes = ["добавили parse_v2"];
    assert_eq!(
        changelog_entry("1.3.0", "2026-12-21", &changes),
        "## [1.3.0] — 2026-12-21\n- добавили parse_v2\n"
    );
}

#[test]
fn release_steps_end_with_tag_and_push() {
    let steps = release_steps("1.3.0");
    assert_eq!(
        steps.first().map(String::as_str),
        Some("cargo semver-checks")
    );
    assert!(steps.iter().any(|step| step == "git tag v1.3.0"));
    assert_eq!(steps.last().map(String::as_str), Some("git push --tags"));
}

#[test]
fn asset_names_cover_targets() {
    let targets = ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-musl"];
    let names = asset_names("demo", "1.3.0", &targets);
    assert_eq!(names.len(), 2);
    assert!(names.contains(&String::from("demo-1.3.0-x86_64-pc-windows-msvc.zip")));
    assert!(names.contains(&String::from("demo-1.3.0-x86_64-unknown-linux-musl.zip")));
}
```

## Этап 8. Прогон

```console
$ cargo test
$ cargo run --quiet
```

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```

## Справочная реализация

Готовый проект — в папке `project/`.

## Документация

| О чём | Где почитать |
|---|---|
| Версии и SemVer | [`cargo-semver-checks`](https://github.com/obi1kenobi/cargo-semver-checks) |
| Публикация | [Cargo Book: Publishing](https://doc.rust-lang.org/cargo/reference/publishing.html) |
| Уроки модуля | [19.1 Совместимость](01-compatibility.md) · [19.2 Публикация](02-publishing.md) · [19.4 CI/CD](04-cicd.md) |

## Задания для самостоятельного расширения

1. **Сухой прогон в плане.** Добавьте в план проверку размера пакета по лимиту 10 МБ из урока 19.2.
2. **Матрица CI.** Сгенерируйте текст `ci.yml` из урока 19.4 функцией `ci_yaml(oses, toolchains)`.
3. **Docker-этап.** Добавьте функцию `dockerfile(musl: bool)`, печатающую Dockerfile из урока 19.6.
