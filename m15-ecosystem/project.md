# Проект модуля 15. «Учётные записи»

**Модуль:** 15. Экосистема · **Проект**  
**Предыдущий урок:** [15.7. Кодогенерация и gRPC](07-codegen-grpc.md) · **Дальше:** [Экзамен по модулю 15](exam.md)

## Постановка

У небольшого сервиса появилась потребность, которую откладывали до последнего: администратору нужно заводить пользователей, менять им пароли, давать и снимать права, проверять пароль при входе и выдавать токен доступа. Делать это правкой файла вручную нельзя: пароли окажутся открытым текстом, токены кто-нибудь подделает, а в журнал попадут секреты.

Нужна утилита командной строки, которая делает это по правилам из урока 15.6:

- `accounts add anna --admin` — заводит запись; пароль не появляется в аргументах;
- `accounts check anna` — проверяет пароль: код выхода `0` — верный, `1` — неверный;
- `accounts token anna` и `accounts verify <токен>` — выпускает токен доступа и проверяет его;
- `accounts list`, `accounts passwd`, `accounts grant`, `accounts remove` — остальное администрирование.

Записи лежат в файле JSON, настройки — в TOML, события — в журнале с порогом из настроек.

```text
accounts
|-- src
|   |-- lib.rs        корень библиотеки: что видно снаружи
|   |-- error.rs      одна ошибка на все случаи
|   |-- config.rs     настройки: TOML, значения по умолчанию, проверка
|   |-- store.rs      записи в файле JSON
|   |-- password.rs   хеширование и проверка пароля
|   |-- token.rs      секрет подписи, выпуск и проверка токена
|   |-- cli.rs        аргументы командной строки
|   |-- app.rs        выполнение команд с явным контекстом
|   `-- main.rs       программа: аргументы, настройки, журнал, код выхода
`-- tests
    `-- accounts.rs   интеграционные тесты без терминала
```

Проект собирает приёмы всего модуля:

- `serde`, JSON и TOML — записи и настройки (урок 15.1);
- `clap` — подкоманды и флаги (урок 15.2);
- `tracing` и `EnvFilter` — журнал, порог которого задан в файле (урок 15.3);
- `regex`, `time` и `uuid` — правило имени, время в RFC 3339, номер записи (урок 15.4);
- `argon2`, `jsonwebtoken` и `getrandom` — отпечатки паролей, токены, секрет из генератора операционной системы (урок 15.6).

Главная идея проекта: **всё явное.** Команда получает готовый контекст — настройки, секрет, пароль, время — и поток для отчёта. Она не читает переменные окружения, не смотрит на часы и не пишет в терминал напрямую. Поэтому вся логика проверяется тестами: контекст собирается вручную, отчёт падает в вектор, а терминал, переменные окружения и системные часы остаются в короткой программе `main.rs`.

## Что понадобится

- Крейты `serde`, `serde_json` и `toml` — настройки в TOML, записи в JSON (урок 15.1).
- Крейт `clap` с возможностью `derive` — аргументы и подкоманды (урок 15.2).
- Крейты `tracing` и `tracing-subscriber` с возможностью `env-filter` — журнал (урок 15.3).
- Крейты `regex`, `time` и `uuid` — правило имени, формат времени, номер записи (урок 15.4).
- Крейты `argon2`, `jsonwebtoken` (с возможностью `rust_crypto`), `getrandom` и `hex` — криптография (урок 15.6).

Версии сверены с crates.io: `argon2` 0.6.0, `clap` 4.6, `getrandom` 0.4.4, `hex` 0.4.3, `jsonwebtoken` 12.0.0, `regex` 1, `serde` 1, `serde_json` 1, `time` 0.3, `toml` 1, `tracing` 0.1, `tracing-subscriber` 0.3, `uuid` 1. Крейту нужен Rust 1.88 или новее — его требует `jsonwebtoken`.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте крейт командой `cargo new accounts` и добавляйте файлы по этапам. С каждым этапом в корень библиотеки добавляется одна строка `pub mod …;`. До этапа 7 в крейте нет программы, поэтому сборку проверяет `cargo check`, а полную проверку дают `cargo test` и `cargo clippy` после этапа 8.

## Этап 1. Манифест

От одного крейта получаем и библиотеку, и программу: `src/lib.rs` — библиотека со всей логикой, `src/main.rs` — короткая программа. Библиотеке нужны все крейты, кроме `tracing-subscriber`: подписчик настраивает журнал один раз в программе. У `jsonwebtoken` включена возможность `rust_crypto` — без поставщика криптографии первый же вызов паникует (урок 15.6). Таблица линтов требует у открытых функций разделы `# Errors` и `# Panics` (урок 10.6).

**Файл `Cargo.toml`**

```toml
[package]
name = "accounts"
version = "0.1.0"
edition = "2024"

[dependencies]
argon2 = "0.6"
clap = { version = "4", features = ["derive"] }
getrandom = "0.4"
hex = "0.4"
jsonwebtoken = { version = "12", features = ["rust_crypto"] }
regex = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
time = { version = "0.3", features = ["formatting"] }
toml = "1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
uuid = { version = "1", features = ["v4"] }

[lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"
```

