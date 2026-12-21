use magnus::{IntoValue, Ruby, TryConvert, Value};
use tk::{PaddingDirection, PaddingParams, PaddingStrategy};

use crate::RbResult;
use crate::error::err;

#[magnus::wrap(class = "Tokenizers::Padding")]
pub struct Padding(PaddingParams);

impl Padding {
    pub(crate) fn params(&self) -> &PaddingParams {
        &self.0
    }

    fn fixed_length(params: &PaddingParams) -> RbResult<Option<usize>> {
        match params.strategy {
            PaddingStrategy::Fixed(length) => Ok(Some(length)),
            PaddingStrategy::BatchLongest => Ok(None),
            ref other => Err(err(format!(
                "the padding strategy {other:?} has no Ruby equivalent"
            ))),
        }
    }

    pub(crate) fn repr(params: &PaddingParams) -> RbResult<String> {
        let length = match Self::fixed_length(params)? {
            Some(length) => length.to_string(),
            None => "nil".to_string(),
        };
        Ok(format!(
            "#<Tokenizers::Padding direction={:?}, pad_id={}, pad_type_id={}, pad_token={:?}, length={}, pad_to_multiple_of={}>",
            params.direction.as_ref(),
            params.pad_id,
            params.pad_type_id,
            params.pad_token,
            length,
            params
                .pad_to_multiple_of
                .map_or("nil".to_string(), |m| m.to_string()),
        ))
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

impl IntoValue for Direction {
    fn into_value_with(self, ruby: &Ruby) -> Value {
        self.0.as_ref().into_value_with(ruby)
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

    pub fn direction(&self) -> Direction {
        Direction(self.0.direction)
    }

    pub fn pad_id(&self) -> u32 {
        self.0.pad_id
    }

    pub fn pad_type_id(&self) -> u8 {
        self.0.pad_type_id
    }

    pub fn pad_token(&self) -> &str {
        &self.0.pad_token
    }

    pub fn length(&self) -> RbResult<Option<usize>> {
        Self::fixed_length(&self.0)
    }

    pub fn pad_to_multiple_of(&self) -> Option<usize> {
        self.0.pad_to_multiple_of
    }

    pub fn inspect(&self) -> RbResult<String> {
        Self::repr(&self.0)
    }
}
