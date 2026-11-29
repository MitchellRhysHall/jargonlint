use crate::models::{AppError, Rules};

#[derive(Debug)]
pub struct SettingsRepo;

impl SettingsRepo {
    pub const fn defaults() -> &'static str {
        include_str!("../../assets/defaults.toml")
    }

    pub fn rules() -> AppError<Rules> {
        Rules::parse(include_str!("../../assets/rules.toml"))
    }
}
