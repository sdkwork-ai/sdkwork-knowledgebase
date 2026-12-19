use serde::{Deserialize, Serialize};

use crate::models::{KnowledgeEngineDescriptor};

/// Registered knowledge Provider implementations in the current runtime.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct KnowledgeEngineProviderCatalog {
    pub providers: Vec<KnowledgeEngineDescriptor>,
}
