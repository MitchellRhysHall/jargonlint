use std::sync::LazyLock;

#[derive(Debug)]
pub struct Lazy<Item>(pub LazyLock<Item>);
