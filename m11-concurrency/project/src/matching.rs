//! Подсчёт вхождений образца в тексте.

/// Возвращает число непересекающихся вхождений `needle` в `text`.
///
/// Пустой образец не встречается ни разу.
///
/// # Examples
///
/// ```
/// use search::matching::count;
///
/// assert_eq!(count("банан ананас", "ан"), 4);
/// assert_eq!(count("банан ананас", ""), 0);
/// ```
pub fn count(text: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    text.match_indices(needle).count()
}

#[cfg(test)]
mod tests {
    use super::count;

    #[test]
    fn matches_do_not_overlap() {
        assert_eq!(count("ааа", "аа"), 1);
    }

    #[test]
    fn letters_outside_ascii_are_counted() {
        assert_eq!(count("ёжик ёж", "ёж"), 2);
    }
}
