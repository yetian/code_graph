use ckg_core::id::generate_id;
use ckg_core::language::Language;
use ckg_core::schema::*;

use std::path::Path;

use crate::extractor::LanguageExtractor;

pub struct TypeScriptExtractor;

impl TypeScriptExtractor {
    fn method_from_name(name: &str) -> Option<HttpMethod> {
        match name {
            "get" => Some(HttpMethod::GET),
            "post" => Some(HttpMethod::POST),
            "put" => Some(HttpMethod::PUT),
            "delete" => Some(HttpMethod::DELETE),
            "patch" => Some(HttpMethod::PATCH),
            _ => None,
        }
    }
}

impl LanguageExtractor for TypeScriptExtractor {
    fn language() -> Language {
        Language::TypeScript
    }

    fn extract_sources(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSource> {
        let mut results = Vec::new();
        let file_str = file.to_string_lossy().to_string();

        let mut cursor = tree.root_node().walk();
        Self::walk_for_sources(&mut cursor, source, &file_str, &mut results);

        results
    }

    fn extract_sinks(_tree: &tree_sitter::Tree, _source: &[u8], _file: &Path) -> Vec<EndpointSink> {
        Vec::new()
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

impl TypeScriptExtractor {
    fn walk_for_sources(
        cursor: &mut tree_sitter::TreeCursor,
        source: &[u8],
        file_str: &str,
        results: &mut Vec<EndpointSource>,
    ) {
        let node = cursor.node();

        if node.kind() == "call_expression" {
            if let Some(endpoint) = Self::try_extract_source(node, source, file_str) {
                results.push(endpoint);
            }
        }

        if cursor.goto_first_child() {
            loop {
                Self::walk_for_sources(cursor, source, file_str, results);
                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }
    }

    fn try_extract_source(node: tree_sitter::Node, source: &[u8], file_str: &str) -> Option<EndpointSource> {
        let func_node = node.child_by_field_name("function")?;

        if func_node.kind() == "member_expression" {
            let prop = func_node.child_by_field_name("property")?;
            let method_name = prop.utf8_text(source).ok()?;
            let http_method = Self::method_from_name(method_name)?;

            let args = node.child_by_field_name("arguments")?;
            let first_arg = args.named_child(0)?;

            let url = if first_arg.kind() == "string" {
                Self::extract_string_literal(&first_arg, source)?
            } else if first_arg.kind() == "template_string" {
                Self::extract_template_string(&first_arg, source)?
            } else {
                return None;
            };

            let span = Span {
                start: node.start_byte(),
                end: node.end_byte(),
            };

            return Some(EndpointSource {
                id: generate_id(file_str, "EndpointSource", span.start, span.end),
                method: http_method,
                url_pattern: url,
                file: file_str.to_string(),
                span,
                language: "typescript".to_string(),
            });
        }

        if func_node.kind() == "identifier" {
            let name = func_node.utf8_text(source).ok()?;
            if name == "fetch" {
                let args = node.child_by_field_name("arguments")?;
                let first_arg = args.named_child(0)?;

                let url = if first_arg.kind() == "string" {
                    Self::extract_string_literal(&first_arg, source)?
                } else {
                    return None;
                };

                let span = Span {
                    start: node.start_byte(),
                    end: node.end_byte(),
                };

                return Some(EndpointSource {
                    id: generate_id(file_str, "EndpointSource", span.start, span.end),
                    method: HttpMethod::GET,
                    url_pattern: url,
                    file: file_str.to_string(),
                    span,
                    language: "typescript".to_string(),
                });
            }
        }

        None
    }

    fn extract_string_literal(node: &tree_sitter::Node, source: &[u8]) -> Option<String> {
        let raw = node.utf8_text(source).ok()?;
        let s = raw.trim_matches(|c| c == '"' || c == '\'' || c == '`');
        Some(s.to_string())
    }

    fn extract_template_string(node: &tree_sitter::Node, source: &[u8]) -> Option<String> {
        let mut result = String::new();
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "string_fragment" {
                result.push_str(child.utf8_text(source).ok()?);
            } else if child.kind() == "template_substitution" {
                result.push_str("${...}");
            }
        }
        Some(result)
    }

    fn walk_for_symbols(
        cursor: &mut tree_sitter::TreeCursor,
        source: &[u8],
        file_str: &str,
        results: &mut Vec<Symbol>,
    ) {
        let node = cursor.node();

        match node.kind() {
            "function_declaration" | "function" => {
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
                        language: "typescript".to_string(),
                        metadata: None,
                    }));
                }
            }
            "method_definition" => {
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
                        language: "typescript".to_string(),
                        metadata: None,
                    }));
                }
            }
            "class_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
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
                        language: "typescript".to_string(),
                        metadata: None,
                    }));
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
