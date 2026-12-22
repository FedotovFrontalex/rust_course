//! Программа командной строки `accounts`: разбирает аргументы, читает настройки и файлы,
//! выполняет команду и возвращает код выхода.

use std::env;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use accounts::app;
use accounts::{Cli, Command, Context, Error, Secret};
use clap::Parser;

/// Переменная окружения с паролем — для сценариев.
const PASSWORD_ENV: &str = "ACCOUNTS_PASSWORD";

fn main() -> ExitCode {
    let cli = Cli::parse();
    let config = match accounts::Config::load(cli.config.as_deref()) {
        Ok(config) => config,
        Err(error) => return fail(error),
    };
    init_log(&config.log);

    let from_env = env::var(Secret::SECRET_ENV).ok();
    let secret = match Secret::load(from_env.as_deref(), &config.data_dir) {
        Ok(secret) => secret,
        Err(error) => return fail(error),
    };
    let password = match read_password(needs_password(&cli.command)) {
        Ok(password) => password,
        Err(error) => return fail(error.into()),
    };
    let context = Context {
        config,
        secret: secret.as_bytes().to_vec(),
        password,
        now: app::now(),
    };

    let mut out = io::stdout().lock();
    match app::run(&cli.command, &context, &mut out) {
        Ok(code) => ExitCode::from(code),
        Err(error) => fail(error),
    }
}

/// Печатает ошибку и возвращает код сбоя.
fn fail(error: Error) -> ExitCode {
    eprintln!("ошибка: {error}");
    ExitCode::from(app::EXIT_FAILURE)
}

/// Настраивает журнал: порог из настроек, а переменная `RUST_LOG` важнее (урок 15.3).
fn init_log(default: &str) {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(default));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

/// Командам `add`, `passwd` и `check` нужен пароль.
fn needs_password(command: &Command) -> bool {
    matches!(
        command,
        Command::Add { .. } | Command::Passwd { .. } | Command::Check { .. }
    )
}

/// Читает пароль: сначала переменная `ACCOUNTS_PASSWORD`, затем одна строка со ввода.
fn read_password(needs: bool) -> io::Result<Option<String>> {
    if !needs {
        return Ok(None);
    }
    if let Ok(value) = env::var(PASSWORD_ENV) {
        return Ok(Some(value));
    }
    eprint!("пароль: ");
    io::stderr().flush()?;
    let mut line = String::new();
    if io::stdin().read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim_end_matches(['\r', '\n']).to_string()))
}
