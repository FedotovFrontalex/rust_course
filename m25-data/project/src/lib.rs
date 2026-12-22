//! ETL-инструмент: чтение CSV, преобразование, запись JSON.

pub mod extract;
pub mod report;
pub mod transform;

pub use extract::{parse_csv, CsvRow};
pub use report::report_line;
pub use transform::{filter_rows, sort_rows};
