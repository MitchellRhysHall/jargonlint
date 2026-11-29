use toml::de::Error;
use toml::{Table, Value};

use crate::models::{AppError, Cause, Config, Rules, RunError, Source};

impl Config {
    pub fn layered(defaults: &str, user: Source) -> AppError<Self> {
        let mut merged: Table = toml::from_str(defaults).map_err(|error| RunError::Builtin {
            source: Cause(Box::new(error)),
        })?;
        let fail = |error: Error, path| RunError::Config {
            path,
            source: Cause(Box::new(error)),
        };
        match toml::from_str::<Table>(&user.text) {
            Ok(top) => merge(&mut merged, top),
            Err(error) => return Err(fail(error, user.path)),
        }
        Value::Table(merged)
            .try_into()
            .map_err(|error| fail(error, user.path))
    }
}

impl Rules {
    pub fn parse(text: &str) -> AppError<Self> {
        toml::from_str(text).map_err(|error| RunError::Builtin {
            source: Cause(Box::new(error)),
        })
    }
}

fn merge(base: &mut Table, top: Table) {
    for (key, value) in top {
        match (base.get_mut(&key), value) {
            (Some(Value::Table(below)), Value::Table(above)) => merge(below, above),
            (Some(slot), value) => *slot = value,
            (None, value) => base.extend([(key, value)]),
        }
    }
}
