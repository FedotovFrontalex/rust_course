//! Тесты к задачам урока 25.4. «Больше оперативной памяти».

use super::*;

#[test]
fn memory_model_names_modes() {
    assert_eq!(memory_model("all"), "O(файл): всё в RAM");
    assert_eq!(memory_model("stream"), "O(пакет): по частям");
    assert_eq!(memory_model("disk"), "режим не описан");
}

#[test]
fn batches_needed_rounds_up() {
    assert_eq!(batches_needed(1_000_000, 8192), 123);
    assert_eq!(batches_needed(0, 8192), 0);
    assert_eq!(batches_needed(100, 0), 0);
}

#[test]
fn column_memory_multiplies() {
    assert_eq!(column_memory(8192, 8), 65536);
    assert_eq!(column_memory(0, 8), 0);
}

#[test]
fn batch_fits_advises_on_overflow() {
    assert_eq!(batch_fits(280000, 32768), "не влезает: уменьшите пакет");
    assert_eq!(batch_fits(28000, 32768), "влезает");
}

#[test]
fn max_batch_rows_divides_budget() {
    assert_eq!(max_batch_rows(32, 32768), 1024);
    assert_eq!(max_batch_rows(0, 32768), 0);
}
