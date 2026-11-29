use ignore::overrides::Override;

#[derive(Debug)]
pub struct Prose {
    pub files: Override,
    pub grade: f64,
    pub threshold: usize,
}
