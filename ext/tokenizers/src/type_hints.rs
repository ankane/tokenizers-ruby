use magnus::{TryConvert, Value};

use crate::RbResult;

pub enum TokenIds {
    Copied(Vec<u32>),
}

impl TryConvert for TokenIds {
    fn try_convert(ob: Value) -> RbResult<Self> {
        Ok(Self::Copied(Vec::<u32>::try_convert(ob)?))
    }
}

impl TokenIds {
    pub fn as_slice(&self) -> &[u32] {
        match self {
            Self::Copied(ids) => ids,
        }
    }
}
