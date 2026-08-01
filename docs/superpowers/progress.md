# Code Knowledge Graph — 实施进度报告

**日期:** 2026-08-01

## 总览

| 任务 | 状态 | 备注 |
|------|------|------|
| Task 1: Workspace + ckg-core | ✅ 完成 | 8 测试全部通过 |
| Task 2: ckg-parser | 🔧 进行中 | TS/Go/Java 通过，Python 提取失败需调试 |
| Task 3: ckg-analysis | ⏳ 待开始 | — |
| Task 4: ckg-matcher | ⏳ 待开始 | — |
| Task 5: ckg-graph | ⏳ 待开始 | — |
| Task 6: ckg-lib + ckg-cli | ⏳ 待开始 | — |
| Task 7: 增量更新 + 集成测试 | ⏳ 待开始 | — |
| Task 8: Watch + Export | ⏳ 待开始 | — |

## Task 1 详情 ✅

已完成并验证：
- Workspace 根 `Cargo.toml` + 6 个子 crate 桩
- `ckg-core/src/schema.rs`: NodeType, EdgeType, HttpMethod, Span, Node, Edge, EndpointSource, EndpointSink, CallEdge, MatchEvidence, CrossLanguageEdge, Symbol
- `ckg-core/src/id.rs`: `generate_id()` — SHA256 内容寻址 ID，截断 16 hex
- `ckg-core/src/language.rs`: Language enum + `from_extension()` + `from_str()`
- `ckg-core/src/db.rs`: Database — SQLite 建表、CRUD、file_hashes、索引
- 修复了 `EdgeType::CallsRemoteApi` 的命名规范警告

## Task 2 详情 🔧

**已完成的文件：**
- `crates/ckg-parser/Cargo.toml`
- `crates/ckg-parser/src/extractor.rs` — LanguageExtractor trait
- `crates/ckg-parser/src/lib.rs` — ExtractorRegistry + ParsedFile + DynLanguageExtractor
- `crates/ckg-parser/src/typescript.rs` — TypeScriptExtractor（axios.get/post/fetch 提取）
- `crates/ckg-parser/src/go.rs` — GoExtractor（Gin r.GET/POST 提取）
- `crates/ckg-parser/src/python.rs` — PythonExtractor（FastAPI @app.get 提取）
- `crates/ckg-parser/src/java.rs` — JavaExtractor（Spring @GetMapping 提取）
- `tests/fixtures/ts/api_calls.ts`
- `tests/fixtures/go/routes.go`
- `tests/fixtures/python/app.py`
- `tests/fixtures/java/Controller.java`

**测试结果：**
| 测试 | 结果 |
|------|------|
| test_typescript_extract_sources | ✅ PASS |
| test_typescript_extract_symbols | ✅ PASS |
| test_go_extract_sinks | ✅ PASS |
| test_java_extract_sinks | ✅ PASS |
| test_python_extract_sinks | ❌ FAIL |
| test_registry_skips_unsupported | ✅ PASS |

**Python 提取失败的根因：**
`python.rs` 中 `walk_for_sinks` 查找 `decorator` 节点并尝试提取 `call_expression`，但 tree-sitter-python 0.23 的 AST 结构可能与代码假设不匹配。需要调试 Python AST 节点类型来确认 `@app.get("/path")` 的实际树结构。

**关键 API 发现：**
- tree-sitter 0.24 的语言定义使用 `LanguageFn` 常量（如 `tree_sitter_go::LANGUAGE`），需 `.into()` 转换为 `tree_sitter::Language`
- 语法：`parser.set_language(&tree_sitter_go::LANGUAGE.into())`

## 下一步

1. **修复 Python 提取器** — 调试 tree-sitter-python AST，调整 `walk_for_sinks` 和 `try_extract_sink` 中的节点匹配逻辑
2. 继续执行 Task 3–8

## 文件结构（当前）

```
code_graph/
├── Cargo.toml
├── crates/
│   ├── ckg-core/          ✅ 完整
│   ├── ckg-parser/        🔧 Python 待修
│   ├── ckg-analysis/      ⏳ 桩
│   ├── ckg-matcher/       ⏳ 桩
│   ├── ckg-graph/         ⏳ 桩
│   ├── ckg-cli/           ⏳ 桩
│   └── ckg-lib/           ⏳ 桩
├── tests/
│   └── fixtures/          ✅ 4 语言 fixture 文件
└── docs/
    └── superpowers/
        ├── specs/2026-08-01-code-knowledge-graph-design.md
        └── plans/2026-08-01-code-knowledge-graph-impl.md
```
