//! Артефакты релиза: имена архивов под цели (уроки 19.4 и 19.5).

/// Имя архива: `{name}-{version}-{target}.zip`.
pub fn release_asset_name(name: &str, version: &str, target: &str) -> String {
    format!("{name}-{version}-{target}.zip")
}

/// Имена архива под каждую цель, в порядке перечисления.
pub fn asset_names(name: &str, version: &str, targets: &[&str]) -> Vec<String> {
    targets
        .iter()
        .map(|target| release_asset_name(name, version, target))
        .collect()
}
