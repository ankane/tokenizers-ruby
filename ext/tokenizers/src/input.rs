use magnus::try_convert::TryConvertOwned;
use magnus::{TryConvert, Value};
use tk::pipeline::{Input, Inputs};

use crate::RbResult;

pub enum RbInput {
    Single(String),
    Pair([String; 2]),
}

impl From<RbInput> for Input {
    fn from(value: RbInput) -> Self {
        match value {
            RbInput::Pair([left, right]) => Input::Pair(left, right),
            RbInput::Single(single) => Input::Single(single),
        }
    }
}

impl From<RbInput> for Inputs {
    fn from(value: RbInput) -> Self {
        Self::Single(value.into())
    }
}

impl TryConvert for RbInput {
    fn try_convert(ob: Value) -> RbResult<Self> {
        if let Ok(pair) = <[String; 2]>::try_convert(ob) {
            Ok(Self::Pair(pair))
        } else {
            Ok(Self::Single(String::try_convert(ob)?))
        }
    }
}

unsafe impl TryConvertOwned for RbInput {}
