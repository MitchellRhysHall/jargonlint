use core::num::NonZeroU8;

use toml::de::Error;
use toml::{Table, Value};

use garde::Validate as _;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::infra::config_check::ConfigCheck;
use crate::models::{AppError, Builtin, Cause, Config, Rules, RunError, Source};

impl Builtin {
    pub fn parse(defaults: &str) -> AppError<Self> {
        section(defaults)
    }
}

impl Config {
    pub fn check(&self) -> AppError<()> {
        ConfigCheck::from(self)
            .validate()
            .map_err(|report| RunError::Invalid {
                source: Cause(Box::new(report)),
            })
    }

    pub fn layered(defaults: &str, user: Source) -> AppError<(Self, Source)> {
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
        match Value::Table(merged).try_into::<Self>() {
            Ok(config) if config.rules.exit_failed <= NonZeroU8::MIN.get() => {
                Err(RunError::ExitFailed {
                    path: user.path,
                    code: config.rules.exit_failed,
                })
            }
            Ok(config) => Ok((config, user)),
            Err(error) => Err(fail(error, user.path)),
        }
    }
}

#[derive(Deserialize)]
struct Defaults<Section> {
    rules: Section,
}

impl Rules {
    pub fn parse(defaults: &str) -> AppError<Self> {
        section(defaults)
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

fn section<Section>(defaults: &str) -> AppError<Section>
where
    Section: DeserializeOwned,
{
    toml::from_str::<Defaults<Section>>(defaults)
        .map(|defaults| defaults.rules)
        .map_err(|error| RunError::Builtin {
            source: Cause(Box::new(error)),
        })
}
