use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use crate::JsonObject;

#[derive(Clone)]
pub(crate) enum ComponentSpec {
    Single(Arc<SingleSpec>),
    Sequence(Arc<SequenceSpec>),
}

impl ComponentSpec {
    pub(crate) fn single(json: JsonObject) -> Self {
        Self::Single(Arc::new(SingleSpec::new(json)))
    }

    pub(crate) fn from_json(items_key: Option<&'static str>, json: JsonObject) -> Self {
        if let Some(items_key) = items_key
            && is_sequence(&json)
            && let Some(items) = sequence_items(items_key, &json)
        {
            return Self::Sequence(Arc::new(SequenceSpec::new(items_key, items)));
        }
        Self::single(json)
    }

    pub(crate) fn json(&self) -> Arc<JsonObject> {
        match self {
            Self::Single(single) => single.json(),
            Self::Sequence(sequence) => Arc::new(sequence.json()),
        }
    }

    pub(crate) fn deep_clone(&self) -> Self {
        match self {
            Self::Single(single) => Self::Single(Arc::new(single.deep_clone())),
            Self::Sequence(sequence) => Self::Sequence(Arc::new(sequence.deep_clone())),
        }
    }
}

fn sequence_items(items_key: &str, json: &JsonObject) -> Option<Vec<Arc<SingleSpec>>> {
    let Value::Array(values) = json.get(items_key)? else {
        return None;
    };
    let mut items = Vec::with_capacity(values.len());
    for value in values {
        let item = value.as_object()?;
        if is_sequence(item) {
            items.extend(sequence_items(items_key, item)?);
        } else {
            items.push(Arc::new(SingleSpec::new(item.clone())));
        }
    }
    Some(items)
}

fn is_sequence(json: &JsonObject) -> bool {
    json.get("type").and_then(Value::as_str) == Some("Sequence")
}

pub(crate) struct SingleSpec {
    json: Mutex<Arc<JsonObject>>,
}

impl SingleSpec {
    fn new(json: JsonObject) -> Self {
        Self {
            json: Mutex::new(Arc::new(json)),
        }
    }

    fn deep_clone(&self) -> Self {
        Self {
            json: Mutex::new(self.json()),
        }
    }

    fn json(&self) -> Arc<JsonObject> {
        self.lock_json().clone()
    }

    fn lock_json(&self) -> MutexGuard<'_, Arc<JsonObject>> {
        self.json.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub(crate) struct SequenceSpec {
    items_key: &'static str,
    items: Mutex<Vec<Arc<SingleSpec>>>,
}

impl SequenceSpec {
    pub(crate) fn new(items_key: &'static str, items: Vec<Arc<SingleSpec>>) -> Self {
        Self {
            items_key,
            items: Mutex::new(items),
        }
    }

    fn deep_clone(&self) -> Self {
        let items: Vec<Arc<SingleSpec>> = self
            .lock_items()
            .iter()
            .map(|item| Arc::new(item.deep_clone()))
            .collect();
        Self::new(self.items_key, items)
    }

    fn json(&self) -> JsonObject {
        let items: Vec<Value> = self
            .lock_items()
            .iter()
            .map(|item| Value::Object(Arc::unwrap_or_clone(item.json())))
            .collect();
        let mut json = JsonObject::new();
        json.insert("type".to_owned(), "Sequence".into());
        json.insert(self.items_key.to_owned(), items.into());
        json
    }

    fn lock_items(&self) -> MutexGuard<'_, Vec<Arc<SingleSpec>>> {
        self.items.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
