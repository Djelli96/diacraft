//! A graph as the file says it: its nodes and edges in the order they are first mentioned, each with its attributes.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::notes::Notes;

/// The value of an attribute: its text as the file has it, and whether it was written as an HTML string (`<...>`), which only a label reads otherwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub text: Arc<str>,
    pub html: bool,
}

/// Attributes by name. Names and values keep their letter case.
pub type Map = BTreeMap<Arc<str>, Value>;

/// The attributes of one object: those its statements set, over the defaults in force where it was made. Objects made under the same defaults share them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attributes {
    pub(crate) defaults: Arc<Map>,
    pub(crate) own: Arc<Map>,
}

impl Attributes {
    /// The value of `name`, the object's own or the default, as the file wrote it, an empty one included.
    pub fn written(&self, name: &str) -> Option<&Value> {
        self.own.get(name).or_else(|| self.defaults.get(name))
    }

    /// The text of `name` when it is set to anything: an empty value is the attribute's own default.
    pub fn text(&self, name: &str) -> Option<&str> {
        self.written(name).map(|value| value.text.as_ref()).filter(|text| !text.is_empty())
    }

    /// Every attribute the object holds, each once.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        let inherited = self.defaults.iter().filter(|(name, _)| !self.own.contains_key(*name));
        inherited.chain(self.own.iter()).map(|(name, value)| (name.as_ref(), value))
    }

    /// The bytes of the values the object holds.
    pub(crate) fn text_bytes(&self) -> usize {
        self.iter().map(|(_, value)| value.text.len()).fold(0, usize::saturating_add)
    }
}

/// The port of a node an edge names after a colon: `node:first` or `node:first:second`. What `first` is, a port's name or a compass point, depends on the node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub first: Arc<str>,
    pub second: Option<Arc<str>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub name: Arc<str>,
    pub attributes: Attributes,
}

/// An edge from its tail to its head, both places in [`Graph::nodes`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub tail: usize,
    pub head: usize,
    pub tail_port: Option<Port>,
    pub head_port: Option<Port>,
    pub attributes: Attributes,
}

/// A subgraph that is drawn with a frame in the graph language: its name says so, or its attribute `cluster`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cluster {
    /// Empty for a subgraph with no name.
    pub name: Arc<str>,
}

/// The first graph of a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub directed: bool,
    /// Empty for a graph with no name.
    pub name: Arc<str>,
    pub attributes: Attributes,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub clusters: Vec<Cluster>,
    /// The attributes subgraphs set, each name once for each subgraph, in the order they were set.
    pub(crate) subgraph_attributes: Vec<Arc<str>>,
    /// What the language itself could not keep: further graphs, text that is not UTF-8, numerals followed by letters.
    pub notes: Notes,
}

impl Graph {
    /// The name of `edge`: its tail, the graph's edge operator and its head, no longer than `most` characters.
    pub fn edge_name(&self, edge: &Edge, most: usize) -> String {
        let name = |at: usize| self.nodes.get(at).map_or("", |node| node.name.as_ref());
        let operator = if self.directed { "->" } else { "--" };
        name(edge.tail).chars().chain(operator.chars()).chain(name(edge.head).chars()).take(most).collect()
    }
}
