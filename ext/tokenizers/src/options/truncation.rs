use tk::TruncationParams;

#[magnus::wrap(class = "Tokenizers::Truncation")]
pub struct Truncation(TruncationParams);
