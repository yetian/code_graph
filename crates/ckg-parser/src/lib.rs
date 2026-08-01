pub mod extractor;
pub mod go;
pub mod java;
pub mod python;
pub mod typescript;

use ckg_core::language::Language;
use ckg_core::schema::*;
use std::collections::HashMap;
use std::path::Path;

use crate::extractor::LanguageExtractor;

pub struct ParsedFile {
    pub sources: Vec<EndpointSource>,
    pub sinks: Vec<EndpointSink>,
    pub symbols: Vec<Symbol>,
    pub calls: Vec<CallEdge>,
}

trait DynLanguageExtractor: Send + Sync {
    fn language(&self) -> Language;
    fn parse(&self, source: &[u8]) -> tree_sitter::Tree;
    fn extract_sources(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSource>;
    fn extract_sinks(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink>;
    fn extract_symbols(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<Symbol>;
    fn extract_calls(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<CallEdge>;
}

struct TsExtractor;
impl DynLanguageExtractor for TsExtractor {
    fn language(&self) -> Language { Language::TypeScript }
    fn parse(&self, source: &[u8]) -> tree_sitter::Tree {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()).unwrap();
        parser.parse(source, None).unwrap()
    }
    fn extract_sources(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSource> {
        typescript::TypeScriptExtractor::extract_sources(tree, source, file)
    }
    fn extract_sinks(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink> {
        typescript::TypeScriptExtractor::extract_sinks(tree, source, file)
    }
    fn extract_symbols(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<Symbol> {
        typescript::TypeScriptExtractor::extract_symbols(tree, source, file)
    }
    fn extract_calls(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<CallEdge> {
        typescript::TypeScriptExtractor::extract_calls(tree, source, file)
    }
}

struct JsExtractor;
impl DynLanguageExtractor for JsExtractor {
    fn language(&self) -> Language { Language::JavaScript }
    fn parse(&self, source: &[u8]) -> tree_sitter::Tree {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()).unwrap();
        parser.parse(source, None).unwrap()
    }
    fn extract_sources(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSource> {
        typescript::TypeScriptExtractor::extract_sources(tree, source, file)
    }
    fn extract_sinks(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink> {
        typescript::TypeScriptExtractor::extract_sinks(tree, source, file)
    }
    fn extract_symbols(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<Symbol> {
        typescript::TypeScriptExtractor::extract_symbols(tree, source, file)
    }
    fn extract_calls(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<CallEdge> {
        typescript::TypeScriptExtractor::extract_calls(tree, source, file)
    }
}

struct GoExtractorDyn;
impl DynLanguageExtractor for GoExtractorDyn {
    fn language(&self) -> Language { Language::Go }
    fn parse(&self, source: &[u8]) -> tree_sitter::Tree {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_go::LANGUAGE.into()).unwrap();
        parser.parse(source, None).unwrap()
    }
    fn extract_sources(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSource> {
        go::GoExtractor::extract_sources(tree, source, file)
    }
    fn extract_sinks(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink> {
        go::GoExtractor::extract_sinks(tree, source, file)
    }
    fn extract_symbols(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<Symbol> {
        go::GoExtractor::extract_symbols(tree, source, file)
    }
    fn extract_calls(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<CallEdge> {
        go::GoExtractor::extract_calls(tree, source, file)
    }
}

struct PyExtractorDyn;
impl DynLanguageExtractor for PyExtractorDyn {
    fn language(&self) -> Language { Language::Python }
    fn parse(&self, source: &[u8]) -> tree_sitter::Tree {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_python::LANGUAGE.into()).unwrap();
        parser.parse(source, None).unwrap()
    }
    fn extract_sources(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSource> {
        python::PythonExtractor::extract_sources(tree, source, file)
    }
    fn extract_sinks(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink> {
        python::PythonExtractor::extract_sinks(tree, source, file)
    }
    fn extract_symbols(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<Symbol> {
        python::PythonExtractor::extract_symbols(tree, source, file)
    }
    fn extract_calls(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<CallEdge> {
        python::PythonExtractor::extract_calls(tree, source, file)
    }
}

struct JavaExtractorDyn;
impl DynLanguageExtractor for JavaExtractorDyn {
    fn language(&self) -> Language { Language::Java }
    fn parse(&self, source: &[u8]) -> tree_sitter::Tree {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_java::LANGUAGE.into()).unwrap();
        parser.parse(source, None).unwrap()
    }
    fn extract_sources(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSource> {
        java::JavaExtractor::extract_sources(tree, source, file)
    }
    fn extract_sinks(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<EndpointSink> {
        java::JavaExtractor::extract_sinks(tree, source, file)
    }
    fn extract_symbols(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<Symbol> {
        java::JavaExtractor::extract_symbols(tree, source, file)
    }
    fn extract_calls(&self, tree: &tree_sitter::Tree, source: &[u8], file: &Path) -> Vec<CallEdge> {
        java::JavaExtractor::extract_calls(tree, source, file)
    }
}

pub struct ExtractorRegistry {
    extractors: HashMap<String, Box<dyn DynLanguageExtractor>>,
}

impl ExtractorRegistry {
    pub fn new() -> Self {
        let mut extractors: HashMap<String, Box<dyn DynLanguageExtractor>> = HashMap::new();
        extractors.insert("ts".to_string(), Box::new(TsExtractor));
        extractors.insert("tsx".to_string(), Box::new(TsExtractor));
        extractors.insert("js".to_string(), Box::new(JsExtractor));
        extractors.insert("jsx".to_string(), Box::new(JsExtractor));
        extractors.insert("go".to_string(), Box::new(GoExtractorDyn));
        extractors.insert("py".to_string(), Box::new(PyExtractorDyn));
        extractors.insert("java".to_string(), Box::new(JavaExtractorDyn));
        ExtractorRegistry { extractors }
    }

    pub fn can_parse(&self, file: &Path) -> bool {
        file.extension()
            .and_then(|e| e.to_str())
            .map(|e| self.extractors.contains_key(e))
            .unwrap_or(false)
    }

    pub fn parse_file(&self, source: &[u8], file: &Path) -> Option<ParsedFile> {
        let ext = file.extension()?.to_str()?;
        let extractor = self.extractors.get(ext)?;
        let tree = extractor.parse(source);
        Some(ParsedFile {
            sources: extractor.extract_sources(&tree, source, file),
            sinks: extractor.extract_sinks(&tree, source, file),
            symbols: extractor.extract_symbols(&tree, source, file),
            calls: extractor.extract_calls(&tree, source, file),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn fixture_path(lang: &str, name: &str) -> PathBuf {
        let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        p.push("../../tests/fixtures");
        p.push(lang);
        p.push(name);
        p
    }

    #[test]
    fn test_typescript_extract_sources() {
        let registry = ExtractorRegistry::new();
        let path = fixture_path("ts", "api_calls.ts");
        let source = fs::read(&path).unwrap();
        let result = registry.parse_file(&source, &path).unwrap();
        assert!(!result.sources.is_empty(), "Should extract endpoint sources from TS");
        let get_items = result.sources.iter().find(|s| s.url_pattern == "/api/v1/items" && s.method == HttpMethod::GET);
        assert!(get_items.is_some(), "Should find GET /api/v1/items");
    }

    #[test]
    fn test_go_extract_sinks() {
        let registry = ExtractorRegistry::new();
        let path = fixture_path("go", "routes.go");
        let source = fs::read(&path).unwrap();
        let result = registry.parse_file(&source, &path).unwrap();
        assert!(!result.sinks.is_empty(), "Should extract endpoint sinks from Go");
        let get_items = result.sinks.iter().find(|s| s.url_pattern == "/api/v1/items" && s.method == HttpMethod::GET);
        assert!(get_items.is_some(), "Should find GET /api/v1/items in Go");
    }

    #[test]
    fn test_python_extract_sinks() {
        let registry = ExtractorRegistry::new();
        let path = fixture_path("python", "app.py");
        let source = fs::read(&path).unwrap();
        let result = registry.parse_file(&source, &path).unwrap();
        assert!(!result.sinks.is_empty(), "Should extract endpoint sinks from Python");
    }

    #[test]
    fn test_java_extract_sinks() {
        let registry = ExtractorRegistry::new();
        let path = fixture_path("java", "Controller.java");
        let source = fs::read(&path).unwrap();
        let result = registry.parse_file(&source, &path).unwrap();
        assert!(!result.sinks.is_empty(), "Should extract endpoint sinks from Java");
    }

    #[test]
    fn test_registry_skips_unsupported() {
        let registry = ExtractorRegistry::new();
        assert!(!registry.can_parse(Path::new("src/main.rs")));
    }

    #[test]
    fn test_typescript_extract_symbols() {
        let registry = ExtractorRegistry::new();
        let path = fixture_path("ts", "api_calls.ts");
        let source = fs::read(&path).unwrap();
        let result = registry.parse_file(&source, &path).unwrap();
        assert!(!result.symbols.is_empty(), "Should extract symbols from TS");
    }
}
