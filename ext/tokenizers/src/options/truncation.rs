use tk::TruncationParams;

#[magnus::wrap(class = "Tokenizers::Truncation")]
pub struct Truncation(TruncationParams);

impl Truncation {
    pub(crate) fn params(&self) -> &TruncationParams {
        &self.0
    }
}