## Этап 2. Ошибка и корень библиотеки

В проекте десяток способов отказать: не читается файл, недопустимые настройки, нет записи, короткий пароль. Для каждого заводить свой тип — значит заставить вызывающий код разбираться с каждым отдельно. Поэтому ошибка одна, а ситуации — её варианты.

**Файл `src/error.rs`**

```rust,ignore
//! Ошибка библиотеки: одна на все случаи, с понятным текстом.

use std::error::Error as StdError;
use std::fmt;
use std::io;

/// Результат работы библиотеки.
pub type Result<T> = std::result::Result<T, Error>;

/// Правило имени для входа — для сообщения об ошибке.
const LOGIN_RULE: &str = "3–32 символа, первый — буква или цифра, дальше буквы, цифры, `_` и `-`";

/// Что помешало выполнить команду.
#[derive(Debug)]
pub enum Error {
    /// Настройки не разобрались или содержат недопустимые значения.
    Config(String),
    /// Имя для входа не подходит под правило.
    InvalidLogin(String),
    /// Записи с таким именем нет.
    UnknownLogin(String),
    /// Запись с таким именем уже есть.
    LoginTaken(String),
    /// Пароль короче минимума из настроек.
    WeakPassword(usize),
    /// Пароль не задан: нет переменной окружения и ввод пуст.
    PasswordMissing,
    /// Не удалось прочитать или записать файл.
    Io(io::Error),
    /// Файл с записями повреждён.
    Json(serde_json::Error),
    /// Генератор операционной системы отказал.
    Random(getrandom::Error),
    /// Сбой при хешировании или проверке пароля.
    Hash(argon2::password_hash::Error),
    /// Сбой при выпуске или проверке токена.
    Token(jsonwebtoken::errors::Error),
    /// Секрет подписи слишком короткий или его не удалось создать.
    Secret(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(message) => write!(f, "настройки: {message}"),
            Self::InvalidLogin(login) => write!(f, "имя «{login}» не подходит: {LOGIN_RULE}"),
            Self::UnknownLogin(login) => write!(f, "записи «{login}» нет"),
            Self::LoginTaken(login) => write!(f, "запись «{login}» уже есть"),
            Self::WeakPassword(minimum) => write!(f, "пароль короче {minimum} символов"),
            Self::PasswordMissing => write!(f, "пароль не задан"),
            Self::Io(error) => write!(f, "файл: {error}"),
            Self::Json(error) => write!(f, "файл с записями повреждён: {error}"),
            Self::Random(error) => write!(f, "генератор случайных чисел: {error}"),
            Self::Hash(error) => write!(f, "хеширование пароля: {error}"),
            Self::Token(error) => write!(f, "токен: {error}"),
            Self::Secret(message) => write!(f, "секрет подписи: {message}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::Random(error) => Some(error),
            Self::Hash(error) => Some(error),
            Self::Token(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<getrandom::Error> for Error {
    fn from(error: getrandom::Error) -> Self {
        Self::Random(error)
    }
}

impl From<argon2::password_hash::Error> for Error {
    fn from(error: argon2::password_hash::Error) -> Self {
        Self::Hash(error)
    }
}

impl From<jsonwebtoken::errors::Error> for Error {
    fn from(error: jsonwebtoken::errors::Error) -> Self {
        Self::Token(error)
    }
}
```

Разберите по строкам:

- `pub type Result<T> = std::result::Result<T, Error>;` — короткий псевдоним: в модуле пишут `Result<Config>`, а не `Result<Config, Error>`;
- варианты с данными — `WeakPassword(usize)`, `UnknownLogin(String)` — тест сопоставляет с образцом и проверяет значение: `matches!(error, Error::WeakPassword(8))`;
- `Display` — текст по-русски, его видит администратор; `source()` отдаёт вложенную ошибку для `io::Error`, `serde_json::Error` и остальных чужих типов (Модуль 4);
- четыре реализации `From` — благодаря им в коде работает `?`: `fs::read_to_string(&path)?` превращает `io::Error` в `Error::Io` без `map_err`.

Корень библиотеки начинается с одного модуля; на следующих этапах в него добавляются строки `pub mod …;`.

```rust,ignore
//! Учётные записи небольшого сервиса: библиотека и утилита командной строки.

pub mod error;
```

## Этап 3. Настройки

Настройки читаются из TOML (урок 15.1). Требования к ним обычные для утилиты, которой пользуются в сценариях:

- нет файла — работают значения по умолчанию;
- в файле могут быть перечислены не все поля;
- опечатка в имени поля — ошибка, а не молчаливое значение по умолчанию;
- значения проверяются при загрузке, а не при первом использовании.

Поэтому структура для разбора (`RawConfig`) — своя, с полями `Option`, а итоговая `Config` — с обычными полями и значением по умолчанию. Между ними один шаг: подставить умолчания и проверить.

**Файл `src/config.rs`**

