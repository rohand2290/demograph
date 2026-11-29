use std::collections::HashMap;

use crate::value::Value;

#[derive(Debug)]
pub struct Node {
    pub id: usize,
    pub label: String,
    pub props: HashMap<String, Value>,
    out_edges: Vec<usize>, // edges leaving this node
    in_edges: Vec<usize>,  // edges arriving at this node
}

#[derive(Debug)]
pub struct Edge {
    pub id: usize,
    pub edge_type: String,
    pub src: usize,
    pub dest: usize,
    pub props: HashMap<String, Value>,
}

#[derive(Default)]
pub struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    label_index: HashMap<String, Vec<usize>>,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, label: &str, props: HashMap<String, Value>) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node {
            id,
            label: label.to_string(),
            props,
            out_edges: Vec::new(),
            in_edges: Vec::new(),
        });
        self.label_index
            .entry(label.to_string())
            .or_default()
            .push(id);
        id
    }

    pub fn add_edge(&mut self, src: usize, dest: usize, edge_type: &str) -> usize {
        let id = self.edges.len();
        self.edges.push(Edge {
            id,
            edge_type: edge_type.to_string(),
            src,
            dest,
            props: HashMap::new(),
        });
        self.nodes[src].out_edges.push(id);
        self.nodes[dest].in_edges.push(id);
        id
    }

    pub fn get_node_by_id(&self, id: usize) -> Option<&Node> {
        self.nodes.get(id)
    }

    pub fn get_edge_by_id(&self, id: usize) -> Option<&Edge> {
        self.edges.get(id)
    }

    pub fn get_node_prop(&self, id: usize, key: &str) -> Option<&Value> {
        self.get_node_by_id(id)?.props.get(key)
    }

    pub fn get_edge_prop(&self, id: usize, key: &str) -> Option<&Value> {
        self.get_edge_by_id(id)?.props.get(key)
    }

    pub fn find_by_label(&self, label: &str) -> &[usize] {
        self.label_index
            .get(label)
            .map(|ids| ids.as_slice())
            .unwrap_or(&[])
    }

    pub fn out_neighbors(&self, id: usize, edge_type: &str) -> Vec<usize> {
        let node: &Node = self.get_node_by_id(id).unwrap();
        let mut matching = Vec::new();
        for &edge in &node.out_edges {
            if self.edges[edge].edge_type == edge_type {
                matching.push(self.edges[edge].dest);
            }
        }
        matching
    }

    pub fn in_neighbors(&self, id: usize, edge_type: &str) -> Vec<usize> {
        let node: &Node = self.get_node_by_id(id).unwrap();
        let mut matching = Vec::new();
        for &edge in &node.in_edges {
            if self.edges[edge].edge_type == edge_type {
                matching.push(self.edges[edge].src);
            }
        }
        matching
    }
}
