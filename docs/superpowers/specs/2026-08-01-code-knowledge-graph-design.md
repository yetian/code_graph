# Algorithmic Code Knowledge Graph Engine — Design Spec

## Overview

High-performance, 100% deterministic Code Knowledge Graph engine in Rust. Extracts AST, data-flow, and cross-polyglot API contracts without any LLM API calls at runtime. Serves as zero-hallucination infrastructure for AI agents, IDEs, and developer tools.

### Ironclad Constraints

1. **Zero Hallucination**: 0 LLM API calls at runtime. Every edge has AST or data-flow evidence.
2. **Zero Cost**: No token spend. All computation runs locally in Rust.
3. **Ultra-Fast**: Single file parse < 5ms, full build (100k LOC) < 2s, incremental update < 50ms.

### Key Design Decisions

- **Architecture**: Layered monolith (zero IPC, performance-guaranteed)
- **Languages**: TS/JS, Go, Python, Java — all in Phase 1
- **Persistence**: Embedded SQLite (dual-write with in-memory petgraph)
- **Query language**: Cypher subset interpreter
- **Platform**: Engine is platform-agnostic; adapters (NAPI-RS, PyO3, C FFI, JSON-RPC) are optional thin layers
- **Compatibility**: Works on any project type — monolingual, no-HTTP, pure frontend, pure backend, microservices, or full-stack

---

## Architecture

```
[Rust Crate: ckg]
├── ckg-core/       — Shared schema, types, ID generation
├── ckg-parser/     — Tree-sitter extractors (per-language modules)
├── ckg-analysis/   — Constant propagation, URL normalization, backward slicing
├── ckg-matcher/    — Trie + regex automata bipartite matching
├── ckg-graph/      — petgraph + SQLite persistence + Cypher interpreter
├── ckg-cli/        — CLI entry point
└── ckg-lib/        — Public library API (crate interface)
```

Platform adapters live outside the core crate:
- NAPI-RS (Node.js)
- PyO3 (Python)
- C FFI
- JSON-RPC over Stdio (LSP-style, language-agnostic)

---

## Section 1: Schema & Core Types

### Node Types

| Node | Fields | Description |
|------|--------|-------------|
| `Class` | id, name, file, span, language | Class/struct definition |
| `Function` | id, name, file, span, language, params, return_type | Function/method definition |
| `EndpointSource` | id, method, url_pattern, file, span, language | Frontend HTTP call site |
| `EndpointSink` | id, method, url_pattern, file, span, language, handler_fn | Backend route registration |
| `Module` | id, path, language | File/module-level node |

### Edge Types

| Edge | Description | Evidence Fields |
|------|-------------|-----------------|
| `CALLS` | Function call | call_site span |
| `CONTAINS` | Class contains method | parent/child span |
| `EXTENDS` | Inheritance | extends_clause span |
| `IMPORTS` | Module import | import_stmt span |
| `CALLS_REMOTE_API` | Cross-language Source→Sink | source span + sink span + normalized URL regex |

### ID Strategy

Content-addressable: `sha256(file_path + node_type + span_start + span_end)` truncated to 16 hex chars. File moves don't affect node identity; content changes produce new IDs (incremental update: delete old, insert new).

### SQLite Schema

```sql
CREATE TABLE projects (
    id TEXT PRIMARY KEY,
    root_path TEXT NOT NULL,
    last_full_build_at INTEGER
);

CREATE TABLE nodes (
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

CREATE TABLE edges (
    source_id TEXT NOT NULL,
    target_id TEXT NOT NULL,
    edge_type TEXT NOT NULL,
    evidence TEXT,
    PRIMARY KEY (source_id, target_id, edge_type),
    FOREIGN KEY (source_id) REFERENCES nodes(id),
    FOREIGN KEY (target_id) REFERENCES nodes(id)
);

CREATE TABLE file_hashes (
    project_id TEXT NOT NULL,
    file_path TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    last_parsed_at INTEGER NOT NULL,
    PRIMARY KEY (project_id, file_path)
);
```

Indexes: `nodes(type)`, `nodes(file)`, `nodes(name)`, `edges(edge_type)`, `edges(source_id)`, `edges(target_id)`.

### Dual-Write Strategy

- Startup: load full graph from SQLite into petgraph
- Runtime: queries read in-memory petgraph only; mutations write to both
- Crash recovery: SQLite is authority; restart rebuilds in-memory graph from SQLite

---

## Section 2: Tree-sitter Extractor Architecture

### Language Extractor Trait