```rust,ignore
//! Настройки утилиты: файл TOML, значения по умолчанию и проверка.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use argon2::{Algorithm, Argon2, Params, Version};
use serde::Deserialize;

use crate::error::{Error, Result};

/// Имя файла настроек в текущем каталоге.
pub const DEFAULT_FILE: &str = "accounts.toml";

/// Переменная окружения с путём к файлу настроек.
pub const CONFIG_ENV: &str = "ACCOUNTS_CONFIG";

/// Срок токена по умолчанию: 15 минут.
pub const DEFAULT_TOKEN_SECONDS: u64 = 900;

/// Файл настроек целиком; пропущенные поля заменяются значениями по умолчанию.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct RawConfig {
    data_dir: Option<PathBuf>,
    token_seconds: Option<u64>,
    log: Option<String>,
    password: PasswordSection,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct PasswordSection {
    memory_kib: Option<u32>,
    passes: Option<u32>,
    lanes: Option<u32>,
    min_length: Option<usize>,
}

/// Параметры Argon2 и требование к длине пароля.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordConfig {
    /// Память в килобайтах на один вызов (`m`).
    pub memory_kib: u32,
    /// Число проходов (`t`).
    pub passes: u32,
    /// Число веток (`p`).
    pub lanes: u32,
    /// Минимальная длина пароля в символах.
    pub min_length: usize,
}

impl Default for PasswordConfig {
    fn default() -> Self {
        // Минимальные значения из руководства OWASP — те же, что у `Argon2::default()`.
        Self {
            memory_kib: 19_456,
            passes: 2,
            lanes: 1,
            min_length: 8,
        }
    }
}

/// Проверенные настройки утилиты.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Каталог с файлом записей и ключом подписи.
    pub data_dir: PathBuf,
    /// Срок жизни токена доступа в секундах.
    pub token_seconds: u64,
    /// Порог событий журнала в формате `EnvFilter` (урок 15.3).
    pub log: String,
    /// Параметры паролей.
    pub password: PasswordConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            data_dir: PathBuf::from("data"),
            token_seconds: DEFAULT_TOKEN_SECONDS,
            log: String::from("info"),
            password: PasswordConfig::default(),
        }
    }
}

impl Config {
    /// Разбирает текст TOML и проверяет значения.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Config`], если текст не разобрался, встретилось неизвестное поле
    /// или значения недопустимы.
    pub fn from_toml(text: &str) -> Result<Self> {
        let raw: RawConfig =
            toml::from_str(text).map_err(|error| Error::Config(error.to_string()))?;
        let defaults = Self::default();
        let password = PasswordConfig {
            memory_kib: raw.password.memory_kib.unwrap_or(defaults.password.memory_kib),
            passes: raw.password.passes.unwrap_or(defaults.password.passes),
            lanes: raw.password.lanes.unwrap_or(defaults.password.lanes),
            min_length: raw.password.min_length.unwrap_or(defaults.password.min_length),
        };
        let config = Self {
            data_dir: raw.data_dir.unwrap_or(defaults.data_dir),
            token_seconds: raw.token_seconds.unwrap_or(defaults.token_seconds),
            log: raw.log.unwrap_or(defaults.log),
            password,
        };
        config.validate()?;
        Ok(config)
    }

    /// Загружает настройки из файла.
    ///
    /// Явный путь важнее всего: нет такого файла — ошибка. Без явного пути берётся переменная
    /// окружения [`CONFIG_ENV`], затем [`DEFAULT_FILE`] в текущем каталоге; нет и его —
    /// настройки по умолчанию.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Config`], если явный файл не найден или настройки недопустимы,
    /// и [`Error::Io`], если файл не удалось прочитать.
    pub fn load(explicit: Option<&Path>) -> Result<Self> {
        let path = match explicit {
            Some(path) => Some(path.to_path_buf()),
            None => std::env::var_os(CONFIG_ENV).map(PathBuf::from),
        };
        let Some(path) = path else {
            return match fs::read_to_string(DEFAULT_FILE) {
                Ok(text) => Self::from_toml(&text),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
                Err(error) => Err(Error::Io(error)),
            };
        };
        if !path.exists() {
            return Err(Error::Config(format!("файл настроек не найден: {}", path.display())));
        }
        let text = fs::read_to_string(&path)?;
        Self::from_toml(&text)
    }

    /// Собирает хеширование паролей с параметрами из настроек.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Config`], если параметры Argon2 недопустимы: памяти меньше,
    /// чем восемь килобайт на каждую ветку, или число проходов меньше единицы.
    pub fn argon2(&self) -> Result<Argon2<'static>> {
        let password = &self.password;
        let params = Params::new(password.memory_kib, password.passes, password.lanes, None)
            .map_err(|error| Error::Config(format!("password: {error}")))?;
        Ok(Argon2::new(Algorithm::default(), Version::default(), params))
    }

    fn validate(&self) -> Result<()> {
        if self.token_seconds == 0 {
            return Err(Error::Config(String::from("token_seconds должен быть больше нуля")));
        }
        if self.password.min_length == 0 {
            return Err(Error::Config(String::from(
                "password.min_length должен быть больше нуля",
            )));
        }
        self.argon2()?;
        Ok(())
    }
}
```

Добавьте в `src/lib.rs` строку `pub mod config;`.

Разберите по строкам:

- `#[serde(default, deny_unknown_fields)]` — пропущенные поля берутся из `Default`, а неизвестное поле даёт ошибку: опечатка в имени поля не пройдёт незамеченной;
- `Option<PathBuf>`, `Option<u64>` — так выглядит «поле может отсутствовать» в структуре для разбора;
- `PasswordConfig::default()` — те же параметры, что у `Argon2::default()`: 19 456 КиБ, два прохода, одна ветка; минимальная длина пароля — восемь символов по руководству NIST (урок 15.6);
- `from_toml` — разбор, подстановка умолчаний и `validate()?` в конце: настройки с нулевым сроком токена дальше не идут;
- `argon2()` — параметры проверяет сам `Params::new`: памяти меньше восьми килобайт на ветку или проходов меньше единицы — ошибка настроек;
- `load` — три источника по старшинству: явный путь (нет файла — ошибка), переменная окружения `ACCOUNTS_CONFIG`, файл `accounts.toml` в текущем каталоге (нет файла — умолчания).

