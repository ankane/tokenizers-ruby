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
    // TODO return RArray
    pub fn ids(&self) -> Vec<u32> {
        self.inner.ids().to_vec()
    }
}