```rust
trait LanguageExtractor {
    fn language() -> Language;
    fn extract_sources(tree: &Tree, source: &[u8], file: &Path) -> Vec<EndpointSource>;
    fn extract_sinks(tree: &Tree, source: &[u8], file: &Path) -> Vec<EndpointSink>;
    fn extract_symbols(tree: &Tree, source: &[u8], file: &Path) -> Vec<Symbol>;
    fn extract_calls(tree: &Tree, source: &[u8], file: &Path) -> Vec<CallEdge>;
}
```

### Per-Language Extraction Rules

**TypeScript/JS (Source)**
- `axios.get/post/put/delete(url, ...)` → EndpointSource
- `fetch(url, ...)` → EndpointSource
- `$.get/post(url, ...)` (jQuery) → EndpointSource

**Go (Sink)**
- `r.GET/POST/PUT/DELETE(path, handler)` (Gin) → EndpointSink
- `http.HandleFunc(pattern, handler)` → EndpointSink
- `e.GET/POST(path, handler)` (Echo) → EndpointSink

**Python (Sink)**
- `@app.get/post/put/delete(path)` (FastAPI) → EndpointSink
- `@app.route(path, methods=[...])` (Flask) → EndpointSink

**Java (Sink)**
- `@GetMapping/PostMapping/PutMapping/DeleteMapping(path)` (Spring) → EndpointSink
- `@RequestMapping(value=path, method=...)` → EndpointSink

### AST Pruning

1. Only traverse node types matching extraction patterns (call_expression, decorator, method_declaration, etc.)
2. Skip punctuation, comments, and semantically-empty nodes
3. Every extracted result carries exact span (byte_offset start/end) for evidence chain

### Extractor Registry

```rust
struct ExtractorRegistry {
    extractors: HashMap<String, Box<dyn LanguageExtractor>>,
}
// Routes by file extension: .ts/.js → TS, .go → Go, .py → Python, .java → Java
```

Performance target: single file < 5ms. Tree-sitter parse ~1-2ms, extraction traversal ~1-3ms.

---

## Section 3: Data-Flow Engine & URL Normalization

### 3.1 Constant Propagation

Within function scope, build a simple CFG and trace variable definitions along def-use chains:

- String literal + string literal → direct concatenation
- String literal + variable → mark variable position, hand off to URL normalization
- Nested function call (e.g., `baseUrl()`) → inline expand once (only for pure string-returning functions)

**Limitations**: No cross-file propagation, no interprocedural analysis beyond single-level inline. Keeps complexity bounded.

### 3.2 URL Path Normalization

Convert per-language dynamic path segments to canonical regex:

| Language | Original | Regex |
|----------|----------|-------|
| TS/JS | `/path/${param}` | `^/path/[^/]+$` |
| Go | `/path/:param` | `^/path/[^/]+$` |
| Python | `/path/{param}` | `^/path/[^/]+$` |
| Java | `/path/{param}` | `^/path/[^/]+$` |
| Python (typed) | `/path/{param:int}` | `^/path/\d+$` |

Algorithm:
1. Split path by `/`
2. Identify dynamic segments: `${...}`, `:name`, `{name}`, `{name:type}`
3. Replace with `[^/]+` or type-specific regex
4. Concatenate as `^` + regex + `$`

This is a general algorithm. No path is hardcoded; examples above are illustrative only.

### 3.3 Backward Data-Flow Slicing

When encountering custom wrapper calls (e.g., `http.get("/path")` instead of `axios.get`):

1. Maintain known HTTP primitive list: `axios.*`, `fetch`, `XMLHttpRequest`, Go `http.Get`, etc.
2. Non-primitive call → look up definition → check if it ultimately calls a primitive
3. Maximum 2 levels of tracking (prevent infinite recursion)
4. Tracking failure → mark as `Unresolved`, no edge generated (zero hallucination)

---

## Section 4: Cross-Language Bipartite Matching Engine

### 4.1 Matching Pipeline

```
Frontend EndpointSource set        Backend EndpointSink set
    │                                    │
    ▼                                    ▼
 Step 1: HTTP Method pre-filter    ←─── method must match
    │                                    │
    ▼                                    ▼
 Step 2: Trie prefix filtering     ←─── LCP narrows candidate set
    │                                    │
    ▼                                    ▼
 Step 3: Regex automata matching   ←─── W=1.0 only → generate edge
    │                                    │
    ▼                                    ▼
 Deterministic CALLS_REMOTE_API edges
```

### 4.2 Trie Prefix Index

Strip dynamic segments from normalized URL regex, build Trie from static prefixes:

```
Trie:
  /api/v1/ ──┬── items    → [sink_ids]
              ├── orders   → [sink_ids]
              └── products → [sink_ids]
```

