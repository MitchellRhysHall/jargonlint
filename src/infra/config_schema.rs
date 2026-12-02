use core::fmt::Write as _;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::models::{Num, StrBuf};

impl<'de> Deserialize<'de> for Num {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let value = f64::deserialize(deserializer)?;
        let mut text = StrBuf::new();
        write!(text, "{value}").map_err(De::Error::custom)?;
        Self::finite(Some(value), || text.take()).map_err(De::Error::custom)
    }
}
