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
