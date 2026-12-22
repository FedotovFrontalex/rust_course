//! Аргументы командной строки (урок 15.2): описание на типах, разбор — за `clap`.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Администрирование учётных записей небольшого сервиса.
#[derive(Debug, Parser)]
#[command(name = "accounts", version, about)]
pub struct Cli {
    /// Файл настроек в формате TOML; без него — переменная окружения `ACCOUNTS_CONFIG`,
    /// затем `accounts.toml` в текущем каталоге.
    #[arg(short, long, value_name = "ФАЙЛ")]
    pub config: Option<PathBuf>,
    /// Что сделать.
    #[command(subcommand)]
    pub command: Command,
}

/// Действие над учётными записями.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Создать учётную запись; пароль берётся из переменной `ACCOUNTS_PASSWORD` или со ввода.
    Add {
        /// Имя для входа: 3–32 символа, латиница, цифры, `_` и `-`.
        #[arg(value_name = "ИМЯ")]
        login: String,
        /// Сразу дать права администратора.
        #[arg(long)]
        admin: bool,
    },
    /// Сменить пароль.
    Passwd {
        /// Имя для входа.
        #[arg(value_name = "ИМЯ")]
        login: String,
    },
    /// Удалить учётную запись.
    Remove {
        /// Имя для входа.
        #[arg(value_name = "ИМЯ")]
        login: String,
    },
    /// Проверить пароль: код выхода 0 — верный, 1 — неверный.
    Check {
        /// Имя для входа.
        #[arg(value_name = "ИМЯ")]
        login: String,
    },
    /// Выпустить токен доступа и напечатать его.
    Token {
        /// Имя для входа.
        #[arg(value_name = "ИМЯ")]
        login: String,
    },
    /// Проверить токен и напечатать его утверждения.
    Verify {
        /// Токен доступа.
        #[arg(value_name = "ТОКЕН")]
        token: String,
    },
    /// Список учётных записей.
    List,
    /// Дать права администратора; с `--revoke` — снять.
    Grant {
        /// Имя для входа.
        #[arg(value_name = "ИМЯ")]
        login: String,
        /// Снять права вместо выдачи.
        #[arg(long)]
        revoke: bool,
    },
}
