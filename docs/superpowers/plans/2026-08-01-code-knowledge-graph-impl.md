# Code Knowledge Graph Engine (ckg) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a high-performance, 100% deterministic Code Knowledge Graph engine in Rust that extracts AST, data-flow, and cross-polyglot API contracts without any LLM API calls at runtime.

**Architecture:** Layered monolith Rust workspace with 6 crates under a single virtual manifest. Zero IPC, performance-guaranteed. Tree-sitter for AST extraction, petgraph for in-memory graph, SQLite for persistence, regex-automata + Trie for deterministic cross-language matching, hand-written Cypher subset interpreter for queries.

**Tech Stack:** Rust, Tree-sitter (tree-sitter + tree-sitter-{typescript,go,python,java}), petgraph, rusqlite, regex-automata, clap (CLI), serde + serde_json

## Global Constraints

- **Zero Hallucination:** 0 LLM API calls at runtime. Every edge has AST or data-flow evidence.
- **Zero Cost:** No token spend. All computation runs locally in Rust.
- **Ultra-Fast:** Single file parse < 5ms, full build (100k LOC) < 2s, incremental update < 50ms.
- **ID Strategy:** Content-addressable: `sha256(file_path + node_type + span_start + span_end)` truncated to 16 hex chars.
- **Languages:** TS/JS, Go, Python, Java — all Phase 1.
- **Deterministic Matching:** Only W=1.0 matches generate `CALLS_REMOTE_API` edges. Ambiguity → no edge.
- **Compatibility:** Graph is functional on any project type (monolingual, no-HTTP, pure frontend/backend, full-stack).

## File Structure

```
code_graph/
├── Cargo.toml                    — Virtual workspace manifest
├── crates/
│   ├── ckg-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs            — Re-exports
│   │       ├── schema.rs         — Node/Edge enums, all domain types
│   │       ├── id.rs             — Content-addressable ID generation
│   │       ├── language.rs       — Language enum + file extension mapping
│   │       └── db.rs             — SQLite schema, CRUD operations, dual-write types
│   ├── ckg-parser/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs            — Re-exports + ExtractorRegistry
│   │       ├── extractor.rs      — LanguageExtractor trait
│   │       ├── typescript.rs     — TS/JS endpoint source extraction
│   │       ├── go.rs             — Go endpoint sink extraction
│   │       ├── python.rs         — Python endpoint sink extraction
│   │       └── java.rs           — Java endpoint sink extraction
│   ├── ckg-analysis/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs            — Re-exports
│   │       ├── constant_prop.rs  — Intra-function constant propagation
│   │       ├── url_norm.rs       — URL path normalization to regex
│   │       └── backward_slice.rs — Backward data-flow slicing (2-level max)
│   ├── ckg-matcher/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs            — Re-exports
│   │       ├── trie.rs           — Trie prefix index for URL filtering
│   │       ├── regex_match.rs    — Regex automata bipartite matching
│   │       └── engine.rs         — Full matching pipeline (method filter → trie → regex)
│   ├── ckg-graph/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs            — Re-exports
│   │       ├── graph.rs          — petgraph in-memory graph + dual-write
│   │       ├── builder.rs        — Full graph build orchestration
│   │       └── cypher/
│   │           ├── mod.rs        — Cypher engine re-exports
│   │           ├── lexer.rs      — Tokenizer
│   │           ├── parser.rs     — Recursive-descent parser → AST
│   │           ├── ast.rs        — Cypher AST types
│   │           └── executor.rs   — AST → petgraph BFS/DFS execution
│   ├── ckg-cli/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── main.rs           — clap CLI entry point
│   └── ckg-lib/
│       ├── Cargo.toml
│       └── src/
│           └── lib.rs            — Public crate API
└── tests/
    ├── fixtures/                 — Fixture code per language
    │   ├── ts/api_calls.ts
    │   ├── go/routes.go
    │   ├── python/app.py
    │   └── java/Controller.java
    └── integration/
        └── full_stack_test.rs    — End-to-end integration tests
```

---

### Task 1: Workspace Setup + ckg-core (Schema, Types, ID Generation, SQLite)

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `crates/ckg-core/Cargo.toml`
- Create: `crates/ckg-core/src/lib.rs`
- Create: `crates/ckg-core/src/schema.rs`
- Create: `crates/ckg-core/src/id.rs`
- Create: `crates/ckg-core/src/language.rs`
- Create: `crates/ckg-core/src/db.rs`

**Interfaces:**
- Consumes: None (foundational crate)
- Produces:
  - `schema.rs`: `NodeType` enum (`Class`, `Function`, `EndpointSource`, `EndpointSink`, `Module`), `EdgeType` enum (`CALLS`, `CONTAINS`, `EXTENDS`, `IMPORTS`, `CALLS_REMOTE_API`), `Node` struct, `Edge` struct, `EndpointSource` struct, `EndpointSink` struct, `HttpMethod` enum (`GET`, `POST`, `PUT`, `DELETE`, `PATCH`), `Span` struct, `Symbol` enum, `CallEdge` struct, `CrossLanguageEdge` struct, `MatchEvidence` struct
  - `id.rs`: `fn generate_id(file_path: &str, node_type: &str, span_start: usize, span_end: usize) -> String`
  - `language.rs`: `Language` enum (`TypeScript`, `JavaScript`, `Go`, `Python`, `Java`), `fn from_extension(ext: &str) -> Option<Language>`
  - `db.rs`: `Database` struct with `open(path)`, `create_tables()`, `insert_node()`, `insert_edge()`, `query_nodes_by_file()`, `query_edges_by_node()`, `delete_nodes_by_file()`, `delete_edges_by_node_ids()`, `get_file_hash()`, `set_file_hash()`, `insert_project()`, `query_all_nodes()`, `query_all_edges()`

- [ ] **Step 1: Create workspace root Cargo.toml**

