use super::FileFindings;
use crate::Format;

#[derive(Debug)]
pub struct Report<'run> {
    pub files: &'run [FileFindings<'run>],
    pub format: Format,
}
