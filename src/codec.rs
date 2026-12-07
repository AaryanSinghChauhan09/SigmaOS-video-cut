//! Codec management for media formats
//! Follows: Interface Segregation, Plugin Model

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Codec type
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CodecType {
    Video,
    Audio,
    Image,
}

/// Codec specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Codec {
    pub name: String,
    pub codec_type: CodecType,
    pub extensions: Vec<String>,
}

impl Codec {
    pub fn new(name: String, codec_type: CodecType) -> Self {
        Codec {
            name,
            codec_type,
            extensions: Vec::new(),
        }
    }

    pub fn add_extension(&mut self, ext: String) {
        self.extensions.push(ext);
    }
}

/// Codec registry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodecRegistry {
    codecs: HashMap<String, Codec>,
}

impl CodecRegistry {
    pub fn new() -> Self {
        CodecRegistry {
            codecs: HashMap::new(),
        }
    }

    pub fn register(&mut self, codec: Codec) {
        let name = codec.name.clone();
        self.codecs.insert(name, codec);
    }

    /// Iterate all registered codecs.
    pub fn codecs(&self) -> impl Iterator<Item = &Codec> {
        self.codecs.values()
    }

    pub fn find_by_extension(&self, ext: &str) -> Option<&Codec> {
        self.codecs.values().find(|codec| {
            codec
                .extensions
                .iter()
                .any(|e| e.to_lowercase() == ext.to_lowercase())
        })
    }
}

impl Default for CodecRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl CodecRegistry {
    /// Persist registry as JSON.
    pub fn save_to(&self, path: impl AsRef<std::path::Path>) -> Result<(), String> {
        let data = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, data).map_err(|e| e.to_string())
    }

    /// Load persisted registry.
    pub fn load_from(path: impl AsRef<std::path::Path>) -> Result<Self, String> {
        let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&data).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_codec_registry() {
        let mut registry = CodecRegistry::new();
        let codec = Codec::new("test".to_string(), CodecType::Video);
        registry.register(codec);
        assert!(registry.codecs.contains_key("test"));
    }
}
