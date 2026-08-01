use ckg_core::id::generate_id;
use ckg_core::language::Language;
use ckg_core::schema::*;

use std::path::Path;

use crate::extractor::LanguageExtractor;

pub struct JavaExtractor;

impl JavaExtractor {
    fn method_from_annotation(name: &str) -> Option<HttpMethod> {
        match name {
            "GetMapping" => Some(HttpMethod::GET),
            "PostMapping" => Some(HttpMethod::POST),
            "PutMapping" => Some(HttpMethod::PUT),
            "DeleteMapping" => Some(HttpMethod::DELETE),
            "PatchMapping" => Some(HttpMethod::PATCH),
            "RequestMapping" => Some(HttpMethod::GET),
            _ => None,
        }
    }
}

impl LanguageExtractor for JavaExtractor {
    fn language() -> Language {
        Language::Java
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

impl JavaExtractor {
    fn walk_for_sinks(
        cursor: &mut tree_sitter::TreeCursor,
        source: &[u8],
        file_str: &str,
        results: &mut Vec<EndpointSink>,
    ) {
        let node = cursor.node();

        if node.kind() == "marker_annotation" || node.kind() == "annotation" {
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
        let name_node = node.child_by_field_name("name")?;
        let annotation_name = name_node.utf8_text(source).ok()?;
        let http_method = Self::method_from_annotation(annotation_name)?;

        let path = Self::extract_path_from_annotation(node, source)
            .or_else(|| Self::extract_path_from_class_annotation(node, source))
            .unwrap_or_default();

        let handler = Self::find_handler_method(node, source).unwrap_or_default();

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
            language: "java".to_string(),
            handler_fn: handler,
        })
    }

    fn extract_path_from_annotation(node: tree_sitter::Node, source: &[u8]) -> Option<String> {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "argument_list" {
                let first = child.named_child(0)?;
                if first.kind() == "string_literal" {
                    let raw = first.utf8_text(source).ok()?;
                    return Some(raw.trim_matches('"').to_string());
                }
            }
        }
        None
    }

    fn extract_path_from_class_annotation(node: tree_sitter::Node, source: &[u8]) -> Option<String> {
        let method_decl = node.parent()?;
        let class_body = method_decl.parent()?;
        let class_decl = class_body.parent()?;

        let mut cursor = class_decl.walk();
        for child in class_decl.children(&mut cursor) {
            if child.kind() == "modifier" || child.kind() == "marker_annotation" || child.kind() == "annotation" {
                let mut mod_cursor = child.walk();
                for mod_child in child.children(&mut mod_cursor) {
                    if mod_child.kind() == "marker_annotation" || mod_child.kind() == "annotation" {
                        if let Some(name) = mod_child.child_by_field_name("name") {
                            if name.utf8_text(source).ok()? == "RequestMapping" {
                                if let Some(p) = Self::extract_path_from_annotation(mod_child, source) {
                                    return Some(p);
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn find_handler_method(node: tree_sitter::Node, source: &[u8]) -> Option<String> {
        let parent = node.parent()?;
        if parent.kind() == "method_declaration" {
            if let Some(name_node) = parent.child_by_field_name("name") {
                return Some(name_node.utf8_text(source).ok()?.to_string());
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
                        language: "java".to_string(),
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
                        language: "java".to_string(),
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
