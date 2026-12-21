use std::collections::HashMap;

use serde_json::Value;

#[derive(Clone)]
pub(crate) struct AddedTokensSpec {
    entries: Value,
    position_by_content: HashMap<String, usize>,
    next_sort_key: u64,
}

impl AddedTokensSpec {
    pub(crate) fn new(entries: Vec<Value>) -> Self {
        let mut position_by_content = HashMap::new();
        let mut next_sort_key = 0;
        for (position, entry) in entries.iter().enumerate() {
            if let Some(content) = entry["content"].as_str() {
                position_by_content
                    .entry(content.to_owned())
                    .or_insert(position);
            }
            if let Some(id) = entry["id"].as_u64() {
                next_sort_key = next_sort_key.max(id.saturating_add(1));
            }
        }
        Self {
            entries: Value::Array(entries),
            position_by_content,
            next_sort_key,
        }
    }

    pub(crate) fn json(&self) -> &Value {
        &self.entries
    }
}
