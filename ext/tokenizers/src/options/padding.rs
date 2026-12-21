use tk::PaddingParams;

#[magnus::wrap(class = "Tokenizers::Padding")]
pub struct Padding(PaddingParams);

impl Padding {
    pub(crate) fn params(&self) -> &PaddingParams {
        &self.0
    }
}