Пример файла `accounts.toml`:

```toml
data_dir = "/var/lib/accounts"
token_seconds = 900
log = "info"

[password]
memory_kib = 65536
passes = 3
lanes = 2
min_length = 8
```

> **Совет.** Параметры Argon2 подбирают по скорости на своём сервере (урок 15.6): проверка должна занимать десятки миллисекунд, а не секунды. В тестах проекта память снижена до 64 КиБ — иначе двенадцать тестов ждали бы по полсекунды на каждый пароль.

## Этап 4. Хранилище

Записей немного — десятки, может быть сотни. Для такого объёма файл JSON, прочитанный целиком, проще и надёжнее любой базы данных: одна структура, один файл, атомарная замена.

**Файл `src/store.rs`**

```rust,ignore
//! Хранилище учётных записей: файл JSON, который читается и записывается целиком.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Имя файла с записями внутри каталога данных.
pub const FILE_NAME: &str = "accounts.json";

/// Учётная запись. Самого пароля в нём нет — только его отпечаток (урок 15.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    /// Уникальный номер записи.
    pub id: String,
    /// Имя для входа.
    pub login: String,
    /// Пароль в виде строки формата PHC: алгоритм, параметры, соль и отпечаток.
    pub password_hash: String,
    /// Право администратора.
    pub admin: bool,
    /// Время создания: секунды с 1 января 1970 года.
    pub created_at: i64,
}

/// Записи, прочитанные из файла в каталоге данных.
#[derive(Debug)]
pub struct Store {
    path: PathBuf,
    accounts: Vec<Account>,
}

impl Store {
    /// Открывает хранилище в каталоге `data_dir`; нет файла — хранилище пусто.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Io`], если файл не удалось прочитать, и [`Error::Json`], если он
    /// повреждён.
    pub fn open(data_dir: &Path) -> Result<Self> {
        let path = data_dir.join(FILE_NAME);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(Error::Io(error)),
        };
        let accounts = if text.trim().is_empty() {
            Vec::new()
        } else {
            serde_json::from_str(&text)?
        };
        Ok(Self { path, accounts })
    }

    /// Записи в порядке имени для входа.
    pub fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    /// Запись с именем для входа `login`.
    pub fn get(&self, login: &str) -> Option<&Account> {
        self.accounts.iter().find(|account| account.login == login)
    }

    /// Изменяемая запись с именем для входа `login`.
    pub fn get_mut(&mut self, login: &str) -> Option<&mut Account> {
        self.accounts.iter_mut().find(|account| account.login == login)
    }

    /// Добавляет запись и сразу сохраняет файл.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Io`], если файл не удалось записать.
    pub fn insert(&mut self, account: Account) -> Result<()> {
        self.accounts.push(account);
        self.accounts.sort_by(|left, right| left.login.cmp(&right.login));
        self.save()
    }

    /// Удаляет запись с именем для входа `login`, сохраняет файл и возвращает удалённую запись.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::UnknownLogin`], если записи нет, и [`Error::Io`], если файл не
    /// удалось записать.
    pub fn remove(&mut self, login: &str) -> Result<Account> {
        let index = self.accounts.iter().position(|account| account.login == login);
        let Some(index) = index else {
            return Err(Error::UnknownLogin(login.to_string()));
        };
        let account = self.accounts.remove(index);
        self.save()?;
        Ok(account)
    }

    /// Записывает всё в файл: сначала во временный файл, затем переименовывает — так
    /// прерванная запись не портит прежнее содержимое.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Io`], если файл не удалось записать или переименовать.
    pub fn save(&self) -> Result<()> {
        let text = serde_json::to_string_pretty(&self.accounts)?;
        let temporary = self.path.with_extension("json.tmp");
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&temporary, text)?;
        fs::rename(&temporary, &self.path)?;
        Ok(())
    }
}
```

Добавьте в `src/lib.rs` строку `pub mod store;`.

Разберите по строкам:

- `Account` — обычная структура с `Serialize` и `Deserialize` (урок 15.1); поля открытые, ведь это данные;
- `password_hash` — строка формата PHC, самого пароля в файле нет (урок 15.6);
- `Store::open` — «нет файла» и «пустой файл» дают пустое хранилище: первый запуск утилиты не требует подготовки;
- `insert` сортирует записи по имени: `list` всегда печатает один и тот же порядок, где бы ни стояла запись в файле;
- `save` пишет во временный файл и переименовывает его поверх прежнего — прерванная запись не портит то, что было; переименование в пределах одного каталога атомарно;
- `get_mut` — изменяемая ссылка на запись: через неё `passwd` и `grant` меняют одно поле и вызывают `save`.

## Этап 5. Пароли и токены

Два коротких модуля оборачивают то, что было в уроке 15.6, в функции проекта: первая пара работает с паролями, вторая — с токенами.

**Файл `src/password.rs`**

```rust,ignore
//! Пароли: хранится только отпечаток, а проверка идёт за постоянное время (урок 15.6).

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier},
};

