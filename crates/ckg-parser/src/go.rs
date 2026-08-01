use ckg_core::id::generate_id;
use ckg_core::language::Language;
use ckg_core::schema::*;

use std::path::Path;

use crate::extractor::LanguageExtractor;

pub struct GoExtractor;

impl GoExtractor {
    fn method_from_name(name: &str) -> Option<HttpMethod> {
        match name {
            "GET" => Some(HttpMethod::GET),
            "POST" => Some(HttpMethod::POST),
            "PUT" => Some(HttpMethod::PUT),
            "DELETE" => Some(HttpMethod::DELETE),
            "PATCH" => Some(HttpMethod::PATCH),
            _ => None,
        }
    }
}

impl LanguageExtractor for GoExtractor {
    fn language() -> Language {
        Language::Go
    }

    fn extract_sources(_tree: &tree_sitter::Tree, _source: &[u8], _file: &Path) -> Vec<EndpointSource> {
        Vec::new()
    }

    fn extract_sinks(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink> {
        let mut results = Vec::new();
        let file_str = file.to_string_lossy().to_string();

        let mut cursor = tree.root_node().walk();
        Self::walk_for_sinks(&mut cursor, source, &file_str, &mut results);

        results
    }

    fn extract_symbols(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<Symbol> {
        let mut results = Vec::new();
        let file_str = file.to_string_lossy().to_string();

        let mut cursor = tree.root_node().walk();
        Self::walk_for_symbols(&mut cursor, source, &file_str, &mut results);

        results
    }

    fn extract_calls(_tree: &tree_sitter::Tree, _source: &[u8], _file: &Path) -> Vec<CallEdge> {
        Vec::new()
    }
}

impl GoExtractor {
    fn walk_for_sinks(
        cursor: &mut tree_sitter::TreeCursor,
        source: &[u8],
        file_str: &str,
        results: &mut Vec<EndpointSink>,
    ) {
        let node = cursor.node();

        if node.kind() == "call_expression" {
            if let Some(sink) = Self::try_extract_sink(node, source, file_str) {
                results.push(sink);
            }
        }

        if cursor.goto_first_child() {
            loop {
                Self::walk_for_sinks(cursor, source, file_str, results);
                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }
    }

    fn try_extract_sink(node: tree_sitter::Node, source: &[u8], file_str: &str) -> Option<EndpointSink> {
        let func_node = node.child_by_field_name("function")?;

        if func_node.kind() == "selector_expression" {
            let field = func_node.child_by_field_name("field")?;
            let method_name = field.utf8_text(source).ok()?;
            let http_method = Self::method_from_name(method_name)?;

            let args = node.child_by_field_name("arguments")?;
            let first_arg = args.named_child(0)?;
            if first_arg.kind() != "interpreted_string_literal" {
                return None;
            }
            let raw = first_arg.utf8_text(source).ok()?;
            let path = raw.trim_matches('"').to_string();

            let handler = args.named_child(1)
                .and_then(|n| n.utf8_text(source).ok())
                .unwrap_or("")
                .to_string();

            let span = Span {
                start: node.start_byte(),
                end: node.end_byte(),
            };

            return Some(EndpointSink {
                id: generate_id(file_str, "EndpointSink", span.start, span.end),
                method: http_method,
                url_pattern: path,
                file: file_str.to_string(),
                span,
                language: "go".to_string(),
                handler_fn: handler,
            });
        }

        None
    }

    fn walk_for_symbols(
        cursor: &mut tree_sitter::TreeCursor,
        source: &[u8],
        file_str: &str,
        results: &mut Vec<Symbol>,
    ) {
        let node = cursor.node();

        match node.kind() {
            "function_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = name_node.utf8_text(source).unwrap_or("").to_string();
                    let span = Span {
                        start: name_node.start_byte(),
                        end: name_node.end_byte(),
                    };
                    results.push(Symbol::Function(Node {
                        id: generate_id(file_str, "Function", span.start, span.end),
                        project_id: String::new(),
                        node_type: NodeType::Function,
                        name,
                        file: file_str.to_string(),
                        span,
                        language: "go".to_string(),
                        metadata: None,
                    }));
                }
            }
            "method_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = name_node.utf8_text(source).unwrap_or("").to_string();
                    let span = Span {
                        start: name_node.start_byte(),
                        end: name_node.end_byte(),
                    };
                    results.push(Symbol::Function(Node {
                        id: generate_id(file_str, "Function", span.start, span.end),
                        project_id: String::new(),
                        node_type: NodeType::Function,
                        name,
                        file: file_str.to_string(),
                        span,
                        language: "go".to_string(),
                        metadata: None,
                    }));
                }
            }
            "type_declaration" => {
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if child.kind() == "type_spec" {
                        if let Some(name_node) = child.child_by_field_name("name") {
                            let name = name_node.utf8_text(source).unwrap_or("").to_string();
                            let span = Span {
                                start: name_node.start_byte(),
                                end: name_node.end_byte(),
                            };
                            results.push(Symbol::Class(Node {
                                id: generate_id(file_str, "Class", span.start, span.end),
                                project_id: String::new(),
                                node_type: NodeType::Class,
                                name,
                                file: file_str.to_string(),
                                span,
                                language: "go".to_string(),
                                metadata: None,
                            }));
                        }
                    }
                }
            }
            _ => {}
        }

        if cursor.goto_first_child() {
            loop {
                Self::walk_for_symbols(cursor, source, file_str, results);
                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }
    }
}
