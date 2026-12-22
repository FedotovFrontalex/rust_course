//! Интеграционные тесты библиотеки `accounts`: команды работают с временным каталогом,
//! фиксированным секретом и без терминала.

use std::env;
use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};

use accounts::app::{self, Context, EXIT_DENIED, EXIT_OK};
use accounts::cli::Command;
use accounts::config::PasswordConfig;
use accounts::{Account, Cli, Config, Error, Secret, Store, token};

/// Временный каталог теста: создаётся при создании и удаляется в конце.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = env::temp_dir().join(format!("accounts-{name}-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&path).expect("каталог создан");
        Self(path)
    }
}

impl Deref for TempDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

/// Контекст с быстрым Argon2 (64 КиБ): тесты не ждут десятков миллисекунд на каждый пароль.
fn context(dir: &Path, password: Option<&str>) -> Context {
    Context {
        config: Config {
            data_dir: dir.to_path_buf(),
            password: PasswordConfig {
                memory_kib: 64,
                ..PasswordConfig::default()
            },
            ..Config::default()
        },
        secret: vec![7; 32],
        password: password.map(String::from),
        now: app::now(),
    }
}

/// Разбирает аргументы командной строки — заодно проверяет описание на `clap`.
fn command(arguments: &[&str]) -> Command {
    let mut all = vec!["accounts"];
    all.extend_from_slice(arguments);
    Cli::try_parse_from(all).expect("аргументы корректны").command
}

/// Выполняет команду и возвращает код выхода с текстом отчёта.
fn run(command: &Command, context: &Context) -> Result<(u8, String), Error> {
    let mut output = Vec::new();
    let code = app::run(command, context, &mut output)?;
    Ok((code, String::from_utf8(output).expect("отчёт — это UTF-8")))
}

#[test]
fn empty_config_gives_defaults() {
    let config = Config::from_toml("").expect("пустой файл");
    assert_eq!(config.data_dir, PathBuf::from("data"));
    assert_eq!(config.token_seconds, 900);
    assert_eq!(config.log, "info");
    assert_eq!(config.password, PasswordConfig::default());
    assert_eq!(config.password.memory_kib, 19_456);
}

#[test]
fn config_reads_every_section() {
    let text = r#"
        data_dir = "/var/lib/accounts"
        token_seconds = 60
        log = "debug"

        [password]
        memory_kib = 65536
        passes = 3
        lanes = 2
        min_length = 12
    "#;
    let config = Config::from_toml(text).expect("настройки корректны");
    assert_eq!(config.data_dir, PathBuf::from("/var/lib/accounts"));
    assert_eq!(config.token_seconds, 60);
    assert_eq!(config.log, "debug");
    assert_eq!(config.password.memory_kib, 65_536);
    assert_eq!(config.password.passes, 3);
    assert_eq!(config.password.lanes, 2);
    assert_eq!(config.password.min_length, 12);
}

#[test]
fn config_rejects_wrong_values() {
    let wrong = [
        "token_seconds = 0",
        "[password]\nmin_length = 0",
        "[password]\npasses = 0",
        "[password]\nmemory_kib = 8\nlanes = 2",
        "colour = \"red\"",
    ];
    for text in wrong {
        let result = Config::from_toml(text);
        assert!(matches!(result, Err(Error::Config(_))), "{text}");
    }
}

#[test]
fn secret_comes_from_environment_or_is_created_once() {
    let dir = TempDir::new("secret");
    let short = Secret::load(Some("слишком коротко"), &dir);
    assert!(matches!(short, Err(Error::Secret(_))));

    let fixed = "0123456789abcdef0123456789abcdef";
    let from_env = Secret::load(Some(fixed), &dir).expect("секрет из переменной");
    assert_eq!(from_env.as_bytes(), fixed.as_bytes());

    let created = Secret::load(None, &dir).expect("секрет создан");
    let read_again = Secret::load(None, &dir).expect("секрет прочитан");
    assert_eq!(created, read_again);
    assert_eq!(created.as_bytes().len(), 32);
    assert!(dir.join("secret.key").exists());
}

#[test]
fn add_check_token_and_verify_work_together() {
    let dir = TempDir::new("lifecycle");
    let mut context = context(&dir, Some("правильная лошадка"));

    let add = command(&["add", "anna", "--admin"]);
    let (code, output) = run(&add, &context).expect("add");
    assert_eq!(code, EXIT_OK);
    assert!(output.contains("anna"));

    let store = Store::open(&dir).expect("хранилище");
    let account = store.get("anna").expect("запись anna");
    assert!(account.password_hash.starts_with("$argon2id$"));
    assert!(!account.password_hash.contains("лошадка"));

    let (code, _) = run(&command(&["check", "anna"]), &context).expect("check");
    assert_eq!(code, EXIT_OK);
    context.password = Some(String::from("неправильная"));
    let (code, _) = run(&command(&["check", "anna"]), &context).expect("check");
    assert_eq!(code, EXIT_DENIED);

    let (code, signed) = run(&command(&["token", "anna"]), &context).expect("token");
    assert_eq!(code, EXIT_OK);
    let claims = token::verify(signed.trim(), &context.secret).expect("токен верен");
    assert_eq!(claims.sub, "anna");
    assert!(claims.admin);
    assert_eq!(claims.exp - claims.iat, 900);

    let verify = command(&["verify", signed.trim()]);
    let (code, output) = run(&verify, &context).expect("verify");
    assert_eq!(code, EXIT_OK);
    assert!(output.contains("anna"));
    assert!(output.contains("действует до"));
}