use crate::error::{Error, Result};

/// Хеширует пароль: Argon2id со случайной солью, результат — строка формата PHC.
///
/// # Errors
///
/// Возвращает [`Error::Hash`], если генератор соли отказал или параметры хеширования
/// недопустимы.
pub fn hash(password: &str, argon2: &Argon2<'_>) -> Result<String> {
    Ok(argon2.hash_password(password.as_bytes())?.to_string())
}

/// Проверяет пароль по сохранённой строке. Повреждённая строка считается неверным паролем:
/// отказ в обоих случаях выглядит одинаково.
pub fn verify(hash: &str, password: &str, argon2: &Argon2<'_>) -> bool {
    PasswordHash::new(hash)
        .is_ok_and(|parsed| argon2.verify_password(password.as_bytes(), &parsed).is_ok())
}

/// Проверяет длину пароля в символах, а не в байтах.
///
/// # Errors
///
/// Возвращает [`Error::WeakPassword`], если пароль короче `min_length`.
pub fn check_length(password: &str, min_length: usize) -> Result<()> {
    if password.chars().count() < min_length {
        Err(Error::WeakPassword(min_length))
    } else {
        Ok(())
    }
}
```

Разберите по строкам:

- `hash_password(password.as_bytes())` — метод типажа `PasswordHasher`: соль генерируется внутри, результат — строка формата PHC;
- `verify` — `is_ok_and`: повреждённая строка в файле даёт `false`, а не панику; сравнение отпечатков идёт за постоянное время силами `verify_password`;
- `check_length` считает символы (`chars().count()`), а не байты: кириллица занимает два байта на букву, и восьмибуквенный пароль не должен превращаться в шестнадцатибайтовый.

**Файл `src/token.rs`**

```rust,ignore
//! Токены доступа: где живёт секрет, как выпускается и проверяется токен (урок 15.6).

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use getrandom::fill;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Переменная окружения с секретом подписи: любая строка не короче 32 байт.
pub const SECRET_ENV: &str = "ACCOUNTS_SECRET";

/// Файл с секретом внутри каталога данных.
pub const SECRET_FILE: &str = "secret.key";

/// Длина создаваемого ключа в байтах.
pub const SECRET_LEN: usize = 32;

/// Минимальная длина секрета в байтах.
const SECRET_MIN: usize = 32;

/// Утверждения токена доступа.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claims {
    /// Имя для входа.
    pub sub: String,
    /// Право администратора.
    pub admin: bool,
    /// Время выпуска: секунды с 1 января 1970 года.
    pub iat: i64,
    /// Срок действия: секунды с 1 января 1970 года.
    pub exp: i64,
}

/// Секрет подписи токенов. `Debug` не показывает байты — секрет не должен попадать в журналы.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(Vec<u8>);

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([скрыт])")
    }
}

impl Secret {
    /// Берёт секрет из значения `from_env` — его прочитали из переменной [`SECRET_ENV`], — иначе
    /// из файла [`SECRET_FILE`] в каталоге `data_dir`; нет файла — создаёт его из генератора
    /// операционной системы.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Secret`], если значение переменной короче 32 байт, [`Error::Random`],
    /// если генератор отказал, и [`Error::Io`], если файл не удалось прочитать или создать.
    pub fn load(from_env: Option<&str>, data_dir: &Path) -> Result<Self> {
        if let Some(text) = from_env {
            if text.len() < SECRET_MIN {
                return Err(Error::Secret(String::from("нужно не меньше 32 байт")));
            }
            return Ok(Self(text.as_bytes().to_vec()));
        }
        let path = data_dir.join(SECRET_FILE);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Self(decode_hex(text.trim())?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::create(&path),
            Err(error) => Err(Error::Io(error)),
        }
    }

    /// Байты секрета — для ключей подписи.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    fn create(path: &Path) -> Result<Self> {
        let mut bytes = [0u8; SECRET_LEN];
        fill(&mut bytes)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, hex::encode(bytes))?;
        Ok(Self(bytes.to_vec()))
    }
}

/// Читает шестнадцатеричный текст; повреждённый файл — ошибка.
fn decode_hex(text: &str) -> Result<Vec<u8>> {
    hex::decode(text).map_err(|error| Error::Secret(format!("файл повреждён: {error}")))
}

