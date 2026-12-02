use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SpanKind {
    Comment,
    Name,
    #[serde(rename = "string")]
    Quoted,
    Text,
}
