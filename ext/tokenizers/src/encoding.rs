use std::sync::OnceLock;

use magnus::{RArray, Ruby};
use tk::pipeline;

#[magnus::wrap(class = "Tokenizers::Encoding")]
pub struct Encoding {
    inner: pipeline::Encoding,
    type_ids: OnceLock<Vec<u32>>,
    attention_mask: OnceLock<Vec<u32>>,
}

impl From<pipeline::Encoding> for Encoding {
    fn from(encoding: pipeline::Encoding) -> Self {
        Self {
            inner: encoding,
            type_ids: OnceLock::new(),
            attention_mask: OnceLock::new(),
        }
    }
}

impl Encoding {
    pub fn ids(rb: &Ruby, self_: &Self) -> RArray {
        rb.ary_from_iter(self_.inner.ids().iter().copied())
    }

    pub fn type_ids(rb: &Ruby, self_: &Self) -> RArray {
        rb.ary_from_iter(
            self_
                .type_ids
                .get_or_init(|| {
                    if let Some(inner) = self_.inner.type_ids() {
                        bytes_slice_to_u32(inner)
                    } else {
                        vec![0; self_.inner.len()]
                    }
                })
                .iter()
                .copied(),
        )
    }

    pub fn attention_mask(rb: &Ruby, self_: &Self) -> RArray {
        rb.ary_from_iter(
            self_
                .attention_mask
                .get_or_init(|| {
                    if let Some(inner) = self_.inner.attention_mask() {
                        bytes_slice_to_u32(inner)
                    } else {
                        vec![1; self_.inner.len()]
                    }
                })
                .iter()
                .copied(),
        )
    }

    pub fn inspect(rb: &Ruby, self_: &Self) -> String {
        format!(
            "#<Tokenizers::Encoding ids={:?}, type_ids={:?}, attention_mask={:?}>",
            Self::ids(rb, self_),
            Self::type_ids(rb, self_),
            Self::attention_mask(rb, self_)
        )
    }
}

fn bytes_slice_to_u32(slice: &[u8]) -> Vec<u32> {
    slice.iter().map(|&byte| byte as u32).collect()
}
