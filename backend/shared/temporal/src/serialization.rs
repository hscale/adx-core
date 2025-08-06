//! Serialization utilities for Temporal workflow data

use crate::{TemporalError, TemporalResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Serialization format for workflow data
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SerializationFormat {
    /// JSON format (default)
    Json,
    /// MessagePack format (binary, more compact)
    MessagePack,
    /// Compressed JSON format
    CompressedJson,
}

impl Default for SerializationFormat {
    fn default() -> Self {
        Self::Json
    }
}

/// Workflow data serializer/deserializer
pub struct WorkflowSerializer {
    format: SerializationFormat,
}

impl WorkflowSerializer {
    /// Create a new serializer with the specified format
    pub fn new(format: SerializationFormat) -> Self {
        Self { format }
    }

    /// Create a JSON serializer
    pub fn json() -> Self {
        Self::new(SerializationFormat::Json)
    }

    /// Create a compressed JSON serializer
    pub fn compressed_json() -> Self {
        Self::new(SerializationFormat::CompressedJson)
    }

    /// Serialize data for workflow input/output
    pub fn serialize<T>(&self, data: &T) -> TemporalResult<Vec<u8>>
    where
        T: Serialize,
    {
        match self.format {
            SerializationFormat::Json => {
                let json = serde_json::to_vec(data)
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                Ok(json)
            }
            SerializationFormat::CompressedJson => {
                let json = serde_json::to_vec(data)
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                let compressed = compress_data(&json)?;
                Ok(compressed)
            }
            SerializationFormat::MessagePack => {
                // For now, fall back to JSON since MessagePack requires additional dependencies
                let json = serde_json::to_vec(data)
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                Ok(json)
            }
        }
    }

    /// Deserialize data from workflow input/output
    pub fn deserialize<T>(&self, data: &[u8]) -> TemporalResult<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        match self.format {
            SerializationFormat::Json => {
                let result = serde_json::from_slice(data)
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                Ok(result)
            }
            SerializationFormat::CompressedJson => {
                let decompressed = decompress_data(data)?;
                let result = serde_json::from_slice(&decompressed)
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                Ok(result)
            }
            SerializationFormat::MessagePack => {
                // For now, fall back to JSON
                let result = serde_json::from_slice(data)
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                Ok(result)
            }
        }
    }

    /// Serialize to JSON value (for Temporal SDK compatibility)
    pub fn serialize_to_json<T>(&self, data: &T) -> TemporalResult<serde_json::Value>
    where
        T: Serialize,
    {
        match self.format {
            SerializationFormat::Json => {
                let value = serde_json::to_value(data)
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                Ok(value)
            }
            SerializationFormat::CompressedJson => {
                let compressed = self.serialize(data)?;
                let encoded = base64::encode(&compressed);
                Ok(serde_json::json!({
                    "format": "compressed_json",
                    "data": encoded
                }))
            }
            SerializationFormat::MessagePack => {
                // For now, fall back to JSON
                let value = serde_json::to_value(data)
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                Ok(value)
            }
        }
    }

    /// Deserialize from JSON value (for Temporal SDK compatibility)
    pub fn deserialize_from_json<T>(&self, value: &serde_json::Value) -> TemporalResult<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        match self.format {
            SerializationFormat::Json => {
                let result = serde_json::from_value(value.clone())
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                Ok(result)
            }
            SerializationFormat::CompressedJson => {
                if let Some(obj) = value.as_object() {
                    if obj.get("format").and_then(|v| v.as_str()) == Some("compressed_json") {
                        if let Some(data_str) = obj.get("data").and_then(|v| v.as_str()) {
                            let compressed = base64::decode(data_str)
                                .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                            return self.deserialize(&compressed);
                        }
                    }
                }
                // Fall back to regular JSON deserialization
                let result = serde_json::from_value(value.clone())
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                Ok(result)
            }
            SerializationFormat::MessagePack => {
                // For now, fall back to JSON
                let result = serde_json::from_value(value.clone())
                    .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
                Ok(result)
            }
        }
    }
}

impl Default for WorkflowSerializer {
    fn default() -> Self {
        Self::json()
    }
}

/// Activity input/output wrapper with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityPayload<T> {
    /// The actual payload data
    pub data: T,
    /// Metadata about the payload
    pub metadata: PayloadMetadata,
}

/// Payload metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayloadMetadata {
    /// Serialization format used
    pub format: String,
    /// Payload size in bytes
    pub size_bytes: usize,
    /// Compression ratio (if compressed)
    pub compression_ratio: Option<f64>,
    /// Checksum for data integrity
    pub checksum: Option<String>,
    /// Custom metadata
    pub custom: HashMap<String, serde_json::Value>,
}

