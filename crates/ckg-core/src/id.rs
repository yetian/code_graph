use sha2::{Digest, Sha256};

pub fn generate_id(file_path: &str, node_type: &str, span_start: usize, span_end: usize) -> String {
    let mut hasher = Sha256::new();
    hasher.update(file_path.as_bytes());
    hasher.update(node_type.as_bytes());
    hasher.update(span_start.to_le_bytes());
    hasher.update(span_end.to_le_bytes());
    let result = hasher.finalize();
    hex::encode(&result[..8])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id_deterministic() {
        let id1 = generate_id("src/main.rs", "Function", 10, 50);
        let id2 = generate_id("src/main.rs", "Function", 10, 50);
        assert_eq!(id1, id2);
    }

    #[test]
    fn test_generate_id_different_inputs() {
        let id1 = generate_id("src/main.rs", "Function", 10, 50);
        let id2 = generate_id("src/main.rs", "Class", 10, 50);
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_generate_id_length() {
        let id = generate_id("src/main.rs", "Function", 10, 50);
        assert_eq!(id.len(), 16);
    }
}
