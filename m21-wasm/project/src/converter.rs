//! Экспорты wasm-bindgen: числа и строки через границу (уроки 21.3 и 21.4).

use crate::units;
use wasm_bindgen::prelude::*;

/// Конвертация для JS: текст результата или `null` при ошибке
/// (Option через границу — урок 21.3).
#[wasm_bindgen]
pub fn convert_result(value: f64, from: &str, to: &str) -> Option<String> {
    units::convert(value, from, to).ok().map(|result| format!("{result:.4}"))
}
