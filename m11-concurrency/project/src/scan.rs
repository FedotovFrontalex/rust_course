//! Обход папки и сбор текстовых файлов.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Возвращает все файлы с расширением `.txt` в папке и её подпапках.
///
/// Пути отсортированы, поэтому результат не зависит от порядка, в котором
/// файловая система отдаёт записи.
///
/// # Errors
///
/// Возвращает ошибку, если папку `root` или одну из её подпапок не удаётся прочитать.
pub fn text_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect(root, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect(directory: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "txt") {
            files.push(path);
        }
    }
    Ok(())
}
