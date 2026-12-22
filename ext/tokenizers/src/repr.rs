use tk::vocab::AddedToken;

pub(crate) fn added_token(token: &AddedToken) -> String {
    format!(
        "#<Tokenizers::AddedToken content={}, single_word={}, lstrip={}, rstrip={}, normalized={}, special={}, control={}>",
        tk::str_to_json(&token.content),
        ruby_bool(token.single_word),
        ruby_bool(token.lstrip),
        ruby_bool(token.rstrip),
        ruby_bool(token.normalized),
        ruby_bool(token.special),
        ruby_bool(token.control),
    )
}

fn ruby_bool(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}