#[test]
fn password_and_login_rules_are_enforced() {
    let dir = TempDir::new("rules");

    let short = context(&dir, Some("пароль"));
    let error = run(&command(&["add", "anna"]), &short).expect_err("короткий пароль");
    assert!(matches!(error, Error::WeakPassword(8)));

    let strong = context(&dir, Some("правильная лошадка"));
    for login in ["Bad Login", "ab", "_anna"] {
        let error = run(&command(&["add", login]), &strong).expect_err("имя");
        assert!(matches!(error, Error::InvalidLogin(_)), "{login}");
    }

    let none = context(&dir, None);
    let error = run(&command(&["add", "anna"]), &none).expect_err("без пароля");
    assert!(matches!(error, Error::PasswordMissing));
    assert!(!dir.join("accounts.json").exists());
}

#[test]
fn logins_are_unique_and_must_exist() {
    let dir = TempDir::new("logins");
    let context = context(&dir, Some("правильная лошадка"));
    run(&command(&["add", "anna"]), &context).expect("первая запись");

    let error = run(&command(&["add", "anna"]), &context).expect_err("вторая запись");
    assert!(matches!(error, Error::LoginTaken(login) if login == "anna"));

    let error = run(&command(&["remove", "bob"]), &context).expect_err("нет записи");
    assert!(matches!(error, Error::UnknownLogin(_)));

    run(&command(&["remove", "anna"]), &context).expect("удаление");
    let store = Store::open(&dir).expect("хранилище");
    assert!(store.accounts().is_empty());
}

#[test]
fn list_is_sorted_by_login() {
    let dir = TempDir::new("list");
    let context = context(&dir, Some("правильная лошадка"));
    for login in ["carol", "anna", "bob"] {
        run(&command(&["add", login]), &context).expect("запись");
    }

    let (code, output) = run(&command(&["list"]), &context).expect("список");
    assert_eq!(code, EXIT_OK);
    let logins: Vec<&str> = output
        .lines()
        .map(|line| line.split("  ").next().unwrap_or(""))
        .collect();
    assert_eq!(logins, ["anna", "bob", "carol"]);
}

#[test]
fn grant_and_revoke_change_token_claims() {
    let dir = TempDir::new("grant");
    let context = context(&dir, Some("правильная лошадка"));
    run(&command(&["add", "anna"]), &context).expect("запись");

    let (_, signed) = run(&command(&["token", "anna"]), &context).expect("токен");
    let claims = token::verify(signed.trim(), &context.secret).expect("токен верен");
    assert!(!claims.admin);

    run(&command(&["grant", "anna"]), &context).expect("выдача прав");
    let (_, signed) = run(&command(&["token", "anna"]), &context).expect("токен");
    let claims = token::verify(signed.trim(), &context.secret).expect("токен верен");
    assert!(claims.admin);

    run(&command(&["grant", "anna", "--revoke"]), &context).expect("снятие прав");
    let store = Store::open(&dir).expect("хранилище");
    assert!(!store.get("anna").expect("запись").admin);
}

#[test]
fn expired_and_foreign_tokens_are_denied() {
    let dir = TempDir::new("tokens");
    let context = context(&dir, None);

    let expired = token::issue("anna", false, 1_000, 60, &context.secret).expect("выпуск");
    let error = token::verify(&expired, &context.secret).expect_err("срок истёк");
    assert!(matches!(
        error.kind(),
        jsonwebtoken::errors::ErrorKind::ExpiredSignature
    ));

    let fresh = token::issue("anna", false, app::now(), 900, &context.secret).expect("выпуск");
    let other = vec![8u8; 32];
    let error = token::verify(&fresh, &other).expect_err("чужой секрет");
    assert!(matches!(
        error.kind(),
        jsonwebtoken::errors::ErrorKind::InvalidSignature
    ));

    let (code, output) = run(&command(&["verify", "не токен"]), &context).expect("verify");
    assert_eq!(code, EXIT_DENIED);
    assert!(output.contains("недействителен"));
}

#[test]
fn cli_requires_a_command_and_reads_flags() {
    assert!(Cli::try_parse_from(["accounts"]).is_err());
    assert!(Cli::try_parse_from(["accounts", "add"]).is_err());

    let arguments = ["accounts", "--config", "a.toml", "add", "anna"];
    let cli = Cli::try_parse_from(arguments).expect("аргументы корректны");
    assert_eq!(cli.config, Some(PathBuf::from("a.toml")));
    assert!(matches!(
        cli.command,
        Command::Add { login, admin: false } if login == "anna"
    ));
}

#[test]
fn store_survives_reopening_and_rejects_broken_file() {
    let dir = TempDir::new("store");
    {
        let mut store = Store::open(&dir).expect("пустое хранилище");
        assert!(store.accounts().is_empty());
        let account = Account {
            id: String::from("1"),
            login: String::from("bob"),
            password_hash: String::from("x"),
            admin: false,
            created_at: 0,
        };
        store.insert(account).expect("сохранение");
    }
    let store = Store::open(&dir).expect("повторное открытие");
    assert_eq!(store.get("bob").expect("запись").id, "1");

    fs::write(dir.join("accounts.json"), "{ не JSON").expect("порча файла");
    assert!(matches!(Store::open(&dir), Err(Error::Json(_))));
}
