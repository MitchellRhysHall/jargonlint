use clap::ValueEnum;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Compact,
    Stylish,
    Words,
    Unix,
}
