//! Разбор строки shell: конвейер через `|` и аргументы по пробелам.

#[derive(Debug, PartialEq)]
pub enum ParseError {
    EmptyStage,
}

/// Разбивает строку на стадии конвейера: «cmd a | cmd b» → две стадии.
pub fn split_pipeline(line: &str) -> Result<Vec<Vec<String>>, ParseError> {
    let mut stages = Vec::new();
    for raw in line.split('|') {
        let args: Vec<String> = raw
            .split_whitespace()
            .map(String::from)
            .collect();
        if args.is_empty() {
            return Err(ParseError::EmptyStage);
        }
        stages.push(args);
    }
    if stages.is_empty() {
        return Err(ParseError::EmptyStage);
    }
    Ok(stages)
}

/// Комментарий от команды: всё после `#` вне кавычек игнорируется (упрощение).
pub fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(index) => &line[..index],
        None => line,
    }
}

#[cfg(test)]
#[path = "../tests/parser_tests.rs"]
mod tests;
