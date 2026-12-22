//! Извлечение: парсер CSV-строк без зависимостей (уроки 25.3 и 23.2).

#[derive(Debug, PartialEq)]
pub struct CsvRow {
    pub name: String,
    pub age: u32,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    BadFieldCount,
    BadAge,
}

/// Разбор CSV-строки: «имя,возраст» → `CsvRow`.
pub fn parse_csv(line: &str) -> Result<CsvRow, ParseError> {
    let parts: Vec<&str> = line.split(',').collect();
    if parts.len() != 2 {
        return Err(ParseError::BadFieldCount);
    }
    let age = parts[1]
        .trim()
        .parse::<u32>()
        .map_err(|_| ParseError::BadAge)?;
    Ok(CsvRow {
        name: parts[0].trim().to_string(),
        age,
    })
}

/// Разбор всего файла: строки через `\n`, заголовок пропускается.
pub fn parse_csv_lines(text: &str) -> Result<Vec<CsvRow>, ParseError> {
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if index == 0 || line.trim().is_empty() {
            continue; // заголовок и пустые строки
        }
        rows.push(parse_csv(line)?);
    }
    Ok(rows)
}

#[cfg(test)]
#[path = "../tests/extract_tests.rs"]
mod tests;
