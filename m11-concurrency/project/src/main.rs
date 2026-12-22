//! Программа `search`: ищет образец в текстовых файлах папки
//! и печатает результат вместе с замером ускорения.

use std::env;
use std::io;
use std::path::Path;
use std::process::ExitCode;

use search::{measure, search_directory};

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let Some([folder, needle]) = arguments.as_slice() else {
        eprintln!("использование: search <папка> <образец>");
        return ExitCode::from(2);
    };

    match run(Path::new(folder), needle) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ошибка: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(folder: &Path, needle: &str) -> io::Result<()> {
    let hits = search_directory(folder, needle, true)?;
    for hit in &hits {
        println!("{}\t{}", hit.path.display(), hit.count);
    }

    let files = hits.len();
    let total: usize = hits.iter().map(|hit| hit.count).sum();
    println!("файлов: {files}, вхождений: {total}");

    let measurement = measure(folder, needle)?;
    println!(
        "по очереди: {} мс, параллельно: {} мс, ускорение: {:.2}",
        measurement.sequential.as_millis(),
        measurement.parallel.as_millis(),
        measurement.speedup()
    );

    Ok(())
}