Query: walk Trie with Source URL prefix, collect candidate Sinks from leaf nodes. Avoids O(N*M) full comparison.

### 4.3 Regex Automata Matching

Using `regex-automata` crate, compile both sides' regexes into DFAs:

- Source URL regex ∩ Sink URL regex intersection non-empty → match
- Static segments must be identical
- Dynamic segments: type-compatible only (e.g., `\d+` compatible with `[^/]+`, but not reverse unless both directions hold)

Weight: only W = 1.0 (deterministic match) generates `CALLS_REMOTE_API` edge. Any ambiguity (many-to-many) → no edge (zero hallucination).

### 4.4 Edge Generation

```rust
struct CrossLanguageEdge {
    source: EndpointSourceId,
    sink: EndpointSinkId,
    evidence: MatchEvidence {
        source_url_regex: String,
        sink_url_regex: String,
        matched_prefix: String,
        method: HttpMethod,
    },
}
```

Every edge carries full match evidence traceable to original code locations.

### 4.5 Compatibility: No Cross-Language Scenario

| Project Type | Source | Sink | Matching Behavior |
|-------------|--------|------|-------------------|
| Full-stack | Yes | Yes | Bipartite matching |
| Backend only | No | Yes | Sink nodes + CALLS/CONTAINS edges only |
| Frontend only | Yes | No | Source nodes + CALLS edges only |
| Single-language full-stack | Yes | Yes | Same-language matching (e.g., Next.js) |
| No HTTP code | No | No | Pure symbol graph (call chain) |

Design principles:
1. Graph is always usable — even with only CALLS + CONTAINS edges, symbol-level call chain queries work
2. Matching engine is optional — skip Trie/automata when no Source or Sink exists, no errors
3. Same-language matching — identical pipeline, just not marked as cross-language
4. Cypher queries are universal — `MATCH (f:Function)-[:CALLS]->(g:Function)` always valid

---

## Section 5: Cypher Query Engine

### Supported Clauses

- `MATCH` — pattern matching (nodes + relationships)
- `WHERE` — property filtering
- `RETURN` — projection
- `OPTIONAL MATCH` — left outer join
- `WITH` — pipeline pass-through

### Supported Patterns

```cypher
-- Call chain
MATCH (f:Function {name: $name})-[:CALLS*1..5]->(g:Function)
RETURN g.name, g.file

-- API impact
MATCH (s:EndpointSource)-[:CALLS_REMOTE_API]->(k:EndpointSink {url_pattern: $pattern})
RETURN s.file, s.span_start

-- Who calls a function
MATCH (caller:Function)-[:CALLS]->(callee:Function {name: $name})
RETURN caller.name, caller.file

-- Cross-language trace
MATCH (f:Function)-[:CALLS]->(src:EndpointSource)-[:CALLS_REMOTE_API]->(sink:EndpointSink)<-[:CONTAINS]-(handler:Function)
RETURN f.name, handler.name
```

### Implementation

Hand-written recursive-descent parser + petgraph BFS/DFS execution. No external Cypher engine dependency.

### Not Supported

`CREATE`/`DELETE`/`SET` (graph mutations via Rust API), `UNWIND`, `CALL` subqueries, aggregation functions (add on demand).

---

## Section 6: Platform Integration & Incremental Updates

### 6.1 CLI Interface

```bash
ckg build --project /path/to/repo
ckg query "MATCH ..."
ckg call-chain --symbol handleRequest --depth 5
ckg api-impact --method GET --path-pattern "/api/v1/items"
ckg watch --project /path/to/repo
ckg export --format json/dot --output file
```

### 6.2 Multi-Platform Adapter Layer

```
┌─────────────────────────────────┐
│  Platform Adapters (optional)   │
│  ├── NAPI-RS (Node.js)         │
│  ├── PyO3 (Python)             │
│  ├── C FFI (C/C++/any)         │
│  └── JSON-RPC / Stdio (LSP)    │
├─────────────────────────────────┤
│  CLI (universal entry point)    │
├─────────────────────────────────┤
│  Rust Core Library (ckg-lib)   │
│  - usable as crate dependency   │
└─────────────────────────────────┘
```

- **ckg-lib**: Core Rust crate, any Rust project can `use ckg_lib`
- **CLI**: Universal command line, any tool invokes via subprocess
- **NAPI-RS**: Node ecosystem (OpenCode, VS Code extensions, etc.)
- **PyO3**: Python ecosystem (AI agent frameworks, etc.)
- **C FFI**: Lowest-level interop, any language can bind
- **JSON-RPC over Stdio**: LSP-style protocol, language-agnostic IPC

Engine is unaware of upstream consumers. All platform adapters are thin outer shells.