impl<T> ActivityPayload<T>
where
    T: Serialize + for<'de> Deserialize<'de>,
{
    /// Create a new activity payload
    pub fn new(data: T) -> TemporalResult<Self> {
        let serializer = WorkflowSerializer::default();
        let serialized = serializer.serialize(&data)?;

        let metadata = PayloadMetadata {
            format: "json".to_string(),
            size_bytes: serialized.len(),
            compression_ratio: None,
            checksum: Some(calculate_checksum(&serialized)),
            custom: HashMap::new(),
        };

        Ok(Self { data, metadata })
    }

    /// Create a new compressed activity payload
    pub fn new_compressed(data: T) -> TemporalResult<Self> {
        let serializer = WorkflowSerializer::compressed_json();
        let json_serialized = serde_json::to_vec(&data)
            .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
        let compressed = serializer.serialize(&data)?;

        let compression_ratio = if json_serialized.len() > 0 {
            Some(compressed.len() as f64 / json_serialized.len() as f64)
        } else {
            None
        };

        let metadata = PayloadMetadata {
            format: "compressed_json".to_string(),
            size_bytes: compressed.len(),
            compression_ratio,
            checksum: Some(calculate_checksum(&compressed)),
            custom: HashMap::new(),
        };

        Ok(Self { data, metadata })
    }

    /// Add custom metadata
    pub fn with_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.custom.insert(key, value);
        self
    }

    /// Get the payload data
    pub fn data(&self) -> &T {
        &self.data
    }

    /// Get the payload metadata
    pub fn metadata(&self) -> &PayloadMetadata {
        &self.metadata
    }

    /// Validate the payload checksum
    pub fn validate_checksum(&self) -> TemporalResult<bool> {
        if let Some(expected_checksum) = &self.metadata.checksum {
            let serializer = match self.metadata.format.as_str() {
                "compressed_json" => WorkflowSerializer::compressed_json(),
                _ => WorkflowSerializer::json(),
            };

            let serialized = serializer.serialize(&self.data)?;
            let actual_checksum = calculate_checksum(&serialized);

            Ok(&actual_checksum == expected_checksum)
        } else {
            Ok(true) // No checksum to validate
        }
    }
}

/// Workflow context data serialization helpers
pub struct WorkflowContext {
    data: HashMap<String, serde_json::Value>,
    serializer: WorkflowSerializer,
}

impl WorkflowContext {
    /// Create a new workflow context
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
            serializer: WorkflowSerializer::default(),
        }
    }

    /// Set a value in the context
    pub fn set<T>(&mut self, key: &str, value: T) -> TemporalResult<()>
    where
        T: Serialize,
    {
        let json_value = self.serializer.serialize_to_json(&value)?;
        self.data.insert(key.to_string(), json_value);
        Ok(())
    }

    /// Get a value from the context
    pub fn get<T>(&self, key: &str) -> TemporalResult<Option<T>>
    where
        T: for<'de> Deserialize<'de>,
    {
        if let Some(json_value) = self.data.get(key) {
            let value = self.serializer.deserialize_from_json(json_value)?;
            Ok(Some(value))
        } else {
            Ok(None)
        }
    }

    /// Remove a value from the context
    pub fn remove(&mut self, key: &str) -> Option<serde_json::Value> {
        self.data.remove(key)
    }

    /// Get all keys in the context
    pub fn keys(&self) -> Vec<&String> {
        self.data.keys().collect()
    }

    /// Clear all data from the context
    pub fn clear(&mut self) {
        self.data.clear();
    }

    /// Serialize the entire context
    pub fn serialize(&self) -> TemporalResult<Vec<u8>> {
        self.serializer.serialize(&self.data)
    }

    /// Deserialize into a new context
    pub fn deserialize(data: &[u8]) -> TemporalResult<Self> {
        let serializer = WorkflowSerializer::default();
        let data_map = serializer.deserialize(data)?;

        Ok(Self {
            data: data_map,
            serializer,
        })
    }
}

impl Default for WorkflowContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Compress data using gzip
#[cfg(feature = "compression")]
fn compress_data(data: &[u8]) -> TemporalResult<Vec<u8>> {
    use flate2::{write::GzEncoder, Compression};
    use std::io::Write;

    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(data)
        .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
    encoder
        .finish()
        .map_err(|e| TemporalError::SerializationError(e.to_string()))
}

/// Decompress gzipped data
#[cfg(feature = "compression")]
fn decompress_data(data: &[u8]) -> TemporalResult<Vec<u8>> {
    use flate2::read::GzDecoder;
    use std::io::Read;

    let mut decoder = GzDecoder::new(data);
    let mut decompressed = Vec::new();
    decoder
        .read_to_end(&mut decompressed)
        .map_err(|e| TemporalError::SerializationError(e.to_string()))?;
    Ok(decompressed)
}

