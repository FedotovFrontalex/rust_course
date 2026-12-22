//! План релиза: версии, changelog, артефакты и шаги.

pub mod assets;
pub mod changelog;
pub mod plan;
pub mod version;

pub use assets::{asset_names, release_asset_name};
pub use changelog::changelog_entry;
pub use plan::release_steps;
pub use version::{next_version, tag_for, VersionError};
