use serde::Deserialize;

#[derive(Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct Str(pub String);
