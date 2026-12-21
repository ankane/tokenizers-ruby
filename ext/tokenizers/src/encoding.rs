use magnus::{RArray, Ruby};
use tk::pipeline;

#[magnus::wrap(class = "Tokenizers::Encoding")]
#[repr(transparent)]
pub struct Encoding {
    pub inner: pipeline::Encoding,
}

impl From<pipeline::Encoding> for Encoding {
    fn from(encoding: pipeline::Encoding) -> Self {
        Self { inner: encoding }
    }
}

impl Encoding {
    pub fn ids(rb: &Ruby, self_: &Self) -> RArray {
        rb.ary_from_iter(self_.inner.ids().iter().copied())
    }
}
