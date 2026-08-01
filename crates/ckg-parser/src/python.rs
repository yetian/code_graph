use ckg_core::id::generate_id;
use ckg_core::language::Language;
use ckg_core::schema::*;

use std::path::Path;

use crate::extractor::LanguageExtractor;

pub struct PythonExtractor;

impl PythonExtractor {
    fn method_from_name(name: &str) -> Option<HttpMethod> {
        match name {
            "get" => Some(HttpMethod::GET),
            "post" => Some(HttpMethod::POST),
            "put" => Some(HttpMethod::PUT),
            "delete" => Some(HttpMethod::DELETE),
            "patch" => Some(HttpMethod::PATCH),
            "route" => Some(HttpMethod::GET),
            _ => None,
        }
    }
}

impl LanguageExtractor for PythonExtractor {
    fn language() -> Language {
        Language::Python
    }

    fn extract_sources(_tree: &tree_sitter::Tree, _source: &[u8], _file: &Path) -> Vec<EndpointSource> {
        Vec::new()
    }

    fn extract_sinks(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink> {
        let mut results = Vec::new();
        let file_str = file.to_string_lossy().to_string();

        let mut cursor = tree.root_node().walk();
        Self::walk_for_sinks(&mut cursor, source, &file_str, tree, &mut results);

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

impl PythonExtractor {
    fn walk_for_sinks(
        cursor: &mut tree_sitter::TreeCursor,
        source: &[u8],
        file_str: &str,
        tree: &tree_sitter::Tree,
        results: &mut Vec<EndpointSink>,
    ) {
        let node = cursor.node();

        if node.kind() == "decorator" {
            if let Some(sink) = Self::try_extract_sink(node, source, file_str, tree) {
                results.push(sink);
            }
        }

        if cursor.goto_first_child() {
            loop {
                Self::walk_for_sinks(cursor, source, file_str, tree, results);
                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }
    }

    fn try_extract_sink(
        node: tree_sitter::Node,
        source: &[u8],
        file_str: &str,
        tree: &tree_sitter::Tree,
    ) -> Option<EndpointSink> {
        let call_node = Self::find_call_in_decorator(node, source)?;

        let func = call_node.child_by_field_name("function")?;
        if func.kind() != "attribute" {
            return None;
        }

        let attr = func.child_by_field_name("attribute")?;
        let method_name = attr.utf8_text(source).ok()?;
        let http_method = Self::method_from_name(method_name)?;

        let args = call_node.child_by_field_name("arguments")?;
        let first_arg = args.named_child(0)?;
        if first_arg.kind() != "string" {
            return None;
        }

        let raw = first_arg.utf8_text(source).ok()?;
        let path = raw.trim_matches(|c| c == '"' || c == '\'').to_string();

        let handler = Self::find_handler_after_decorator(node, source, tree).unwrap_or_default();

        let span = Span {
            start: node.start_byte(),
            end: node.end_byte(),
        };

        Some(EndpointSink {
            id: generate_id(file_str, "EndpointSink", span.start, span.end),
            method: http_method,
            url_pattern: path,
            file: file_str.to_string(),
            span,
            language: "python".to_string(),
            handler_fn: handler,
        })
    }

    fn find_call_in_decorator<'a>(node: tree_sitter::Node<'a>, _source: &[u8]) -> Option<tree_sitter::Node<'a>> {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "call_expression" {
                return Some(child);
            }
        }
        None
    }

    fn find_handler_after_decorator(
        node: tree_sitter::Node,
        source: &[u8],
        _tree: &tree_sitter::Tree,
    ) -> Option<String> {
        let parent = node.parent()?;
        if parent.kind() != "decorated_definition" {
            return None;
        }
        let mut cursor = parent.walk();
        for child in parent.children(&mut cursor) {
            if child.kind() == "function_definition" {
                if let Some(name_node) = child.child_by_field_name("name") {
                    return Some(name_node.utf8_text(source).ok()?.to_string());
                }
            }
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
            "function_definition" => {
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
                        language: "python".to_string(),
                        metadata: None,
                    }));
                }
            }
            "class_definition" => {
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
                        language: "python".to_string(),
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
