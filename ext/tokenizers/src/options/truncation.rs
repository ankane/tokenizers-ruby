use magnus::{IntoValue, Ruby, TryConvert, Value};
use tk::{TruncationDirection, TruncationParams, TruncationStrategy};

use crate::RbResult;
use crate::error::err;

#[magnus::wrap(class = "Tokenizers::Truncation")]
pub struct Truncation(TruncationParams);

impl Truncation {
    pub(crate) fn params(&self) -> &TruncationParams {
        &self.0
    }

    pub(crate) fn repr(params: &TruncationParams) -> String {
        format!(
            "#<Tokenizers::Truncation max_length={}, strategy={:?}, direction={:?}>",
            params.max_length,
            params.strategy.as_ref(),
            params.direction.as_ref(),
        )
    }
}

pub struct Strategy(TruncationStrategy);

impl TryConvert for Strategy {
    fn try_convert(ob: Value) -> RbResult<Self> {
        match String::try_convert(ob)?.as_str() {
            "longest_first" => Ok(Self(TruncationStrategy::LongestFirst)),
            "only_first" => Ok(Self(TruncationStrategy::OnlyFirst)),
            "only_second" => Ok(Self(TruncationStrategy::OnlySecond)),
            other => Err(err(format!(
                "truncation strategy must be \"longest_first\", \"only_first\" or \"only_second\", not {other:?}"
            ))),
        }
    }
}

impl IntoValue for Strategy {
    fn into_value_with(self, ruby: &Ruby) -> Value {
        self.0.as_ref().into_value_with(ruby)
    }
}

pub struct Direction(TruncationDirection);

impl TryConvert for Direction {
    fn try_convert(ob: Value) -> RbResult<Self> {
        match String::try_convert(ob)?.as_str() {
            "left" => Ok(Self(TruncationDirection::Left)),
            "right" => Ok(Self(TruncationDirection::Right)),
            other => Err(err(format!(
                "truncation direction must be \"left\" or \"right\", not {other:?}"
            ))),
        }
    }
}

impl IntoValue for Direction {
    fn into_value_with(self, ruby: &Ruby) -> Value {
        self.0.as_ref().into_value_with(ruby)
    }
}

impl Truncation {
    pub fn new(max_length: usize, strategy: Strategy, direction: Direction) -> Self {
        let mut params = TruncationParams::default();
        params.max_length = max_length;
        params.strategy = strategy.0;
        params.direction = direction.0;
        Self(params)
    }

    pub fn max_length(&self) -> usize {
        self.0.max_length
    }

    pub fn strategy(&self) -> Strategy {
        Strategy(self.0.strategy)
    }

    pub fn direction(&self) -> Direction {
        Direction(self.0.direction)
    }

    pub fn inspect(&self) -> String {
        Self::repr(&self.0)
    }
}