/// Выпускает токен HS256 с утверждениями `sub`, `admin`, `iat` и `exp`.
///
/// # Errors
///
/// Возвращает [`Error::Token`], если подписать не удалось.
pub fn issue(login: &str, admin: bool, now: i64, seconds: u64, secret: &[u8]) -> Result<String> {
    let claims = Claims {
        sub: String::from(login),
        admin,
        iat: now,
        exp: now + seconds as i64,
    };
    let key = EncodingKey::from_secret(secret)?;
    Ok(encode(&Header::default(), &claims, &key)?)
}

/// Проверяет подпись и срок токена и возвращает его утверждения.
///
/// # Errors
///
/// Возвращает [`Error::Token`] с причиной отказа: `InvalidSignature`, `ExpiredSignature` и
/// другие.
pub fn verify(token: &str, secret: &[u8]) -> Result<Claims> {
    let key = DecodingKey::from_secret(secret)?;
    let validation = Validation::new(Algorithm::HS256);
    let data = decode::<Claims>(token, &key, &validation)?;
    Ok(data.claims)
}
```

Добавьте в `src/lib.rs` строки `pub mod password;` и `pub mod token;`.

Разберите по строкам:

- `Claims` — четыре утверждения: `sub` (имя), `admin` (право), `iat` (выпуск) и `exp` (срок);
- `Secret::load` — три источника секрета по старшинству: значение переменной `ACCOUNTS_SECRET` (любая строка не короче 32 байт), файл `secret.key` в каталоге данных, а нет его — новый ключ из генератора операционной системы, который тут же сохраняется в этот файл;
- `fill(&mut bytes)` — 32 байта от системы (урок 15.6); в файл они записываются шестнадцатеричным текстом;
- `Debug` для `Secret` написан руками и печатает `Secret([скрыт])`: случайно напечатать секрет в журнал стало невозможно;
- `issue` — `encode` с заголовком по умолчанию (HS256), как в уроке 15.6; `iat` — время выпуска, `exp` — на `seconds` позже;
- `verify` — `decode` с `Validation::new(Algorithm::HS256)`: проверяются подпись и срок.

> **Запомните.** Секрет подписи живёт вне кода: в переменной окружения или в файле, созданном генератором. Потеря секрета означает, что все выданные токены перестали действовать, — это не баг, а свойство: так токены отзывают.

> **Частая ошибка.** Положить `secret.key` в репозиторий вместе с кодом. Каталог данных целиком — `accounts.json` и `secret.key` — в `.gitignore`.

## Этап 6. Аргументы и команды

Аргументы описаны типами, разбор и справка — за `clap` (урок 15.2). Общий параметр один: путь к файлу настроек, он стоит перед подкомандой.

**Файл `src/cli.rs`**

```rust,ignore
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
```

Добавьте в `src/lib.rs` строки `pub mod cli;` и `pub mod app;`.

Разберите по строкам:

- `#[derive(Parser)]` и `#[command(name, version, about)]` — имя программы, версия из манифеста и описание из doc-комментария попадают в `--help`;
- `config: Option<PathBuf>` с `#[arg(short, long, value_name = "ФАЙЛ")]` — необязательный параметр `--config ФАЙЛ` или `-c ФАЙЛ`;
- `#[derive(Subcommand)] enum Command` — каждая команда: вариант с полями-аргументами; doc-комментарии над вариантами и полями `clap` показывает в справке;
- `admin: bool` с `#[arg(long)]` — флаг: `false`, если его не указали (урок 15.2).

Команды выполняет `app.rs`. Здесь главное решение: команда ничего не берёт из окружения сама.

**Файл `src/app.rs`**

```rust,ignore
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
```

Разберите по строкам:

- `Context` — всё, что нужно команде: настройки, секрет, пароль и время. Время — поле, а не вызов часов: тест задаёт его сам;
- `run` — один `match` по командам. Код выхода — обычное значение, а ошибка — через `Result`: неверный пароль не ошибка, а результат `EXIT_DENIED`;
- `LOGIN` — `LazyLock<Regex>` (урок 15.4): выражение компилируется один раз, при первом обращении;
- `add` — проверки идут от дешёвых к дорогим: имя, наличие пароля, его длина, уникальность записи и только потом Argon2;
- `stored` и `required_password` — вместо `unwrap` маленькие помощники: `ok_or_else` и `ok_or` превращают `None` в нужный вариант ошибки;
- `issue_token` берёт `admin` из записи, а не из аргументов: право решает хранилище;
- `verify_token` различает два случая: `Error::Token` — токен плохой, это `EXIT_DENIED`; любая другая ошибка — сбой, `EXIT_FAILURE`;
- `info!`, `debug!` и `warn!` — события с полями (урок 15.3); в полях имя и логические значения, но никогда не пароль и не токен;
- `format_time` — `OffsetDateTime::from_unix_timestamp` и формат `Rfc3339` из крейта `time` (урок 15.4); вне допустимого диапазона — прочерк.

## Этап 7. Корень библиотеки и программа

Корень библиотеки к этому моменту перечисляет все модули и переэкспортирует главное — чтобы пользователю библиотеки не нужно было знать, в каком модуле что лежит.

**Файл `src/lib.rs`**