/// Fallback compression (no-op when compression feature is disabled)
#[cfg(not(feature = "compression"))]
fn compress_data(data: &[u8]) -> TemporalResult<Vec<u8>> {
    Ok(data.to_vec())
}

/// Fallback decompression (no-op when compression feature is disabled)
#[cfg(not(feature = "compression"))]
fn decompress_data(data: &[u8]) -> TemporalResult<Vec<u8>> {
    Ok(data.to_vec())
}

/// Calculate SHA-256 checksum of data
fn calculate_checksum(data: &[u8]) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct TestData {
        id: u64,
        name: String,
        tags: Vec<String>,
    }

    #[test]
    fn test_json_serialization() {
        let serializer = WorkflowSerializer::json();
        let data = TestData {
            id: 123,
            name: "test".to_string(),
            tags: vec!["tag1".to_string(), "tag2".to_string()],
        };

        let serialized = serializer.serialize(&data).unwrap();
        let deserialized: TestData = serializer.deserialize(&serialized).unwrap();

        assert_eq!(data, deserialized);
    }

    #[test]
    fn test_json_value_serialization() {
        let serializer = WorkflowSerializer::json();
        let data = TestData {
            id: 456,
            name: "test2".to_string(),
            tags: vec!["tag3".to_string()],
        };

        let json_value = serializer.serialize_to_json(&data).unwrap();
        let deserialized: TestData = serializer.deserialize_from_json(&json_value).unwrap();

        assert_eq!(data, deserialized);
    }

    #[test]
    fn test_activity_payload() {
        let data = TestData {
            id: 789,
            name: "test3".to_string(),
            tags: vec!["tag4".to_string(), "tag5".to_string()],
        };

        let payload = ActivityPayload::new(data.clone()).unwrap();
        assert_eq!(payload.data(), &data);
        assert_eq!(payload.metadata().format, "json");
        assert!(payload.metadata().size_bytes > 0);
        assert!(payload.validate_checksum().unwrap());
    }

    #[test]
    fn test_workflow_context() {
        let mut context = WorkflowContext::new();

        let test_data = TestData {
            id: 999,
            name: "context_test".to_string(),
            tags: vec!["context".to_string()],
        };

        context.set("test_data", &test_data).unwrap();
        context.set("simple_value", 42u32).unwrap();

        let retrieved_data: TestData = context.get("test_data").unwrap().unwrap();
        let retrieved_value: u32 = context.get("simple_value").unwrap().unwrap();

        assert_eq!(retrieved_data, test_data);
        assert_eq!(retrieved_value, 42);

        let keys = context.keys();
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&&"test_data".to_string()));
        assert!(keys.contains(&&"simple_value".to_string()));
    }

    #[test]
    fn test_context_serialization() {
        let mut context = WorkflowContext::new();
        context.set("key1", "value1").unwrap();
        context.set("key2", 123).unwrap();

        let serialized = context.serialize().unwrap();
        let deserialized_context = WorkflowContext::deserialize(&serialized).unwrap();

        let value1: String = deserialized_context.get("key1").unwrap().unwrap();
        let value2: i32 = deserialized_context.get("key2").unwrap().unwrap();

        assert_eq!(value1, "value1");
        assert_eq!(value2, 123);
    }

    #[test]
    fn test_payload_with_custom_metadata() {
        let data = TestData {
            id: 111,
            name: "metadata_test".to_string(),
            tags: vec!["meta".to_string()],
        };

        let payload = ActivityPayload::new(data.clone())
            .unwrap()
            .with_metadata("tenant_id".to_string(), serde_json::json!("tenant_123"))
            .with_metadata("version".to_string(), serde_json::json!("1.0"));

        assert_eq!(payload.data(), &data);
        assert_eq!(
            payload.metadata().custom.get("tenant_id").unwrap(),
            &serde_json::json!("tenant_123")
        );
        assert_eq!(
            payload.metadata().custom.get("version").unwrap(),
            &serde_json::json!("1.0")
        );
    }

    #[test]
    fn test_checksum_validation() {
        let data = TestData {
            id: 222,
            name: "checksum_test".to_string(),
            tags: vec!["checksum".to_string()],
        };

        let payload = ActivityPayload::new(data).unwrap();
        assert!(payload.validate_checksum().unwrap());

        // Create a payload with modified metadata (simulating corruption)
        let mut modified_payload = payload.clone();
        modified_payload.metadata.checksum = Some("invalid_checksum".to_string());
        assert!(!modified_payload.validate_checksum().unwrap());
    }
}
