//! Выполнение команд: логика работает с явным контекстом и пишет в переданный поток,
//! поэтому проверяется тестами без терминала.

use std::io::Write;
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use regex::Regex;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use tracing::{debug, info, warn};

use crate::cli::Command;
use crate::config::Config;
use crate::error::{Error, Result};
use crate::password;
use crate::store::{Account, Store};
use crate::token;

/// Код выхода при успехе.
pub const EXIT_OK: u8 = 0;

/// Код выхода при отрицательном результате: неверный пароль или токен.
pub const EXIT_DENIED: u8 = 1;

/// Код выхода при ошибке: аргументы, файлы, окружение.
pub const EXIT_FAILURE: u8 = 2;

static LOGIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9_-]{2,31}$").expect("выражение корректно"));

/// Всё, что нужно для выполнения команды; тест собирает его вручную.
pub struct Context {
    /// Проверенные настройки.
    pub config: Config,
    /// Секрет подписи токенов.
    pub secret: Vec<u8>,
    /// Пароль, введённый пользователем; командам `add`, `passwd` и `check` он обязателен.
    pub password: Option<String>,
    /// Текущее время: секунды с 1 января 1970 года.
    pub now: i64,
}

impl Context {
    /// Открывает хранилище в каталоге данных из настроек.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Io`] или [`Error::Json`], если файл записей не читается.
    pub fn store(&self) -> Result<Store> {
        Store::open(&self.config.data_dir)
    }
}

/// Текущее время: секунды с 1 января 1970 года.
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs() as i64)
        .unwrap_or(0)
}

/// Выполняет команду, пишет отчёт в `out` и возвращает код выхода.
///
/// Неверный пароль и недействительный токен — не ошибки: для них возвращается [`EXIT_DENIED`].
///
/// # Errors
///
/// Возвращает ошибку, когда команда не выполнена: не прошло имя или пароль, нет записи
/// или файла, отказал генератор случайных чисел.
pub fn run(command: &Command, context: &Context, out: &mut dyn Write) -> Result<u8> {
    match command {
        Command::Add { login, admin } => add(context, login, *admin, out),
        Command::Passwd { login } => passwd(context, login, out),
        Command::Remove { login } => remove(context, login, out),
        Command::Check { login } => check(context, login, out),
        Command::Token { login } => issue_token(context, login, out),
        Command::Verify { token } => verify_token(token, context, out),
        Command::List => list(context, out),
        Command::Grant { login, revoke } => grant(context, login, *revoke, out),
    }
}

fn add(context: &Context, login: &str, admin: bool, out: &mut dyn Write) -> Result<u8> {
    check_login(login)?;
    let password = required_password(context)?;
    password::check_length(password, context.config.password.min_length)?;
    let argon2 = context.config.argon2()?;
    let mut store = context.store()?;
    if store.get(login).is_some() {
        return Err(Error::LoginTaken(login.to_string()));
    }
    let account = Account {
        id: uuid::Uuid::new_v4().to_string(),
        login: String::from(login),
        password_hash: password::hash(password, &argon2)?,
        admin,
        created_at: context.now,
    };
    store.insert(account)?;
    info!(login, admin, "создана учётная запись");
    writeln!(out, "создана запись {login}")?;
    Ok(EXIT_OK)
}

fn passwd(context: &Context, login: &str, out: &mut dyn Write) -> Result<u8> {
    let password = required_password(context)?;
    password::check_length(password, context.config.password.min_length)?;
    let argon2 = context.config.argon2()?;
    let mut store = context.store()?;
    let Some(account) = store.get_mut(login) else {
        return Err(Error::UnknownLogin(login.to_string()));
    };
    account.password_hash = password::hash(password, &argon2)?;
    store.save()?;
    info!(login, "пароль изменён");
    writeln!(out, "пароль изменён: {login}")?;
    Ok(EXIT_OK)
}

