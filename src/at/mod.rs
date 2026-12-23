use serde::Deserialize;

use crate::at::head::AtHead;

pub mod head;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, tag = "value", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum At {
    Head(AtHead),
}
