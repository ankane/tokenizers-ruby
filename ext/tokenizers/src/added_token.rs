use tk::vocab::AddedToken as CoreAddedToken;

use crate::repr;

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

    pub fn content(&self) -> &str {
        &self.0.content
    }

    pub fn single_word(&self) -> bool {
        self.0.single_word
    }

    pub fn lstrip(&self) -> bool {
        self.0.lstrip
    }

    pub fn rstrip(&self) -> bool {
        self.0.rstrip
    }

    pub fn normalized(&self) -> bool {
        self.0.normalized
    }

    pub fn special(&self) -> bool {
        self.0.special
    }

    pub fn control(&self) -> bool {
        self.0.control
    }

    pub fn inspect(&self) -> String {
        repr::added_token(&self.0)
    }
}
