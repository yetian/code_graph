use crate::schema::{Edge, EdgeType, Node, NodeType, Span};
use rusqlite::{params, Connection};
use std::path::Path;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, rusqlite::Error> {
        let conn = if path.as_os_str().is_empty() {
            Connection::open_in_memory()?
        } else {
            Connection::open(path)?
        };
        let db = Database { conn };
        db.create_tables()?;
        Ok(db)
    }

    fn create_tables(&self) -> Result<(), rusqlite::Error> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                root_path TEXT NOT NULL,
                last_full_build_at INTEGER
            );
            CREATE TABLE IF NOT EXISTS nodes (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                type TEXT NOT NULL,
                name TEXT NOT NULL,
                file TEXT NOT NULL,
                span_start INTEGER NOT NULL,
                span_end INTEGER NOT NULL,
                language TEXT NOT NULL,
                metadata TEXT,
                FOREIGN KEY (project_id) REFERENCES projects(id)
            );
            CREATE TABLE IF NOT EXISTS edges (
                source_id TEXT NOT NULL,
                target_id TEXT NOT NULL,
                edge_type TEXT NOT NULL,
                evidence TEXT,
                PRIMARY KEY (source_id, target_id, edge_type),
                FOREIGN KEY (source_id) REFERENCES nodes(id),
                FOREIGN KEY (target_id) REFERENCES nodes(id)
            );
            CREATE TABLE IF NOT EXISTS file_hashes (
                project_id TEXT NOT NULL,
                file_path TEXT NOT NULL,
                content_hash TEXT NOT NULL,
                last_parsed_at INTEGER NOT NULL,
                PRIMARY KEY (project_id, file_path)
            );
            CREATE INDEX IF NOT EXISTS idx_nodes_type ON nodes(type);
            CREATE INDEX IF NOT EXISTS idx_nodes_file ON nodes(file);
            CREATE INDEX IF NOT EXISTS idx_nodes_name ON nodes(name);
            CREATE INDEX IF NOT EXISTS idx_edges_type ON edges(edge_type);
            CREATE INDEX IF NOT EXISTS idx_edges_source ON edges(source_id);
            CREATE INDEX IF NOT EXISTS idx_edges_target ON edges(target_id);",
        )?;
        Ok(())
    }

    pub fn insert_node(&self, node: &Node) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT OR REPLACE INTO nodes (id, project_id, type, name, file, span_start, span_end, language, metadata)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                node.id,
                node.project_id,
                node.node_type.as_str(),
                node.name,
                node.file,
                node.span.start,
                node.span.end,
                node.language,
                node.metadata
            ],
        )?;
        Ok(())
    }

    pub fn insert_edge(&self, edge: &Edge) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT OR REPLACE INTO edges (source_id, target_id, edge_type, evidence)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                edge.source_id,
                edge.target_id,
                edge.edge_type.as_str(),
                edge.evidence
            ],
        )?;
        Ok(())
    }

    pub fn insert_project(&self, id: &str, root_path: &str) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT OR REPLACE INTO projects (id, root_path, last_full_build_at) VALUES (?1, ?2, unixepoch())",
            params![id, root_path],
        )?;
        Ok(())
    }

    pub fn delete_nodes_by_file(
        &self,
        project_id: &str,
        file_path: &str,
    ) -> Result<usize, rusqlite::Error> {
        self.conn.execute(
            "DELETE FROM nodes WHERE project_id = ?1 AND file = ?2",
            params![project_id, file_path],
        )
    }

    pub fn delete_edges_by_node_ids(
        &self,
        node_ids: &[String],
    ) -> Result<usize, rusqlite::Error> {
        let mut total = 0;
        for id in node_ids {
            total += self.conn.execute(
                "DELETE FROM edges WHERE source_id = ?1 OR target_id = ?1",
                params![id],
            )?;
        }
        Ok(total)
    }

    pub fn query_nodes_by_file(
        &self,
        project_id: &str,
        file_path: &str,
    ) -> Result<Vec<Node>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, type, name, file, span_start, span_end, language, metadata
             FROM nodes WHERE project_id = ?1 AND file = ?2",
        )?;
        let rows = stmt.query_map(params![project_id, file_path], |row| {
            let type_str: String = row.get(2)?;
            let node_type = NodeType::from_str(&type_str).ok_or(
                rusqlite::Error::InvalidColumnType(2, type_str, rusqlite::types::Type::Text),
            )?;
            Ok(Node {
                id: row.get(0)?,
                project_id: row.get(1)?,
                node_type,
                name: row.get(3)?,
                file: row.get(4)?,
                span: Span {
                    start: row.get(5)?,
                    end: row.get(6)?,
                },
                language: row.get(7)?,
                metadata: row.get(8)?,
            })
        })?;
        rows.collect()
    }

    pub fn query_all_nodes(&self, project_id: &str) -> Result<Vec<Node>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, type, name, file, span_start, span_end, language, metadata
             FROM nodes WHERE project_id = ?1",
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            let type_str: String = row.get(2)?;
            let node_type = NodeType::from_str(&type_str).ok_or(
                rusqlite::Error::InvalidColumnType(2, type_str, rusqlite::types::Type::Text),
            )?;
            Ok(Node {
                id: row.get(0)?,
                project_id: row.get(1)?,
                node_type,
                name: row.get(3)?,
                file: row.get(4)?,
                span: Span {
                    start: row.get(5)?,
                    end: row.get(6)?,
                },
                language: row.get(7)?,
                metadata: row.get(8)?,
            })
        })?;
        rows.collect()
    }

    pub fn query_all_edges(&self, project_id: &str) -> Result<Vec<Edge>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT e.source_id, e.target_id, e.edge_type, e.evidence
             FROM edges e
             INNER JOIN nodes n1 ON e.source_id = n1.id
             WHERE n1.project_id = ?1",
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            let type_str: String = row.get(2)?;
            let edge_type = EdgeType::from_str(&type_str).ok_or(
                rusqlite::Error::InvalidColumnType(2, type_str, rusqlite::types::Type::Text),
            )?;
            Ok(Edge {
                source_id: row.get(0)?,
                target_id: row.get(1)?,
                edge_type,
                evidence: row.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn get_file_hash(
        &self,
        project_id: &str,
        file_path: &str,
    ) -> Result<Option<String>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT content_hash FROM file_hashes WHERE project_id = ?1 AND file_path = ?2",
        )?;
        let mut rows = stmt.query(params![project_id, file_path])?;
        match rows.next()? {
            Some(row) => Ok(Some(row.get(0)?)),
            None => Ok(None),
        }
    }

    pub fn set_file_hash(
        &self,
        project_id: &str,
        file_path: &str,
        content_hash: &str,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT OR REPLACE INTO file_hashes (project_id, file_path, content_hash, last_parsed_at)
             VALUES (?1, ?2, ?3, unixepoch())",
            params![project_id, file_path, content_hash],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{EdgeType, NodeType, Span};

    #[test]
    fn test_open_in_memory() {
        let db = Database::open(Path::new(""));
        assert!(db.is_ok());
    }

    #[test]
    fn test_insert_and_query_node() {
        let db = Database::open(Path::new("")).unwrap();
        db.insert_project("proj1", "/tmp/test").unwrap();
        let node = Node {
            id: "abc123".to_string(),
            project_id: "proj1".to_string(),
            node_type: NodeType::Function,
            name: "main".to_string(),
            file: "src/main.rs".to_string(),
            span: Span {
                start: 10,
                end: 50,
            },
            language: "rust".to_string(),
            metadata: None,
        };
        db.insert_node(&node).unwrap();
        let nodes = db.query_nodes_by_file("proj1", "src/main.rs").unwrap();
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].name, "main");
    }

    #[test]
    fn test_insert_and_query_edge() {
        let db = Database::open(Path::new("")).unwrap();
        db.insert_project("proj1", "/tmp/test").unwrap();
        let n1 = Node {
            id: "a".into(),
            project_id: "proj1".into(),
            node_type: NodeType::Function,
            name: "foo".into(),
            file: "a.rs".into(),
            span: Span { start: 0, end: 10 },
            language: "rust".into(),
            metadata: None,
        };
        let n2 = Node {
            id: "b".into(),
            project_id: "proj1".into(),
            node_type: NodeType::Function,
            name: "bar".into(),
            file: "a.rs".into(),
            span: Span {
                start: 20,
                end: 30,
            },
            language: "rust".into(),
            metadata: None,
        };
        db.insert_node(&n1).unwrap();
        db.insert_node(&n2).unwrap();
        let edge = Edge {
            source_id: "a".into(),
            target_id: "b".into(),
            edge_type: EdgeType::CALLS,
            evidence: None,
        };
        db.insert_edge(&edge).unwrap();
        let edges = db.query_all_edges("proj1").unwrap();
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].edge_type, EdgeType::CALLS);
    }

    #[test]
    fn test_file_hash_roundtrip() {
        let db = Database::open(Path::new("")).unwrap();
        db.insert_project("proj1", "/tmp/test").unwrap();
        assert!(db
            .get_file_hash("proj1", "src/main.rs")
            .unwrap()
            .is_none());
        db.set_file_hash("proj1", "src/main.rs", "hash123")
            .unwrap();
        let hash = db.get_file_hash("proj1", "src/main.rs").unwrap();
        assert_eq!(hash.as_deref(), Some("hash123"));
    }
}
