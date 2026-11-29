use core::error::Error;

#[derive(Debug)]
pub struct Cause(pub Box<dyn Error + Send + Sync>);
