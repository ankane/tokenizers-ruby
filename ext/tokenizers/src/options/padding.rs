use tk::PaddingParams;

#[magnus::wrap(class = "Tokenizers::Padding")]
pub struct Padding(PaddingParams);
