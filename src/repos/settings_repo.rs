use crate::models::{AppError, Builtin, Rules};

#[derive(Debug)]
pub struct SettingsRepo;

impl SettingsRepo {
    pub fn builtin() -> AppError<Builtin> {
        Builtin::parse(Self::defaults())
    }

    pub const fn defaults() -> &'static str {
        include_str!("../../assets/defaults.toml")
    }

    pub fn rules() -> AppError<Rules> {
        Rules::parse(Self::defaults())
    }
}
