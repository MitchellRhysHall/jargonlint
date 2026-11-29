#[derive(Clone, Copy, Debug)]
pub enum Exit {
    Broken,
    Clean,
    Failed(u8),
    Findings,
}