fn remove(context: &Context, login: &str, out: &mut dyn Write) -> Result<u8> {
    let removed = context.store()?.remove(login)?;
    info!(login, "учётная запись удалена");
    writeln!(out, "удалена запись {}", removed.login)?;
    Ok(EXIT_OK)
}

fn check(context: &Context, login: &str, out: &mut dyn Write) -> Result<u8> {
    let password = required_password(context)?;
    let argon2 = context.config.argon2()?;
    let store = context.store()?;
    let account = stored(&store, login)?;
    if password::verify(&account.password_hash, password, &argon2) {
        writeln!(out, "пароль верный")?;
        Ok(EXIT_OK)
    } else {
        warn!(login, "неверный пароль");
        writeln!(out, "пароль неверный")?;
        Ok(EXIT_DENIED)
    }
}

fn issue_token(context: &Context, login: &str, out: &mut dyn Write) -> Result<u8> {
    let store = context.store()?;
    let account = stored(&store, login)?;
    let signed = token::issue(
        &account.login,
        account.admin,
        context.now,
        context.config.token_seconds,
        &context.secret,
    )?;
    debug!(login, "выпущен токен");
    writeln!(out, "{signed}")?;
    Ok(EXIT_OK)
}

fn verify_token(signed: &str, context: &Context, out: &mut dyn Write) -> Result<u8> {
    match token::verify(signed, &context.secret) {
        Ok(claims) => {
            writeln!(out, "имя: {}", claims.sub)?;
            writeln!(out, "администратор: {}", claims.admin)?;
            writeln!(out, "действует до: {}", format_time(claims.exp))?;
            Ok(EXIT_OK)
        }
        Err(Error::Token(error)) => {
            warn!(kind = ?error.kind(), "токен отклонён");
            writeln!(out, "токен недействителен: {:?}", error.kind())?;
            Ok(EXIT_DENIED)
        }
        Err(error) => {
            writeln!(out, "не удалось проверить токен: {error}")?;
            Ok(EXIT_FAILURE)
        }
    }
}

fn list(context: &Context, out: &mut dyn Write) -> Result<u8> {
    let store = context.store()?;
    if store.accounts().is_empty() {
        writeln!(out, "записей нет")?;
    }
    for account in store.accounts() {
        let admin = if account.admin { "да" } else { "нет" };
        let created = format_time(account.created_at);
        writeln!(out, "{}  {}  {}", account.login, admin, created)?;
    }
    Ok(EXIT_OK)
}

fn grant(context: &Context, login: &str, revoke: bool, out: &mut dyn Write) -> Result<u8> {
    let mut store = context.store()?;
    let Some(account) = store.get_mut(login) else {
        return Err(Error::UnknownLogin(login.to_string()));
    };
    account.admin = !revoke;
    let admin = account.admin;
    store.save()?;
    info!(login, admin, "права администратора изменены");
    if admin {
        writeln!(out, "{login}: права администратора выданы")?;
    } else {
        writeln!(out, "{login}: права администратора сняты")?;
    }
    Ok(EXIT_OK)
}

/// Запись с именем для входа `login`; нет такой — [`Error::UnknownLogin`].
fn stored<'a>(store: &'a Store, login: &str) -> Result<&'a Account> {
    store.get(login).ok_or_else(|| Error::UnknownLogin(login.to_string()))
}

/// Пароль из контекста; не задан — [`Error::PasswordMissing`].
fn required_password(context: &Context) -> Result<&str> {
    context.password.as_deref().ok_or(Error::PasswordMissing)
}

/// Имя для входа должно подходить под правило `LOGIN`.
fn check_login(login: &str) -> Result<()> {
    if LOGIN.is_match(login) {
        Ok(())
    } else {
        Err(Error::InvalidLogin(login.to_string()))
    }
}

/// Время в тексте RFC 3339; вне допустимого диапазона — прочерк.
fn format_time(seconds: i64) -> String {
    OffsetDateTime::from_unix_timestamp(seconds)
        .ok()
        .and_then(|moment| moment.format(&Rfc3339).ok())
        .unwrap_or_else(|| String::from("—"))
}
