use crate::models::FileFindings;
use crate::models::Format;

#[derive(Debug)]
pub struct Report<'run> {
    pub files: &'run [FileFindings<'run>],
    pub format: Format,
}