```toml
[workspace]
resolver = "2"
members = [
    "crates/ckg-core",
    "crates/ckg-parser",
    "crates/ckg-analysis",
    "crates/ckg-matcher",
    "crates/ckg-graph",
    "crates/ckg-cli",
    "crates/ckg-lib",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT"

[workspace.dependencies]
sha2 = "0.10"
hex = "0.4"
rusqlite = { version = "0.31", features = ["bundled"] }
petgraph = "0.6"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
regex = "1"
regex-automata = "0.4"
tree-sitter = "0.24"
tree-sitter-typescript = "0.23"
tree-sitter-go = "0.23"
tree-sitter-python = "0.23"
tree-sitter-java = "0.23"
clap = { version = "4", features = ["derive"] }
```

- [ ] **Step 2: Create ckg-core/Cargo.toml**

```toml
[package]
name = "ckg-core"
version.workspace = true
edition.workspace = true

[dependencies]
sha2.workspace = true
hex.workspace = true
rusqlite.workspace = true
serde.workspace = true
serde_json.workspace = true
```

- [ ] **Step 3: Write schema.rs**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NodeType {
    Class,
    Function,
    EndpointSource,
    EndpointSink,
    Module,
}

impl NodeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            NodeType::Class => "Class",
            NodeType::Function => "Function",
            NodeType::EndpointSource => "EndpointSource",
            NodeType::EndpointSink => "EndpointSink",
            NodeType::Module => "Module",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Class" => Some(NodeType::Class),
            "Function" => Some(NodeType::Function),
            "EndpointSource" => Some(NodeType::EndpointSource),
            "EndpointSink" => Some(NodeType::EndpointSink),
            "Module" => Some(NodeType::Module),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EdgeType {
    CALLS,
    CONTAINS,
    EXTENDS,
    IMPORTS,
    CALLS_REMOTE_API,
}

