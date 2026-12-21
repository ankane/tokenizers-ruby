use tk::vocab::AddedToken as CoreAddedToken;

#[magnus::wrap(class = "Tokenizers::AddedToken")]
pub struct AddedToken(CoreAddedToken);

impl From<CoreAddedToken> for AddedToken {
    fn from(token: CoreAddedToken) -> Self {
        Self(token)
    }
}

impl AddedToken {
    pub fn new(
        content: String,
        single_word: bool,
        lstrip: bool,
        rstrip: bool,
        normalized: Option<bool>,
        special: bool,
        control: bool,
    ) -> Self {
        let mut token = CoreAddedToken::default();
        token.content = content;
        token.single_word = single_word;
        token.lstrip = lstrip;
        token.rstrip = rstrip;
        token.normalized = normalized.unwrap_or(!special);
        token.special = special;
        token.control = control;
        token.into()
    }
}
