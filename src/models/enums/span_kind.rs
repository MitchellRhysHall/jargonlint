#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SpanKind {
    Comment,
    Name,
    Quoted,
    Text,
}
