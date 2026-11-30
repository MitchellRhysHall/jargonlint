use crate::models::FileHits;
use crate::models::Format;

#[derive(Debug)]
pub struct Report<'run> {
    pub files: &'run [FileHits<'run>],
    pub format: Format,
}
