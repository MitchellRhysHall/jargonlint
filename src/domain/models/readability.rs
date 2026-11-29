use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Readability {
    pub files: Vec<String>,
    pub grade: f64,
    pub threshold: usize,
}
