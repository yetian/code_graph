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
    CallsRemoteApi,
}

impl EdgeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EdgeType::CALLS => "CALLS",
            EdgeType::CONTAINS => "CONTAINS",
            EdgeType::EXTENDS => "EXTENDS",
            EdgeType::IMPORTS => "IMPORTS",
            EdgeType::CallsRemoteApi => "CALLS_REMOTE_API",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "CALLS" => Some(EdgeType::CALLS),
            "CONTAINS" => Some(EdgeType::CONTAINS),
            "EXTENDS" => Some(EdgeType::EXTENDS),
            "IMPORTS" => Some(EdgeType::IMPORTS),
            "CALLS_REMOTE_API" => Some(EdgeType::CallsRemoteApi),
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
