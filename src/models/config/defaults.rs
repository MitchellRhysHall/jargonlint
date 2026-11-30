use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct Defaults<Section> {
    pub rules: Section,
}
