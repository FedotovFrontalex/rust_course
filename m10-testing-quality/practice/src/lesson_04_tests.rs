//! Тесты к задачам урока 10.4: свойства на случайных данных
//! и несколько примеров на известных случаях.

use super::*;
use proptest::prelude::*;

#[test]
fn shift_examples() {
    assert_eq!(shift("Ab z!", 3), "De c!");
    assert_eq!(shift("Abc", 27), "Bcd");
    assert_eq!(shift("Привет, мир!", 5), "Привет, мир!");
}

proptest! {
    #[test]
    fn shift_round_trips(text in "[a-zA-Z ,.]{0,40}", offset in 1u8..26) {
        let encoded = shift(&text, offset);
        prop_assert_eq!(shift(&encoded, 26 - offset), text);
    }

    #[test]
    fn shift_keeps_the_length(text in "[a-zA-Z ,.]{0,40}", offset in 0u8..26) {
        prop_assert_eq!(shift(&text, offset).chars().count(), text.chars().count());
    }
}

#[test]
fn add_unique_examples() {
    let mut values = vec![1, 2];
    assert!(add_unique(&mut values, 3));
    assert!(!add_unique(&mut values, 3));
    assert_eq!(values, [1, 2, 3]);
}

proptest! {
    #[test]
    fn add_unique_adds_exactly_once(mut values in proptest::collection::vec(0u32..100, 0..20), value in 0u32..100) {
        let was_there = values.contains(&value);
        let length = values.len();

        prop_assert_eq!(add_unique(&mut values, value), !was_there);
        prop_assert!(values.contains(&value));
        prop_assert_eq!(values.len(), if was_there { length } else { length + 1 });
    }
}

#[test]
fn middle_value_examples() {
    assert_eq!(middle_value(&[]), None);
    assert_eq!(middle_value(&[4]), Some(4));
    assert_eq!(middle_value(&[1, 3, 5, 7]), Some(5));
}

proptest! {
    #[test]
    fn middle_value_stays_between_the_ends(
        mut values in proptest::collection::vec(-1000..1000, 1usize..30),
    ) {
        values.sort();
        let middle = middle_value(&values).expect("список не пуст");
        prop_assert!(values[0] <= middle && middle <= values[values.len() - 1]);
        prop_assert_eq!(middle, values[values.len() / 2]);
    }
}

#[test]
fn slugify_examples() {
    assert_eq!(slugify("Rust для начинающих"), "rust-для-начинающих");
    assert_eq!(slugify(""), "");
}

proptest! {
    #[test]
    fn slug_has_no_spaces_and_no_uppercase(title in "[a-zA-Z0-9 ]{0,40}") {
        let slug = slugify(&title);
        prop_assert!(!slug.contains(' '));
        prop_assert_eq!(&slug, &slug.to_lowercase());
        prop_assert_eq!(slug.chars().count(), title.chars().count());
    }
}

#[test]
fn starred_rle_examples() {
    assert_eq!(rle_encode("aaabb"), "3a2b");
    assert_eq!(rle_encode(""), "");
    assert_eq!(rle_decode("3a2b").as_deref(), Some("aaabb"));
    assert_eq!(rle_decode(""), Some(String::new()));
    assert_eq!(rle_decode("a"), None);
    assert_eq!(rle_decode("10"), None);
    assert_eq!(rle_decode("0a"), None);
    assert_eq!(rle_decode("3a1"), None);
}

proptest! {
    #[test]
    fn starred_rle_round_trips(text in "[a-z]{0,60}") {
        prop_assert_eq!(rle_decode(&rle_encode(&text)), Some(text));
    }

    #[test]
    fn starred_rle_counts_add_up_to_the_length(text in "[a-z]{0,60}") {
        let encoded = rle_encode(&text);
        let mut number = String::new();
        let mut total = 0;
        for character in encoded.chars() {
            if character.is_ascii_digit() {
                number.push(character);
            } else {
                total += number.parse::<usize>().expect("перед буквой стоит число");
                number.clear();
            }
        }
        prop_assert_eq!(total, text.len());
    }
}