### 6.3 Git Diff Driven Incremental Updates

```
File change event
    │
    ▼
1. Compute git diff (or filesystem watch event)
    │
    ▼
2. Identify changed files + content_hash comparison
    │
    ▼
3. For changed files only:
   a. Delete old nodes (query nodes table by file)
   b. Delete associated edges (query edges by source_id/target_id)
   c. Re-parse with Tree-sitter + extract
   d. Insert new nodes + edges
   e. Re-run data-flow slicing for affected files
    │
    ▼
4. Dual-write: in-memory graph + SQLite
```

Affected data-flow recalculation: re-extract changed file + files that directly import it. No transitive recalculation (zero hallucination — cannot confirm transitive dependencies are actually affected).

### 6.4 Skill/Plugin Definitions

```
skills/
├── graph-query/
│   ├── README.md
│   ├── queries/
│   │   ├── call-chain.cypher
│   │   ├── api-impact.cypher
│   │   ├── callers-of.cypher
│   │   ├── class-hierarchy.cypher
│   │   ├── cross-lang-trace.cypher
│   │   └── file-impact.cypher
│   └── examples/
├── opencode-adapter/      — OpenCode-specific (optional)
│   └── SKILL.md
└── vscode-adapter/        — VS Code-specific (optional)
    └── extension.ts
```

### 6.5 Universal Query Interface (Skills)

All queries work regardless of project type. Empty results return empty set + `"no exact match in graph"`, never guessed.

```cypher
-- 1. Symbol call chain (any project type)
queries/call-chain.cypher
MATCH (f:Function {name: $symbol})-[:CALLS*1..$depth]->(g:Function)
RETURN g.name, g.file, g.span_start

-- 2. API impact (results only if EndpointSource exists)
queries/api-impact.cypher
MATCH (src:EndpointSource {method: $method})-[:CALLS_REMOTE_API]->(sink:EndpointSink)
WHERE sink.url_pattern =~ $pattern
RETURN src.file, src.span_start, src.name

-- 3. Who calls me (any project type)
queries/callers-of.cypher
MATCH (caller:Function)-[:CALLS]->(callee:Function {name: $symbol})
RETURN caller.name, caller.file, caller.span_start

-- 4. Class hierarchy (any project type)
queries/class-hierarchy.cypher
MATCH (child:Class)-[:EXTENDS]->(parent:Class {name: $symbol})
RETURN child.name, child.file

-- 5. Cross-language trace (results only if Source+Sink exist)
queries/cross-lang-trace.cypher
MATCH (f:Function)-[:CALLS]->(src:EndpointSource)-[:CALLS_REMOTE_API]->(sink:EndpointSink)<-[:CONTAINS]-(handler:Function)
WHERE f.name = $symbol
RETURN handler.name, handler.file, sink.url_pattern

-- 6. File impact (any project type, based on CALLS + CONTAINS)
queries/file-impact.cypher
MATCH (n {file: $file_path})-[:CALLS|CONTAINS*1..3]->(affected)
RETURN DISTINCT affected.name, affected.file, labels(affected)[0] AS node_type
```

Query responses include `project_type` field: `{ has_frontend: bool, has_backend: bool, has_cross_lang: bool }`.

---

## Testing Strategy

- **Unit tests**: Built-in fixture code per language (mock API definitions, mock frontend calls)
- **Integration tests**: Real open-source projects (monorepo with TS frontend + Go/Python backend)
- **Performance benchmarks**: Criterion benchmarks for parse time, full build time, incremental update time

---

## Acceptance Criteria

1. **Determinism**: All edges carry AST/data-flow evidence. Error rate 0%.
2. **Performance**:
   - 100k LOC mixed project initial build < 2s
   - Single file incremental update < 50ms
3. **Zero token cost**: No LLM API calls during graph construction or querying.
4. **Compatibility**: Graph is functional on any project type (monolingual, no-HTTP, pure frontend/backend, full-stack).

---

## Tech Stack

| Module | Technology | Rationale |
|--------|-----------|-----------|
| Core Parser | Tree-sitter (Rust binding) | Fast, fault-tolerant, multi-language standard AST |
| Graph Engine | Rust + petgraph | In-memory graph, millisecond traversal |
| Persistence | SQLite (rusqlite) | Embedded, zero-config, dual-write with petgraph |
| Matcher | regex-automata + Trie | Deterministic automata matching, replaces LLM guessing |
| Query Language | Cypher subset interpreter | Property graph standard, hand-written parser |
| Platform Bindings | NAPI-RS / PyO3 / C FFI / JSON-RPC | Multi-platform, engine stays platform-agnostic |
