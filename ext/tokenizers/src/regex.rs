

pub struct Regex {
    pattern: String,
    syntax: String,
}

pub(crate) enum Pattern {
    String(String),
    Regex(Regex),
}
