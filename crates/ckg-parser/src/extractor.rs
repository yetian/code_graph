use ckg_core::language::Language;
use ckg_core::schema::{CallEdge, EndpointSink, EndpointSource, Symbol};
use std::path::Path;

pub trait LanguageExtractor {
    fn language() -> Language;
    fn extract_sources(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSource>;
    fn extract_sinks(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink>;
    fn extract_symbols(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<Symbol>;
    fn extract_calls(tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<CallEdge>;
}
