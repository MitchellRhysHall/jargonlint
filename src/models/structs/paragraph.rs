use crate::models::Str;

#[derive(Debug, PartialEq, Eq)]
pub struct Paragraph(pub Vec<(usize, Str)>);