```rust,ignore
//! Учётные записи небольшого сервиса: библиотека и утилита командной строки.
//!
//! Утилита хранит записи в JSON, пароли — только в виде отпечатков Argon2, выпускает
//! токены доступа JWT и пишет события в журнал. Всё, что нужно команде, собрано в
//! [`Context`], поэтому логика проверяется тестами без терминала.
//!
//! Запуск: `cargo run -- add anna`, `cargo run -- token anna`,
//! `cargo run -- verify <токен>`.

pub mod app;
pub mod cli;
pub mod config;
pub mod error;
pub mod password;
pub mod store;
pub mod token;

pub use app::{Context, run};
pub use cli::{Cli, Command};
pub use config::Config;
pub use error::{Error, Result};
pub use store::{Account, Store};
pub use token::Claims;
```

Программа короткая: собрать контекст из окружения и передать его библиотеке.

**Файл `src/main.rs`**

```rust,ignore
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
```

Разберите по строкам:

- порядок шагов: аргументы, настройки, журнал, секрет, пароль, контекст, команда, код выхода;
- `init_log` — `EnvFilter::try_from_default_env()`: переменная `RUST_LOG` важнее порога из настроек (урок 15.3), а без неё действует поле `log`;
- `read_password` — сначала переменная `ACCOUNTS_PASSWORD`, затем одна строка со ввода. Пароль никогда не является аргументом командной строки: аргументы видны другим процессам и остаются в истории терминала (урок 15.5);
- `needs_password` — ввод запрашивают только команды, которым он нужен: `list` не ждёт ввода;
- `io::stdout().lock()` — стандартный вывод захватывается один раз на весь отчёт;
- `fail` — ошибка печатается в поток ошибок и превращается в код `2`; код `1` зарезервирован для отрицательного результата `check` и `verify`.

> **Частая ошибка.** Настроить журнал до чтения настроек. Порог лежит в файле настроек, а подписчик можно установить только один раз — поэтому сначала `Config::load`, и только потом `init_log`.

## Этап 8. Тесты

Тесты — интеграционные: они пользуются библиотекой так же, как программа. Ни один из них не читает переменные окружения, не ждёт ввода и не пишет в настоящий терминал.

**Файл `tests/accounts.rs`**

```rust,ignore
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
```

Разберите по строкам:

- `TempDir` — каталог с уникальным именем; `Drop` удаляет его в конце теста, а `Deref` до `&Path` позволяет писать `dir.join(..)` (урок 7.2);
- `context` — контекст, в котором Argon2 настроен на 64 КиБ: тесты не ждут десятков миллисекунд на каждый пароль;
- `command` — аргументы разбирает сам `clap`: тесты заодно проверяют описание команд;
- `run` — отчёт команды собирается в `Vec<u8>` и возвращается строкой вместе с кодом выхода.

Что проверяют тесты:

| Тест | Что доказывает |
|---|---|
| `empty_config_gives_defaults`, `config_reads_every_section` | умолчания и чтение всех разделов TOML |
| `config_rejects_wrong_values` | нулевые значения и опечатка в имени поля — ошибки |
| `secret_comes_from_environment_or_is_created_once` | секрет из переменной, из файла и создание файла один раз |
| `add_check_token_and_verify_work_together` | полный цикл: запись, проверка пароля, токен, чтение токена |
| `password_and_login_rules_are_enforced` | короткий пароль, недопустимое имя, отсутствие пароля |
| `logins_are_unique_and_must_exist` | повторное имя и удаление несуществующей записи |
| `list_is_sorted_by_login` | порядок списка не зависит от порядка добавления |
| `grant_and_revoke_change_token_claims` | право из записи попадает в токен |
| `expired_and_foreign_tokens_are_denied` | просроченный токен и токен с чужим секретом |
| `cli_requires_a_command_and_reads_flags` | разбор аргументов и обязательная команда |
| `store_survives_reopening_and_rejects_broken_file` | сохранение, повторное чтение, испорченный файл |

> **Почему так устроено.** Срок токена проверяет `jsonwebtoken` по настоящим часам — на это повлиять нельзя. Поэтому в контексте тестов лежит реальное время `app::now()`: токен живёт 900 секунд и остаётся действующим на протяжении теста. Для просроченного токена время выпуска задано явно — 1 000 секунд с 1970 года.

## Этап 9. Прогон

Первый запуск — в пустом каталоге без файла настроек: работают умолчания, каталог `data` и секрет создаются при первом обращении.

```console
$ cargo run -- add anna --admin
пароль: правильная лошадка
создана запись anna

$ cargo run -- list
anna  да  2026-12-21T15:04:05Z

$ cargo run -- check anna
пароль: неправильная
пароль неверный
$ echo $?
1
```

Строка «пароль:» — приглашение; введённый пароль на экране виден, потому что эхо ввода не отключается (см. задания). Время в списке — ваше. Код выхода в PowerShell возвращает `$LASTEXITCODE`.

Для сценариев пароль удобнее передать переменной окружения. События журнал пишет в поток ошибок, поэтому токен можно сохранить в файл, а событие увидеть на экране:

