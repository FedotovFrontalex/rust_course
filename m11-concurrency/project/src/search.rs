//! Поиск по списку файлов двумя способами и замер ускорения.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rayon::prelude::*;

use crate::matching::count;
use crate::scan::text_files;

/// Итог поиска в одном файле.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Путь к файлу.
    pub path: PathBuf,
    /// Число вхождений образца.
    pub count: usize,
}

/// Время поиска по очереди и пулом потоков.
#[derive(Clone, Copy, Debug)]
pub struct Measurement {
    /// Время последовательного поиска.
    pub sequential: Duration,
    /// Время параллельного поиска.
    pub parallel: Duration,
}

impl Measurement {
    /// Во сколько раз параллельный поиск быстрее последовательного.
    pub fn speedup(&self) -> f64 {
        self.sequential.as_secs_f64() / self.parallel.as_secs_f64()
    }
}

/// Ищет `needle` во всех текстовых файлах папки `root`.
///
/// Результат отсортирован по пути к файлу. При `parallel`, равном `false`,
/// файлы читаются по очереди; иначе — пулом потоков Rayon.
///
/// # Errors
///
/// Возвращает ошибку, если папку, одну из её подпапок или один из файлов
/// не удаётся прочитать.
pub fn search_directory(root: &Path, needle: &str, parallel: bool) -> io::Result<Vec<Hit>> {
    let files = text_files(root)?;
    if parallel {
        parallel_hits(&files, needle)
    } else {
        sequential_hits(&files, needle)
    }
}

/// Выполняет поиск обоими способами и возвращает время каждого.
///
/// # Errors
///
/// Возвращает ошибку, если папку, одну из её подпапок или один из файлов
/// не удаётся прочитать.
pub fn measure(root: &Path, needle: &str) -> io::Result<Measurement> {
    let files = text_files(root)?;

    let started = Instant::now();
    sequential_hits(&files, needle)?;
    let sequential = started.elapsed();

    let started = Instant::now();
    parallel_hits(&files, needle)?;
    let parallel = started.elapsed();

    Ok(Measurement {
        sequential,
        parallel,
    })
}

fn sequential_hits(files: &[PathBuf], needle: &str) -> io::Result<Vec<Hit>> {
    files.iter().map(|path| count_in_file(path, needle)).collect()
}

fn parallel_hits(files: &[PathBuf], needle: &str) -> io::Result<Vec<Hit>> {
    files.par_iter().map(|path| count_in_file(path, needle)).collect()
}

fn count_in_file(path: &Path, needle: &str) -> io::Result<Hit> {
    let text = fs::read_to_string(path)?;
    Ok(Hit {
        path: path.to_path_buf(),
        count: count(&text, needle),
    })
}
