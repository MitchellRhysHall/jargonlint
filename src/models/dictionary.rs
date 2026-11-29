use phf::Map;

#[derive(Debug)]
pub struct Dictionary(pub Map<&'static str, u8>);
