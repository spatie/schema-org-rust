use std::fmt;

use serde::{Serialize, Serializer};
use serde_json::{Value, json};

use crate::{CONTEXT, CollectionError, Entity, Graph, JsonLd};

/// One entity described by multiple Schema.org types. Later types win property conflicts.
/// Clones share the component types, including subsequent additions and replacements.
#[derive(Debug, Clone, Default)]
pub struct MultiTypedEntity {
    pub(crate) graph: Graph,
}

impl MultiTypedEntity {
    /// Create an empty multi-typed entity.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a type, rejecting duplicate types.
    ///
    /// # Errors
    /// Returns [`CollectionError::AlreadyExists`] when the type is already present.
    pub fn add<T>(&mut self, node: &Entity<T>) -> Result<&mut Self, CollectionError> {
        self.graph.add(node, Graph::IDENTIFIER_DEFAULT)?;
        Ok(self)
    }

    /// Insert or replace a shared type.
    pub fn set<T>(&mut self, node: &Entity<T>) -> &mut Self {
        self.graph.set(node, Graph::IDENTIFIER_DEFAULT);
        self
    }

    /// Test whether a type is present.
    pub fn has(&self, type_name: &str) -> bool {
        self.graph.has(type_name, Graph::IDENTIFIER_DEFAULT)
    }

    /// Get a shared component type handle.
    ///
    /// # Errors
    /// Returns [`CollectionError::NotFound`] for absent types.
    pub fn get(&self, type_name: &str) -> Result<Entity, CollectionError> {
        self.graph.get(type_name, Graph::IDENTIFIER_DEFAULT)
    }

    /// Get or create a component type.
    ///
    /// # Errors
    /// Returns [`CollectionError::InvalidType`] for unknown vocabulary types.
    pub fn get_or_create(&mut self, type_name: &str) -> Result<Entity, CollectionError> {
        self.graph
            .get_or_create(type_name, Graph::IDENTIFIER_DEFAULT)
    }

    /// Get shared component type handles in insertion order.
    pub fn get_nodes(&self) -> Vec<Entity> {
        self.graph
            .get_nodes()
            .into_iter()
            .map(|(_, node)| node)
            .collect()
    }

    /// Get the Schema.org context.
    pub fn get_context(&self) -> &str {
        CONTEXT
    }

    /// Apply a callback only when the condition is true.
    pub fn when(&mut self, condition: bool, callback: impl FnOnce(&mut Self)) -> &mut Self {
        if condition {
            callback(self);
        }
        self
    }

    /// Set the CSP nonce for script output.
    pub fn set_nonce(&mut self, nonce: impl Into<String>) -> &mut Self {
        self.graph.set_nonce(nonce);
        self
    }
}

impl JsonLd for MultiTypedEntity {
    fn to_value(&self) -> Value {
        let mut result = json!({"@context": CONTEXT, "@type": []});
        let mut types = Vec::new();
        for node in self.get_nodes() {
            types.push(Value::String(node.get_type().into()));
            if let Value::Object(properties) = node.node() {
                for (key, value) in properties {
                    if key != "@type" && key != "@context" {
                        result[&key] = value;
                    }
                }
            }
        }
        result["@type"] = types.into();
        result
    }

    fn nonce(&self) -> String {
        self.graph.nonce()
    }
}

impl Serialize for MultiTypedEntity {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_value().serialize(serializer)
    }
}

impl fmt::Display for MultiTypedEntity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_script())
    }
}