impl EdgeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EdgeType::CALLS => "CALLS",
            EdgeType::CONTAINS => "CONTAINS",
            EdgeType::EXTENDS => "EXTENDS",
            EdgeType::IMPORTS => "IMPORTS",
            EdgeType::CALLS_REMOTE_API => "CALLS_REMOTE_API",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "CALLS" => Some(EdgeType::CALLS),
            "CONTAINS" => Some(EdgeType::CONTAINS),
            "EXTENDS" => Some(EdgeType::EXTENDS),
            "IMPORTS" => Some(EdgeType::IMPORTS),
            "CALLS_REMOTE_API" => Some(EdgeType::CALLS_REMOTE_API),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub project_id: String,
    pub node_type: NodeType,
    pub name: String,
    pub file: String,
    pub span: Span,
    pub language: String,
    pub metadata: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub source_id: String,
    pub target_id: String,
    pub edge_type: EdgeType,
    pub evidence: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndpointSource {
    pub id: String,
    pub method: HttpMethod,
    pub url_pattern: String,
    pub file: String,
    pub span: Span,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndpointSink {
    pub id: String,
    pub method: HttpMethod,
    pub url_pattern: String,
    pub file: String,
    pub span: Span,
    pub language: String,
    pub handler_fn: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallEdge {
    pub caller_id: String,
    pub callee_name: String,
    pub call_site: Span,
    pub file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchEvidence {
    pub source_url_regex: String,
    pub sink_url_regex: String,
    pub matched_prefix: String,
    pub method: HttpMethod,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossLanguageEdge {
    pub source: String,
    pub sink: String,
    pub evidence: MatchEvidence,
}

pub enum Symbol {
    Class(Node),
    Function(Node),
}
```

- [ ] **Step 4: Write id.rs with tests**

```rust
use sha2::{Sha256, Digest};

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
```

- [ ] **Step 5: Write language.rs with tests**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    TypeScript,
    JavaScript,
    Go,
    Python,
    Java,
}

impl Language {
    pub fn from_extension(ext: &str) -> Option<Language> {
        match ext {
            "ts" | "tsx" => Some(Language::TypeScript),
            "js" | "jsx" => Some(Language::JavaScript),
            "go" => Some(Language::Go),
            "py" => Some(Language::Python),
            "java" => Some(Language::Java),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Language::TypeScript => "typescript",
            Language::JavaScript => "javascript",
            Language::Go => "go",
            Language::Python => "python",
            Language::Java => "java",
        }
    }

    pub fn from_str(s: &str) -> Option<Language> {
        match s {
            "typescript" => Some(Language::TypeScript),
            "javascript" => Some(Language::JavaScript),
            "go" => Some(Language::Go),
            "python" => Some(Language::Python),
            "java" => Some(Language::Java),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_extension() {
        assert_eq!(Language::from_extension("ts"), Some(Language::TypeScript));
        assert_eq!(Language::from_extension("go"), Some(Language::Go));
        assert_eq!(Language::from_extension("py"), Some(Language::Python));
        assert_eq!(Language::from_extension("java"), Some(Language::Java));
        assert_eq!(Language::from_extension("rs"), None);
    }
}
```

- [ ] **Step 6: Write db.rs with SQLite schema, CRUD, and tests**

```rust
use rusqlite::{Connection, params};
use std::path::Path;

use crate::schema::{Node, Edge, NodeType, EdgeType, Span};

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
            CREATE INDEX IF NOT EXISTS idx_edges_target ON edges(target_id);"
        )?;
        Ok(())
    }

    pub fn insert_node(&self, node: &Node) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT OR REPLACE INTO nodes (id, project_id, type, name, file, span_start, span_end, language, metadata)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![node.id, node.project_id, node.node_type.as_str(), node.name, node.file,
                    node.span.start, node.span.end, node.language, node.metadata],
        )?;
        Ok(())
    }

    pub fn insert_edge(&self, edge: &Edge) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT OR REPLACE INTO edges (source_id, target_id, edge_type, evidence)
             VALUES (?1, ?2, ?3, ?4)",
            params![edge.source_id, edge.target_id, edge.edge_type.as_str(), edge.evidence],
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

    pub fn delete_nodes_by_file(&self, project_id: &str, file_path: &str) -> Result<usize, rusqlite::Error> {
        self.conn.execute(
            "DELETE FROM nodes WHERE project_id = ?1 AND file = ?2",
            params![project_id, file_path],
        )
    }

    pub fn delete_edges_by_node_ids(&self, node_ids: &[String]) -> Result<usize, rusqlite::Error> {
        let mut total = 0;
        for id in node_ids {
            total += self.conn.execute(
                "DELETE FROM edges WHERE source_id = ?1 OR target_id = ?1",
                params![id],
            )?;
        }
        Ok(total)
    }

    pub fn query_nodes_by_file(&self, project_id: &str, file_path: &str) -> Result<Vec<Node>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, type, name, file, span_start, span_end, language, metadata
             FROM nodes WHERE project_id = ?1 AND file = ?2"
        )?;
        let rows = stmt.query_map(params![project_id, file_path], |row| {
            let type_str: String = row.get(2)?;
            let node_type = NodeType::from_str(&type_str)
                .ok_or(rusqlite::Error::InvalidColumnType(2, type_str, rusqlite::types::Type::Text))?;
            Ok(Node {
                id: row.get(0)?,
                project_id: row.get(1)?,
                node_type,
                name: row.get(3)?,
                file: row.get(4)?,
                span: Span { start: row.get(5)?, end: row.get(6)? },
                language: row.get(7)?,
                metadata: row.get(8)?,
            })
        })?;
        rows.collect()
    }

    pub fn query_all_nodes(&self, project_id: &str) -> Result<Vec<Node>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, type, name, file, span_start, span_end, language, metadata
             FROM nodes WHERE project_id = ?1"
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            let type_str: String = row.get(2)?;
            let node_type = NodeType::from_str(&type_str)
                .ok_or(rusqlite::Error::InvalidColumnType(2, type_str, rusqlite::types::Type::Text))?;
            Ok(Node {
                id: row.get(0)?,
                project_id: row.get(1)?,
                node_type,
                name: row.get(3)?,
                file: row.get(4)?,
                span: Span { start: row.get(5)?, end: row.get(6)? },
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
             WHERE n1.project_id = ?1"
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            let type_str: String = row.get(2)?;
            let edge_type = EdgeType::from_str(&type_str)
                .ok_or(rusqlite::Error::InvalidColumnType(2, type_str, rusqlite::types::Type::Text))?;
            Ok(Edge {
                source_id: row.get(0)?,
                target_id: row.get(1)?,
                edge_type,
                evidence: row.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn get_file_hash(&self, project_id: &str, file_path: &str) -> Result<Option<String>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT content_hash FROM file_hashes WHERE project_id = ?1 AND file_path = ?2"
        )?;
        let mut rows = stmt.query(params![project_id, file_path])?;
        match rows.next()? {
            Some(row) => Ok(Some(row.get(0)?)),
            None => Ok(None),
        }
    }

    pub fn set_file_hash(&self, project_id: &str, file_path: &str, content_hash: &str) -> Result<(), rusqlite::Error> {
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
    use crate::schema::{NodeType, EdgeType, Span};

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
            span: Span { start: 10, end: 50 },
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
        let n1 = Node { id: "a".into(), project_id: "proj1".into(), node_type: NodeType::Function, name: "foo".into(), file: "a.rs".into(), span: Span { start: 0, end: 10 }, language: "rust".into(), metadata: None };
        let n2 = Node { id: "b".into(), project_id: "proj1".into(), node_type: NodeType::Function, name: "bar".into(), file: "a.rs".into(), span: Span { start: 20, end: 30 }, language: "rust".into(), metadata: None };
        db.insert_node(&n1).unwrap();
        db.insert_node(&n2).unwrap();
        let edge = Edge { source_id: "a".into(), target_id: "b".into(), edge_type: EdgeType::CALLS, evidence: None };
        db.insert_edge(&edge).unwrap();
        let edges = db.query_all_edges("proj1").unwrap();
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].edge_type, EdgeType::CALLS);
    }

    #[test]
    fn test_file_hash_roundtrip() {
        let db = Database::open(Path::new("")).unwrap();
        db.insert_project("proj1", "/tmp/test").unwrap();
        assert!(db.get_file_hash("proj1", "src/main.rs").unwrap().is_none());
        db.set_file_hash("proj1", "src/main.rs", "hash123").unwrap();
        let hash = db.get_file_hash("proj1", "src/main.rs").unwrap();
        assert_eq!(hash.as_deref(), Some("hash123"));
    }
}
```

- [ ] **Step 7: Write lib.rs**

```rust
pub mod schema;
pub mod id;
pub mod language;
pub mod db;
```

- [ ] **Step 8: Run all tests**

Run: `cargo test -p ckg-core`
Expected: All tests PASS

- [ ] **Step 9: Commit**

```bash
git add Cargo.toml crates/ckg-core/
git commit -m "feat: workspace setup + ckg-core with schema, ID generation, SQLite persistence"
```

---

### Task 2: ckg-parser (Tree-sitter Extractor Framework + All 4 Languages)

**Files:**
- Create: `crates/ckg-parser/Cargo.toml`
- Create: `crates/ckg-parser/src/lib.rs`
- Create: `crates/ckg-parser/src/extractor.rs`
- Create: `crates/ckg-parser/src/typescript.rs`
- Create: `crates/ckg-parser/src/go.rs`
- Create: `crates/ckg-parser/src/python.rs`
- Create: `crates/ckg-parser/src/java.rs`
- Create: `tests/fixtures/ts/api_calls.ts`
- Create: `tests/fixtures/go/routes.go`
- Create: `tests/fixtures/python/app.py`
- Create: `tests/fixtures/java/Controller.java`

**Interfaces:**
- Consumes: `ckg_core::schema::{EndpointSource, EndpointSink, Symbol, CallEdge, Span, HttpMethod, Node, NodeType}`, `ckg_core::id::generate_id`, `ckg_core::language::Language`
- Produces:
  - `extractor.rs`: `trait LanguageExtractor { fn language() -> Language; fn extract_sources(tree, source, file) -> Vec<EndpointSource>; fn extract_sinks(tree, source, file) -> Vec<EndpointSink>; fn extract_symbols(tree, source, file) -> Vec<Symbol>; fn extract_calls(tree, source, file) -> Vec<CallEdge>; }`
  - `lib.rs`: `ExtractorRegistry` with `new()`, `can_parse(file)`, `parse_file(source, file) -> Option<ParsedFile>`; `ParsedFile` struct with `sources`, `sinks`, `symbols`, `calls`

- [ ] **Step 1: Create ckg-parser/Cargo.toml**

```toml
[package]
name = "ckg-parser"
version.workspace = true
edition.workspace = true

[dependencies]
ckg-core = { path = "../ckg-core" }
tree-sitter.workspace = true
tree-sitter-typescript.workspace = true
tree-sitter-go.workspace = true
tree-sitter-python.workspace = true
tree-sitter-java.workspace = true
```

- [ ] **Step 2: Write extractor.rs (trait definition)**

```rust
use ckg_core::schema::{EndpointSource, EndpointSink, Symbol, CallEdge};
use ckg_core::language::Language;
use std::path::Path;

pub trait LanguageExtractor {
    fn language() -> Language;
    fn extract_sources(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSource>;
    fn extract_sinks(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink>;
    fn extract_symbols(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<Symbol>;
    fn extract_calls(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<CallEdge>;
}
```

- [ ] **Step 3: Create fixture files for testing**

`tests/fixtures/ts/api_calls.ts`:
```typescript
import axios from 'axios';

async function fetchItems() {
    const response = await axios.get("/api/v1/items");
    return response.data;
}

async function createItem(data: any) {
    await axios.post("/api/v1/items", data);
}

async function fetchItem(id: string) {
    const response = await axios.get(`/api/v1/items/${id}`);
    return response.data;
}

class ItemService {
    async deleteItem(id: string) {
        await axios.delete(`/api/v1/items/${id}`);
    }
}
```

`tests/fixtures/go/routes.go`:
```go
package main

import "github.com/gin-gonic/gin"

func SetupRoutes(r *gin.Engine) {
    r.GET("/api/v1/items", getItems)
    r.POST("/api/v1/items", createItem)
    r.GET("/api/v1/items/:id", getItem)
    r.DELETE("/api/v1/items/:id", deleteItem)
}
```

`tests/fixtures/python/app.py`:
```python
from fastapi import FastAPI

app = FastAPI()

@app.get("/api/v1/items")
async def get_items():
    pass

@app.post("/api/v1/items")
async def create_item():
    pass

@app.get("/api/v1/items/{item_id}")
async def get_item(item_id: int):
    pass

@app.delete("/api/v1/items/{item_id}")
async def delete_item(item_id: int):
    pass
```

`tests/fixtures/java/Controller.java`:
```java
@RestController
@RequestMapping("/api/v1/items")
public class ItemController {

    @GetMapping
    public List<Item> getItems() { return null; }

    @PostMapping
    public Item createItem(@RequestBody Item item) { return null; }

    @GetMapping("/{id}")
    public Item getItem(@PathVariable Long id) { return null; }

    @DeleteMapping("/{id}")
    public void deleteItem(@PathVariable Long id) {}
}
```

- [ ] **Step 4: Write typescript.rs**

Implement `TypeScriptExtractor` that:
- Extracts `EndpointSource` from `axios.get/post/put/delete(url, ...)`, `fetch(url, ...)`, `$.get/post(url, ...)` patterns via tree-sitter queries
- Extracts `Symbol` from function declarations, method definitions, class declarations
- Returns empty `Vec` for `extract_sinks` and `extract_calls` (TS is a source language)

Key implementation: Use `tree_sitter::Query` with patterns matching `call_expression` nodes where the function is a member expression with property `get/post/put/delete/patch` and the first argument is a string literal containing the URL.

- [ ] **Step 5: Write go.rs**

Implement `GoExtractor` that:
- Extracts `EndpointSink` from `r.GET/POST/PUT/DELETE(path, handler)` (Gin), `http.HandleFunc(pattern, handler)`, `e.GET/POST(path, handler)` (Echo)
- Extracts `Symbol` from function declarations, method declarations, type declarations
- Returns empty `Vec` for `extract_sources` and `extract_calls` (Go is a sink language)

Key implementation: Use tree-sitter queries matching `call_expression` with `selector_expression` where the field identifier is `GET/POST/PUT/DELETE/PATCH`.

- [ ] **Step 6: Write python.rs**

Implement `PythonExtractor` that:
- Extracts `EndpointSink` from `@app.get/post/put/delete(path)` (FastAPI), `@app.route(path, methods=[...])` (Flask)
- Extracts `Symbol` from function definitions, class definitions
- Returns empty `Vec` for `extract_sources` and `extract_calls`

Key implementation: Use tree-sitter queries matching `decorator` nodes containing `call_expression` with attribute `get/post/put/delete/route`.

- [ ] **Step 7: Write java.rs**

Implement `JavaExtractor` that:
- Extracts `EndpointSink` from `@GetMapping/PostMapping/PutMapping/DeleteMapping(path)` (Spring), `@RequestMapping(value=path, method=...)`
- Extracts `Symbol` from method declarations, class declarations
- Returns empty `Vec` for `extract_sources` and `extract_calls`

Key implementation: Use tree-sitter queries matching `marker_annotation` nodes with identifiers `GetMapping/PostMapping/PutMapping/DeleteMapping/PatchMapping/RequestMapping`.

- [ ] **Step 8: Write lib.rs with ExtractorRegistry and ParsedFile**

```rust
pub mod extractor;
pub mod typescript;
pub mod go;
pub mod python;
pub mod java;

use ckg_core::language::Language;
use ckg_core::schema::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct ParsedFile {
    pub sources: Vec<EndpointSource>,
    pub sinks: Vec<EndpointSink>,
    pub symbols: Vec<Symbol>,
    pub calls: Vec<CallEdge>,
}

trait DynLanguageExtractor {
    fn language(&self) -> Language;
    fn parse(&self, source: &[u8]) -> tree_sitter::Tree;
    fn extract_sources(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSource>;
    fn extract_sinks(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink>;
    fn extract_symbols(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<Symbol>;
    fn extract_calls(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<CallEdge>;
}
```

`ExtractorRegistry` maps file extensions to concrete `DynLanguageExtractor` implementations:
- `.ts/.tsx/.js/.jsx` → `TypeScriptExtractor`
- `.go` → `GoExtractor`
- `.py` → `PythonExtractor`
- `.java` → `JavaExtractor`

Public API: `new()`, `can_parse(file) -> bool`, `parse_file(source, file) -> Option<ParsedFile>`

Include integration tests that parse each fixture file and verify correct extraction of sources/sinks.

- [ ] **Step 9: Run tests and iterate on tree-sitter queries**

Run: `cargo test -p ckg-parser`

**Important:** Tree-sitter query patterns are AST-specific and may need adjustment. Use `tree-sitter parse <file>` CLI to inspect actual AST node types and adjust queries accordingly. The implementer should debug queries against fixture files iteratively.

- [ ] **Step 10: Commit**

```bash
git add crates/ckg-parser/ tests/fixtures/
git commit -m "feat: ckg-parser with Tree-sitter extractors for TS, Go, Python, Java"
```

---

### Task 3: ckg-analysis (Constant Propagation, URL Normalization, Backward Slicing)

**Files:**
- Create: `crates/ckg-analysis/Cargo.toml`
- Create: `crates/ckg-analysis/src/lib.rs`
- Create: `crates/ckg-analysis/src/constant_prop.rs`
- Create: `crates/ckg-analysis/src/url_norm.rs`
- Create: `crates/ckg-analysis/src/backward_slice.rs`

**Interfaces:**
- Consumes: `ckg_core::schema::{Span, HttpMethod}`, `ckg_core::language::Language`
- Produces:
  - `url_norm.rs`: `fn normalize_url(url: &str, language: Language) -> String` — returns canonical regex pattern
  - `constant_prop.rs`: `struct ConstantPropagator` with `new()`, `propagate(tree, source, file) -> Vec<PropagatedValue>`, where `PropagatedValue { name: String, value: String, span: Span }`
  - `backward_slice.rs`: `struct BackwardSlicer` with `new(primitives: &[&str])`, `default_primitives()`, `is_primitive(call_name) -> bool`, `slice(call_name, depth) -> SliceResult`, where `SliceResult { resolved_url: Option<String>, is_primitive: bool }`

- [ ] **Step 1: Create ckg-analysis/Cargo.toml**

```toml
[package]
name = "ckg-analysis"
version.workspace = true
edition.workspace = true

[dependencies]
ckg-core = { path = "../ckg-core" }
tree-sitter.workspace = true
regex.workspace = true
```

- [ ] **Step 2: Write url_norm.rs with tests (TDD)**

`normalize_url` algorithm:
1. Split URL by `/`
2. Identify dynamic segments per language: `${...}` (TS), `:name` (Go), `{name}` (Python/Java), `{name:type}` (Python typed)
3. Replace dynamic segments with `[^/]+` or type-specific regex (`\d+` for `int`/`float`/`path`)
4. Escape static segments with `regex::escape`
5. Return `^` + joined regex + `$`

Tests:
- TS template literal `/api/v1/items/${id}` → `^/api/v1/items/[^/]+$`
- Go colon param `/api/v1/items/:id` → `^/api/v1/items/[^/]+$`
- Python brace param `/api/v1/items/{item_id}` → `^/api/v1/items/[^/]+$`
- Python typed param `/api/v1/items/{item_id:int}` → `^/api/v1/items/\d+$`
- Java brace param `/api/v1/items/{id}` → `^/api/v1/items/[^/]+$`
- Static path `/api/v1/items` → `^/api/v1/items$`

- [ ] **Step 3: Write constant_prop.rs with tests**

`ConstantPropagator`:
- Walks AST to find variable declarators with string literal values
- Builds a `HashMap<String, PropagatedValue>` within function scope
- Handles string literal + string literal concatenation
- Does NOT do cross-file propagation (spec constraint)

- [ ] **Step 4: Write backward_slice.rs with tests**

`BackwardSlicer`:
- Maintains a `HashSet<String>` of known HTTP primitive call names (axios.get, fetch, http.Get, etc.)
- `is_primitive()`: checks if a call name is in the primitive set (including suffix matching)
- `slice()`: for non-primitive calls, traces up to 2 levels deep to find if it ultimately calls a primitive. Returns `SliceResult { resolved_url, is_primitive }`. Tracking failure → `resolved_url: None`, no edge generated (zero hallucination).

- [ ] **Step 5: Write lib.rs**

```rust
pub mod constant_prop;
pub mod url_norm;
pub mod backward_slice;
```

- [ ] **Step 6: Run tests**

Run: `cargo test -p ckg-analysis`
Expected: All tests PASS

- [ ] **Step 7: Commit**

```bash
git add crates/ckg-analysis/
git commit -m "feat: ckg-analysis with URL normalization, constant propagation, backward slicing"
```

---

### Task 4: ckg-matcher (Trie + Regex Automata Bipartite Matching)

**Files:**
- Create: `crates/ckg-matcher/Cargo.toml`
- Create: `crates/ckg-matcher/src/lib.rs`
- Create: `crates/ckg-matcher/src/trie.rs`
- Create: `crates/ckg-matcher/src/regex_match.rs`
- Create: `crates/ckg-matcher/src/engine.rs`

**Interfaces:**
- Consumes: `ckg_core::schema::{EndpointSource, EndpointSink, CrossLanguageEdge, MatchEvidence, HttpMethod}`, `ckg_analysis::url_norm::normalize_url`, `ckg_core::language::Language`
- Produces:
  - `trie.rs`: `struct UrlTrie` with `new()`, `insert(url: &str, id: &str)`, `query_prefix(url: &str) -> Vec<String>`
  - `regex_match.rs`: `fn regex_match(source_regex: &str, sink_regex: &str) -> bool`
  - `engine.rs`: `struct MatchingEngine` with `new()`, `match_endpoints(sources: &[EndpointSource], sinks: &[EndpointSink]) -> Vec<CrossLanguageEdge>`

- [ ] **Step 1: Create ckg-matcher/Cargo.toml**

```toml
[package]
name = "ckg-matcher"
version.workspace = true
edition.workspace = true

[dependencies]
ckg-core = { path = "../ckg-core" }
ckg-analysis = { path = "../ckg-analysis" }
regex.workspace = true
```

- [ ] **Step 2: Write trie.rs with tests**

`UrlTrie`:
- Strips dynamic segments from normalized URL regex, builds Trie from static prefixes
- `insert(url, id)`: extract static prefix, walk/create Trie nodes, store id at leaf
- `query_prefix(url)`: walk Trie with source URL prefix, collect all candidate sink IDs from leaf nodes along the path
- Avoids O(N*M) full comparison between all sources and sinks

Tests:
- Insert `/api/v1/items` and `/api/v1/orders`, query `/api/v1/items` → returns `sink1`
- Dynamic segments ignored: insert `/api/v1/items/:id`, query `/api/v1/items/123` → returns `sink1`

- [ ] **Step 3: Write regex_match.rs with tests**

`regex_match(source_regex, sink_regex) -> bool`:
1. Compile both regexes
2. Extract static segments from each — must be identical
3. Generate a test path by replacing dynamic segments with "testvalue"
4. Test if both regexes match the generated path
5. Type compatibility: `\d+` is compatible with `[^/]+` (source wider), but `[^/]+` is NOT compatible with `\d+` (source wider than sink's stricter type)

Tests:
- `^/api/v1/items/[^/]+$` matches `^/api/v1/items/[^/]+$` → true
- `^/api/v1/items$` matches `^/api/v1/items$` → true
- `^/api/v1/items/[^/]+$` matches `^/api/v1/items/\d+$` → true (source wider)
- `^/api/v1/items$` vs `^/api/v2/items$` → false (different paths)
- `^/api/v1/items/\d+$` vs `^/api/v1/items/[^/]+$` → false (source stricter than sink)

- [ ] **Step 4: Write engine.rs with tests**

`MatchingEngine::match_endpoints(sources, sinks) -> Vec<CrossLanguageEdge>`:
1. Build `UrlTrie` from all sinks (using normalized URLs)
2. For each source:
   a. Normalize URL → source regex
   b. Query Trie for candidate sinks
   c. For each candidate sink: check HTTP method match, then regex match
   d. If match: generate `CrossLanguageEdge` with full `MatchEvidence`
3. **Ambiguity rule**: If a source matches multiple sinks with identical evidence, no edge is generated (zero hallucination). Only W=1.0 deterministic matches produce edges.

Tests:
- Static match: GET `/api/v1/items` source → GET `/api/v1/items` sink → 1 edge
- Dynamic match: GET `/api/v1/items/${id}` source → GET `/api/v1/items/:id` sink → 1 edge
- Method mismatch: GET source → POST sink → 0 edges
- Path mismatch: GET `/api/v1/items` source → GET `/api/v1/orders` sink → 0 edges

- [ ] **Step 5: Write lib.rs**

```rust
pub mod trie;
pub mod regex_match;
pub mod engine;

pub use engine::MatchingEngine;
```

- [ ] **Step 6: Run tests**

Run: `cargo test -p ckg-matcher`
Expected: All tests PASS

- [ ] **Step 7: Commit**

```bash
git add crates/ckg-matcher/
git commit -m "feat: ckg-matcher with Trie, regex automata, bipartite matching engine"
```

---

### Task 5: ckg-graph (petgraph + SQLite Dual-Write + Cypher Interpreter)

**Files:**
- Create: `crates/ckg-graph/Cargo.toml`
- Create: `crates/ckg-graph/src/lib.rs`
- Create: `crates/ckg-graph/src/graph.rs`
- Create: `crates/ckg-graph/src/builder.rs`
- Create: `crates/ckg-graph/src/cypher/mod.rs`
- Create: `crates/ckg-graph/src/cypher/lexer.rs`
- Create: `crates/ckg-graph/src/cypher/parser.rs`
- Create: `crates/ckg-graph/src/cypher/ast.rs`
- Create: `crates/ckg-graph/src/cypher/executor.rs`

**Interfaces:**
- Consumes: `ckg_core::*`, `ckg_parser::ExtractorRegistry`, `ckg_analysis::url_norm::normalize_url`, `ckg_matcher::MatchingEngine`
- Produces:
  - `graph.rs`: `KnowledgeGraph` with `new(project_id, db_path)`, `add_node()`, `add_edge()`, `get_node()`, `query_nodes_by_type()`, `query_edges_from()`, `query_edges_to()`, `find_nodes_by_name()`, `find_nodes_by_file()`, `node_count()`, `edge_count()`, `rebuild_from_db()`, `project_id()`, `neighbors_outgoing()`, `get_node_by_index()`, `get_edge_weight()`, `all_node_indices()`
  - `builder.rs`: `GraphBuilder` with `new(project_path)`, `build() -> Result<KnowledgeGraph>`, `update_file(graph, file_path) -> Result<()>`
  - `cypher/ast.rs`: `CypherQuery`, `MatchClause`, `PathPattern`, `NodePattern`, `RelPattern`, `WhereCondition`, `ReturnClause`, `ReturnItem`, `PropertyAccess`, `Comparison`, `Literal`, `WithClause`
  - `cypher/lexer.rs`: `CypherLexer::tokenize(input) -> Vec<CypherToken>`
  - `cypher/parser.rs`: `CypherParser::parse(tokens) -> Result<CypherQuery>`
  - `cypher/executor.rs`: `CypherExecutor::execute(query_str, graph) -> Result<QueryResult>`, `QueryResult { columns: Vec<String>, rows: Vec<Vec<String>> }`

- [ ] **Step 1: Create ckg-graph/Cargo.toml**

```toml
[package]
name = "ckg-graph"
version.workspace = true
edition.workspace = true

[dependencies]
ckg-core = { path = "../ckg-core" }
ckg-parser = { path = "../ckg-parser" }
ckg-analysis = { path = "../ckg-analysis" }
ckg-matcher = { path = "../ckg-matcher" }
petgraph.workspace = true
rusqlite.workspace = true
serde.workspace = true
serde_json.workspace = true
regex.workspace = true
```

- [ ] **Step 2: Write graph.rs (petgraph + dual-write)**

`KnowledgeGraph`:
- Internal: `DiGraph<Node, EdgeType>` (petgraph), `HashMap<String, NodeIndex>`, `Database`, `project_id`
- All mutations dual-write to both in-memory graph and SQLite
- `rebuild_from_db()`: clears in-memory graph, loads all nodes/edges from SQLite
- `query_nodes_by_type()`, `query_edges_from()`, `query_edges_to()` read from in-memory petgraph only
- Add `pub fn project_id(&self) -> &str`

- [ ] **Step 3: Write cypher/ast.rs**

Define all Cypher AST types:
- `Literal`: String, Integer, Boolean, Null
- `PropertyAccess`: Property { node_var, prop }, Label(String), All
- `Comparison`: Equals, NotEquals, RegexMatch
- `WhereCondition`: left + op + right
- `NodePattern`: variable, labels, properties
- `RelPattern`: rel_type, min_hops, max_hops, variable
- `PathPattern`: nodes + rels
- `MatchClause`: optional, patterns, where_clause
- `ReturnClause`: items (Property, Alias, Distinct, Labels)
- `CypherQuery`: match_clauses, with_clause, return_clause

- [ ] **Step 4: Write cypher/lexer.rs with tests**

`CypherLexer::tokenize(input) -> Vec<CypherToken>`:
- Keywords: MATCH, OPTIONAL, WHERE, RETURN, WITH, DISTINCT, AS
- Delimiters: ( ) { } [ ] : , . - -> <- = != =~ $ *
- Literals: StringLiteral (quoted), IntegerLiteral
- Identifiers: alphanumeric + underscore
- EOF

Tests: tokenize simple queries, verify keyword/delimiter/literal tokens

- [ ] **Step 5: Write cypher/parser.rs with tests**

`CypherParser::parse(tokens) -> Result<CypherQuery>`:
- Recursive-descent parser
- `parse_query()` → loops on MATCH/WITH/RETURN
- `parse_match()` → handles OPTIONAL, path pattern, WHERE
- `parse_node_pattern()` → variable, labels, properties in braces
- `parse_rel_pattern()` → `-[type*min..max]->` or `<-[type]-`
- `parse_where()` → property comparison
- `parse_return()` → DISTINCT, property access, aliases

Tests: parse `MATCH (f:Function) RETURN f.name`, parse `MATCH (a)-[:CALLS]->(b) RETURN a.name`, parse WHERE conditions

- [ ] **Step 6: Write cypher/executor.rs with tests**

`CypherExecutor::execute(query_str, graph) -> Result<QueryResult>`:
- Tokenize → Parse → Execute
- `execute_match()`: for each path pattern, find matching node/edge combinations in petgraph
- `match_node()`: iterate all graph nodes, filter by label (NodeType) and properties
- `match_pattern()`: chain node matches with relationship traversal
- `traverse_relationship()`: BFS/DFS along edges matching rel_type, with hop range [min..max]
- `evaluate_where()`: property comparison
- `build_result()`: extract requested properties into QueryResult

Tests: build a small KnowledgeGraph, execute `MATCH (f:Function) RETURN f.name`, verify results

- [ ] **Step 7: Write builder.rs**

`GraphBuilder`:
- `new(project_path)`: create with ExtractorRegistry
- `build()`: walk project directory, parse each file, add nodes/edges to KnowledgeGraph, run MatchingEngine for cross-language edges
- `update_file()`: re-parse a single file (for incremental updates)
- `collect_files()`: recursive directory walk, skip `.git`, `node_modules`, `vendor`, `target`, `.ckg`
- `compute_project_id()`: content-addressable project ID from root path

- [ ] **Step 8: Write cypher/mod.rs and lib.rs**

`cypher/mod.rs`: re-export `CypherExecutor`, `QueryResult`
`lib.rs`: re-export `KnowledgeGraph`, `GraphBuilder`, `CypherExecutor`, `QueryResult`

- [ ] **Step 9: Run tests**

Run: `cargo test -p ckg-graph`
Expected: All tests PASS (may need iteration on Cypher parser/executor)

- [ ] **Step 10: Commit**

```bash
git add crates/ckg-graph/
git commit -m "feat: ckg-graph with petgraph, dual-write SQLite, Cypher interpreter"
```

---

### Task 6: ckg-lib (Public API) + ckg-cli

**Files:**
- Create: `crates/ckg-lib/Cargo.toml`
- Create: `crates/ckg-lib/src/lib.rs`
- Create: `crates/ckg-cli/Cargo.toml`
- Create: `crates/ckg-cli/src/main.rs`

**Interfaces:**
- Consumes: `ckg_graph::{KnowledgeGraph, GraphBuilder, CypherExecutor, QueryResult}`, `ckg_core::schema::*`
- Produces:
  - `ckg-lib`: `struct CodeKnowledgeGraph` with `new()`, `build(project_path)`, `query(cypher) -> QueryResult`, `call_chain(symbol, depth)`, `api_impact(method, path_pattern)`, `callers_of(symbol)`, `class_hierarchy(symbol)`, `node_count()`, `edge_count()`
  - `ckg-cli`: CLI binary `ckg` with subcommands `build`, `query`, `call-chain`, `api-impact`, `export`

- [ ] **Step 1: Create ckg-lib/Cargo.toml**

```toml
[package]
name = "ckg-lib"
version.workspace = true
edition.workspace = true

[dependencies]
ckg-core = { path = "../ckg-core" }
ckg-parser = { path = "../ckg-parser" }
ckg-analysis = { path = "../ckg-analysis" }
ckg-matcher = { path = "../ckg-matcher" }
ckg-graph = { path = "../ckg-graph" }
serde.workspace = true
serde_json.workspace = true
```

- [ ] **Step 2: Write ckg-lib/src/lib.rs with tests**

`CodeKnowledgeGraph`:
- `new()`: creates instance with no graph
- `build(project_path)`: uses `GraphBuilder` to build the graph
- `query(cypher)`: delegates to `CypherExecutor::execute`
- `call_chain(symbol, depth)`: generates `MATCH (f:Function {name: $symbol})-[:CALLS*1..$depth]->(g:Function) RETURN g.name, g.file`
- `api_impact(method, path_pattern)`: generates `MATCH (src:EndpointSource)-[:CALLS_REMOTE_API]->(sink:EndpointSink) WHERE sink.url_pattern =~ $pattern RETURN src.file, src.name`
- `callers_of(symbol)`: generates `MATCH (caller:Function)-[:CALLS]->(callee:Function {name: $symbol}) RETURN caller.name, caller.file`
- `class_hierarchy(symbol)`: generates `MATCH (child:Class)-[:EXTENDS]->(parent:Class {name: $symbol}) RETURN child.name, child.file`
- `node_count()`, `edge_count()`: delegate to KnowledgeGraph

Tests: verify `new()` creates empty graph, `query()` without `build()` returns error

- [ ] **Step 3: Create ckg-cli/Cargo.toml**

```toml
[package]
name = "ckg-cli"
version.workspace = true
edition.workspace = true

[[bin]]
name = "ckg"
path = "src/main.rs"

[dependencies]
ckg-lib = { path = "../ckg-lib" }
ckg-core = { path = "../ckg-core" }
clap.workspace = true
serde_json.workspace = true
```

- [ ] **Step 4: Write ckg-cli/src/main.rs**

CLI subcommands using clap derive:
- `ckg build --project /path/to/repo`: build graph, print node/edge count
- `ckg query --project /path "MATCH ..."`: build graph, execute Cypher query, print results as table
- `ckg call-chain --project /path --symbol handleRequest --depth 5`: build graph, execute call-chain query
- `ckg api-impact --project /path --method GET --path-pattern "/api/v1/items"`: build graph, execute API impact query
- `ckg export --project /path --format json/dot --output file`: export graph to JSON or DOT format

`print_result()`: format QueryResult as a text table with column headers and rows

- [ ] **Step 5: Run all workspace tests**

Run: `cargo test --workspace`
Expected: All tests PASS

- [ ] **Step 6: Test CLI binary**

Run: `cargo build -p ckg-cli && ./target/debug/ckg --help`
Expected: CLI help text displayed with all subcommands

- [ ] **Step 7: Commit**

```bash
git add crates/ckg-lib/ crates/ckg-cli/
git commit -m "feat: ckg-lib public API + ckg-cli with build, query, call-chain, api-impact, export"
```

---

### Task 7: Incremental Updates + Integration Tests + Performance Benchmarks

**Files:**
- Create: `tests/integration/full_stack_test.rs`
- Modify: `crates/ckg-graph/src/builder.rs` (add incremental update logic)
- Modify: `crates/ckg-core/src/db.rs` (add content hash checking for incremental updates)

**Interfaces:**
- Consumes: All ckg crates
- Produces: Integration test suite, incremental update capability

- [ ] **Step 1: Add incremental update support to GraphBuilder**

In `builder.rs`, add `incremental_update(graph, changed_files)`:
1. For each changed file: compute content hash, compare with stored hash in `file_hashes` table
2. If hash changed: delete old nodes/edges for that file, re-parse, insert new nodes/edges
3. Re-run data-flow slicing for affected files (changed file + files that directly import it)
4. No transitive recalculation (zero hallucination constraint)
5. Dual-write: update both in-memory graph and SQLite

- [ ] **Step 2: Write integration test: full-stack project**

`tests/integration/full_stack_test.rs`:
- Create a temporary directory with TS frontend + Go/Python backend fixture files
- Build the graph using `CodeKnowledgeGraph::build()`
- Verify:
  - EndpointSource nodes extracted from TS
  - EndpointSink nodes extracted from Go/Python
  - `CALLS_REMOTE_API` edges connecting sources to sinks
  - `MATCH (f:Function)-[:CALLS]->(src:EndpointSource)-[:CALLS_REMOTE_API]->(sink:EndpointSink)` returns results
  - `call_chain("fetchItems", 3)` returns expected results
  - `api_impact("GET", "/api/v1/items")` returns expected results
- Verify compatibility: graph works on backend-only (sinks only) and frontend-only (sources only) projects

- [ ] **Step 3: Write integration test: incremental update**

- Build graph, record node/edge counts
- Modify a fixture file (add a new endpoint)
- Run incremental update
- Verify: new node added, old nodes preserved, edge count updated

- [ ] **Step 4: Write performance benchmarks**

Using Criterion (`cargo add criterion --dev` to ckg-graph):
- Benchmark: single file parse time (target: < 5ms)
- Benchmark: full build time on 100-file project (target: < 2s)
- Benchmark: incremental update time (target: < 50ms)
- Benchmark: Cypher query execution time

- [ ] **Step 5: Run full test suite + benchmarks**

Run: `cargo test --workspace && cargo bench -p ckg-graph`
Expected: All tests PASS, benchmarks meet performance targets

- [ ] **Step 6: Commit**

```bash
git add tests/integration/ crates/ckg-graph/src/builder.rs crates/ckg-core/src/db.rs
git commit -m "feat: incremental updates, integration tests, performance benchmarks"
```

---

### Task 8: Git-Diff Watch Mode + Export

**Files:**
- Modify: `crates/ckg-cli/src/main.rs` (add `watch` subcommand)
- Modify: `crates/ckg-graph/src/builder.rs` (add git diff integration)
- Modify: `crates/ckg-lib/src/lib.rs` (add `export` method)

**Interfaces:**
- Consumes: All ckg crates, `notify` crate (file watching)
- Produces: `ckg watch` command, `ckg export` with JSON/DOT output

- [ ] **Step 1: Add `notify` dependency to ckg-cli**

```toml
notify = "6"
```

- [ ] **Step 2: Implement watch mode in ckg-cli**

`ckg watch --project /path/to/repo`:
1. Build initial graph
2. Watch for file system changes using `notify` crate
3. On change event: compute git diff or file hash comparison
4. Run incremental update for changed files
5. Print updated node/edge counts

- [ ] **Step 3: Implement export in ckg-lib**

`export(graph, format)`:
- JSON: serialize all nodes/edges via serde_json
- DOT: generate Graphviz DOT format for visualization

- [ ] **Step 4: Add git diff integration to GraphBuilder**

`incremental_update_from_git(graph, project_path)`:
1. Run `git diff --name-only` to get changed files
2. Compute content hashes for changed files
3. Delegate to `incremental_update()` with the changed file list

- [ ] **Step 5: Run tests**

Run: `cargo test --workspace`
Expected: All tests PASS

- [ ] **Step 6: Commit**

```bash
git add -A
git commit -m "feat: git-diff watch mode, JSON/DOT export, incremental update from git"
```

---

## Self-Review Checklist

- [ ] **Spec coverage**: Every section in the spec (Schema, Tree-sitter, Data-Flow, Matching, Cypher, CLI, Incremental) maps to a task
- [ ] **Placeholder scan**: No TBD, TODO, or "implement later" patterns
- [ ] **Type consistency**: All type names, method signatures, and property names are consistent across task boundaries
