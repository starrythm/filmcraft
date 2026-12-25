//! A second document kept inside a project by the app FilmCraft is embedded in. It is saved,
//! auto-saved, recovered and undone with the project; FilmCraft never looks inside.

use std::any::Any;
use std::fmt::Debug;
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

/// Paths of media that the embedding app draws. They name no file on disk.
pub const HOSTED_MEDIA: &str = "prae://";

pub trait AttachedDocument: Any + Debug + Send + Sync {
    fn to_json(&self) -> Value;
    fn as_any(&self) -> &dyn Any;
}

/// As a project file holds it, until the app reads it.
impl AttachedDocument for Value {
    fn to_json(&self) -> Value {
        self.clone()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Shared, so undo snapshots don't copy it, and written out only when the project is.
#[derive(Clone, Debug)]
pub struct Attached(pub Arc<dyn AttachedDocument>);

impl PartialEq for Attached {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.to_json() == other.0.to_json()
    }
}

impl Serialize for Attached {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.to_json().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Attached {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self(Arc::new(Value::deserialize(deserializer)?)))
    }
}
