use magnus::{TryConvert, Value};
use tk::{PaddingDirection, PaddingParams, PaddingStrategy};

use crate::RbResult;
use crate::error::err;

#[magnus::wrap(class = "Tokenizers::Padding")]
pub struct Padding(PaddingParams);

impl Padding {
    pub(crate) fn params(&self) -> &PaddingParams {
        &self.0
    }
}

pub struct Direction(PaddingDirection);

impl TryConvert for Direction {
    fn try_convert(ob: Value) -> RbResult<Self> {
        match String::try_convert(ob)?.as_str() {
            "left" => Ok(Self(PaddingDirection::Left)),
            "right" => Ok(Self(PaddingDirection::Right)),
            other => Err(err(format!(
                "padding direction must be \"left\" or \"right\", not {other:?}"
            ))),
        }
    }
}

impl Padding {
    pub fn new(
        direction: Direction,
        pad_id: u32,
        pad_type_id: u8,
        pad_token: String,
        length: Option<usize>,
        pad_to_multiple_of: Option<usize>,
    ) -> Self {
        let mut params = PaddingParams::default();
        params.strategy = length.map_or(PaddingStrategy::BatchLongest, PaddingStrategy::Fixed);
        params.direction = direction.0;
        params.pad_to_multiple_of = pad_to_multiple_of;
        params.pad_id = pad_id;
        params.pad_type_id = pad_type_id;
        params.pad_token = pad_token;
        Self(params)
    }
}
