//! Тесты к задачам урока 23.3. «Отображение файлов в память».

use super::*;

#[test]
fn page_count_rounds_up() {
    assert_eq!(page_count(4096, 4096), 1);
    assert_eq!(page_count(4097, 4096), 2);
    assert_eq!(page_count(100, 0), 0);
}

#[test]
fn map_mode_covers_three_modes() {
    assert_eq!(map_mode(false, false), "read-only");
    assert_eq!(map_mode(true, true), "write-shared");
    assert_eq!(map_mode(true, false), "write-private (COW)");
    assert_eq!(map_mode(false, true), "read-only");
}

#[test]
fn cow_visible_keeps_original() {
    assert_eq!(cow_visible(false), "оригинал");
    assert_eq!(cow_visible(true), "оригинал");
}

#[test]
fn access_choice_prefers_mmap_for_random() {
    assert_eq!(access_choice(4096, true), "mmap");
    assert_eq!(access_choice(1, false), "read с буфером");
    assert_eq!(access_choice(4096, false), "read с буфером");
    assert_eq!(access_choice(1, true), "read с буфером");
}

#[test]
fn dirty_pages_deduplicates() {
    let writes = [0, 100, 4200, 4300, 9000];
    assert_eq!(dirty_pages(&writes, 4096), 3);
    assert_eq!(dirty_pages(&[], 4096), 0);
    assert_eq!(dirty_pages(&[0], 0), 0);
}
