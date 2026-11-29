use std::collections::HashMap;

#[derive(Debug)]
pub struct Dictionary(pub HashMap<&'static str, usize>);
