use crate::models::{FilePath, Finding};

#[derive(Debug, PartialEq, Eq)]
pub struct FileFindings<'lint> {
    pub path: FilePath,
    pub findings: Vec<Finding<'lint>>,
}