```console
$ export ACCOUNTS_PASSWORD="правильная лошадка"
$ cargo run -- check anna
пароль верный
$ RUST_LOG=accounts=debug cargo run -- token anna > token.txt
2026-12-21T15:04:05.123456Z DEBUG accounts::app: выпущен токен login="anna"
$ cargo run -- verify "$(cat token.txt)"
имя: anna
администратор: true
действует до: 2026-12-21T15:19:05Z
```

В PowerShell те же шаги выглядят так: `$env:ACCOUNTS_PASSWORD = "правильная лошадка"`, `cargo run -- verify (Get-Content token.txt)`.

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ cargo run -- list
```

Проект засчитан, если первые три команды молчат или заканчиваются строками `test result: ok`, а последняя печатает список. Проверьте руками:

- коды выхода: `check` с неверным паролем и `verify` с исказённым токеном дают `1`; несуществующая запись даёт `2`;
- настройки: `--config нет-файла.toml` даёт ошибку и код `2`; опечатка в имени поля в `accounts.toml` — тоже;
- журнал: без `RUST_LOG` событий уровня `debug` не видно, с `RUST_LOG=accounts=debug` появляется событие выпуска токена;
- секрет: удалите `data/secret.key` и проверьте старый токен — он отклонён; верните файл на место — снова принят;
- файлы: в `data/accounts.json` нет ни пароля, ни секрета, а `password_hash` начинается с `$argon2id$`.

## Справочная реализация

Готовый проект — в папке `project/`: библиотека из восьми модулей, программа командной строки и двенадцать интеграционных тестов. Тесты не читают переменных окружения, не ждут ввода и не выходят в сеть; Argon2 в них настроен на 64 КиБ, чтобы весь набор шёл одну-две секунды.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Записи и настройки | [`serde`](https://docs.rs/serde/latest/serde/) · [`toml`](https://docs.rs/toml/latest/toml/) · [`serde_json`](https://docs.rs/serde_json/latest/serde_json/) |
| Аргументы | [`Parser`](https://docs.rs/clap/latest/clap/trait.Parser.html) · [руководство по `derive`](https://docs.rs/clap/latest/clap/_derive/index.html) |
| Журнал | [`tracing`](https://docs.rs/tracing/latest/tracing/) · [`EnvFilter`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html) |
| Имя, время, номер | [`Regex`](https://docs.rs/regex/latest/regex/struct.Regex.html) · [`OffsetDateTime`](https://docs.rs/time/latest/time/struct.OffsetDateTime.html) · [`Rfc3339`](https://docs.rs/time/latest/time/format_description/well_known/struct.Rfc3339.html) · [`uuid`](https://docs.rs/uuid/latest/uuid/) |
| Пароли | [`PasswordHasher`](https://docs.rs/password-hash/latest/password_hash/trait.PasswordHasher.html) · [`PasswordVerifier`](https://docs.rs/password-hash/latest/password_hash/trait.PasswordVerifier.html) · [OWASP Password Storage Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html) |
| Токены | [`encode`](https://docs.rs/jsonwebtoken/latest/jsonwebtoken/fn.encode.html) · [`Validation`](https://docs.rs/jsonwebtoken/latest/jsonwebtoken/struct.Validation.html) · [`getrandom::fill`](https://docs.rs/getrandom/latest/getrandom/fn.fill.html) |
| Ошибки и код выхода | [`Error::source`](https://doc.rust-lang.org/std/error/trait.Error.html) · [`Result::is_ok_and`](https://doc.rust-lang.org/std/result/enum.Result.html#method.is_ok_and) · [`ExitCode`](https://doc.rust-lang.org/std/process/struct.ExitCode.html) |

## Задания для самостоятельного расширения

1. **Скрытый ввод.** Отключите эхо при вводе пароля с терминала. Подсказка: крейт `rpassword` делает это на всех платформах; приглашение останется вашим.
2. **Права на файлы.** На Unix ставьте `secret.key` и `accounts.json` права только для владельца. Подсказка: `std::os::unix::fs::PermissionsExt` и `fs::set_permissions` — этот код нужен только на Unix, поэтому его отделяют атрибутом `#[cfg(unix)]` (об атрибуте `cfg` — урок 8.2).
3. **Журнал в файл.** Пишите события в файл внутри каталога данных, а на экран — только предупреждения. Подсказка: крейт `tracing-appender` и метод подписчика `with_writer` (урок 15.3).
4. **Ограничение попыток.** После пяти неверных паролей подряд блокируйте `check` на минуту. Подсказка: счётчик и время блокировки — поля записи; сообщение отказа должно совпадать с обычным «пароль неверный», чтобы по ответу нельзя было отличить блокировку.
5. **Смена секрета.** Добавьте команду `rekey`: новый секрет из генератора, все прежние токены перестают действовать. Подсказка: подумайте, что произойдёт с токенами, выданными за минуту до смены, и как сообщить об этом клиентам.
6. **Сервис на gRPC.** Оберните библиотеку сервисом из урока 15.7: схема `accounts.v1` с методами `Check` и `Token`, токен для защищённых методов — в метаданных `authorization`.
7. **Импорт и экспорт.** Добавьте `export` в TOML и `import` из него, с проверкой имён и отказом на повторяющиеся записи. Подсказка: `toml::to_string` и `toml::from_str` (урок 15.1).
