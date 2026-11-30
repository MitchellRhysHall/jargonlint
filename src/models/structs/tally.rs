use std::collections::HashMap;

#[derive(Debug)]
pub struct Tally<'words>(pub HashMap<&'words str, usize>);
