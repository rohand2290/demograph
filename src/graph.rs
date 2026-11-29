use std::collections::HashMap;

use crate::value::Value;


#[derive(Debug)]
pub enum GraphError {
    NodeNotFound(usize),
    EdgeNotFound(usize),
}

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

// Deleted nodes/edges leave a `None` tombstone in their slot. Slots are never
// reused, so ids stay stable (important for deterministic WAL replay).
#[derive(Default)]
pub struct Graph {
    nodes: Vec<Option<Node>>,
    edges: Vec<Option<Edge>>,
    label_index: HashMap<String, Vec<usize>>,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, label: &str, props: HashMap<String, Value>) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Some(Node {
            id,
            label: label.to_string(),
            props,
            out_edges: Vec::new(),
            in_edges: Vec::new(),
        }));
        self.label_index
            .entry(label.to_string())
            .or_default()
            .push(id);
        id
    }

    pub fn add_edge(&mut self, src: usize, dest: usize, edge_type: &str) -> Result<usize, GraphError> {
        // Check if src and dest nodes exist
        if self.get_node_by_id(src).is_none() {
            return Err(GraphError::NodeNotFound(src));
        }

        if self.get_node_by_id(dest).is_none() {
            return Err(GraphError::NodeNotFound(dest));
        }

        let id = self.edges.len();
        self.edges.push(Some(Edge {
            id,
            edge_type: edge_type.to_string(),
            src,
            dest,
            props: HashMap::new(),
        }));
        // Both nodes were checked above, so these unwraps cannot fail.
        self.get_node_by_id_mut(src).unwrap().out_edges.push(id);
        self.get_node_by_id_mut(dest).unwrap().in_edges.push(id);
        Ok(id)
    }

    /// Deletes an edge and unlinks it from its endpoint nodes.
    pub fn delete_edge(&mut self, id: usize) -> Result<Edge, GraphError> {
        let edge = self
            .edges
            .get_mut(id)
            .and_then(Option::take)
            .ok_or(GraphError::EdgeNotFound(id))?;
        if let Some(n) = self.get_node_by_id_mut(edge.src) {
            n.out_edges.retain(|&e| e != id);
        }
        if let Some(n) = self.get_node_by_id_mut(edge.dest) {
            n.in_edges.retain(|&e| e != id);
        }
        Ok(edge)
    }

    /// Deletes a node, cascading to every edge incident to it.
    pub fn delete_node(&mut self, id: usize) -> Result<Node, GraphError> {
        let node = self.get_node_by_id(id).ok_or(GraphError::NodeNotFound(id))?;
        let incident: Vec<usize> = node
            .out_edges
            .iter()
            .chain(&node.in_edges)
            .copied()
            .collect();
        for e in incident {
            self.delete_edge(e);
        }

        let node = self.nodes[id].take().unwrap();
        if let Some(ids) = self.label_index.get_mut(&node.label) {
            ids.retain(|&x| x != id);
            if ids.is_empty() {
                self.label_index.remove(&node.label);
            }
        }
        Ok(node)
    }

    pub fn get_node_by_id(&self, id: usize) -> Option<&Node> {
        self.nodes.get(id)?.as_ref()
    }

    pub fn get_edge_by_id(&self, id: usize) -> Option<&Edge> {
        self.edges.get(id)?.as_ref()
    }

    fn get_node_by_id_mut(&mut self, id: usize) -> Option<&mut Node> {
        self.nodes.get_mut(id)?.as_mut()
    }

    fn get_edge_by_id_mut(&mut self, id: usize) -> Option<&mut Edge> {
        self.edges.get_mut(id)?.as_mut()
    }

    pub fn get_node_prop(&self, id: usize, key: &str) -> Option<&Value> {
        self.get_node_by_id(id)?.props.get(key)
    }

    pub fn set_node_prop(&mut self, id: usize, key: &str, value: Value) -> Result<Option<Value>, GraphError> {
        let node = self.get_node_by_id_mut(id).ok_or(GraphError::NodeNotFound(id))?;
        Ok(node.props.insert(key.to_string(), value))
    }

    pub fn remove_node_prop(&mut self, id: usize, key: &str) -> Result<Option<Value>, GraphError> {
        let node = self.get_node_by_id_mut(id).ok_or(GraphError::NodeNotFound(id))?;
        Ok(node.props.remove(key))
    }

    pub fn get_edge_prop(&self, id: usize, key: &str) -> Option<&Value> {
        self.get_edge_by_id(id)?.props.get(key)
    }

    pub fn set_edge_prop(&mut self, id: usize, key: &str, value: Value) -> Result<Option<Value>, GraphError> {
        let edge = self.get_edge_by_id_mut(id).ok_or(GraphError::EdgeNotFound(id))?;
        Ok(edge.props.insert(key.to_string(), value))
    }

    pub fn remove_edge_prop(&mut self, id: usize, key: &str) -> Result<Option<Value>, GraphError> {
        let edge = self.get_edge_by_id_mut(id).ok_or(GraphError::EdgeNotFound(id))?;
        Ok(edge.props.remove(key))
    }


    pub fn find_by_label(&self, label: &str) -> &[usize] {
        self.label_index
            .get(label)
            .map(|ids| ids.as_slice())
            .unwrap_or(&[])
    }

    /// Destinations of `id`'s outgoing edges of the given type.
    /// Returns an empty Vec if the node does not exist or was deleted.
    pub fn out_neighbors(&self, id: usize, edge_type: &str) -> Vec<usize> {
        let Some(node) = self.get_node_by_id(id) else {
            return Vec::new();
        };
        node.out_edges
            .iter()
            .filter_map(|&e| self.get_edge_by_id(e))
            .filter(|e| e.edge_type == edge_type)
            .map(|e| e.dest)
            .collect()
    }

    /// Sources of `id`'s incoming edges of the given type.
    /// Returns an empty Vec if the node does not exist or was deleted.
    pub fn in_neighbors(&self, id: usize, edge_type: &str) -> Vec<usize> {
        let Some(node) = self.get_node_by_id(id) else {
            return Vec::new();
        };
        node.in_edges
            .iter()
            .filter_map(|&e| self.get_edge_by_id(e))
            .filter(|e| e.edge_type == edge_type)
            .map(|e| e.src)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(g: &mut Graph) -> usize {
        g.add_node("Person", HashMap::new())
    }

    #[test]
    fn delete_edge_unlinks_endpoints() {
        let mut g = Graph::new();
        let a = person(&mut g);
        let b = person(&mut g);
        let e = g.add_edge(a, b, "KNOWS").unwrap();

        let removed = g.delete_edge(e).unwrap();
        assert_eq!(removed.id, e);
        assert!(g.get_edge_by_id(e).is_none());
        assert!(g.out_neighbors(a, "KNOWS").is_empty());
        assert!(g.in_neighbors(b, "KNOWS").is_empty());
        assert!(matches!(g.delete_edge(e), Err(GraphError::EdgeNotFound(_))));
    }

    #[test]
    fn delete_node_cascades_edges_and_label_index() {
        let mut g = Graph::new();
        let a = person(&mut g);
        let b = person(&mut g);
        let c = person(&mut g);
        let ab = g.add_edge(a, b, "KNOWS").unwrap();
        let cb = g.add_edge(c, b, "KNOWS").unwrap();
        let ac = g.add_edge(a, c, "KNOWS").unwrap();

        g.delete_node(b).unwrap();

        assert!(g.get_node_by_id(b).is_none());
        assert!(g.get_edge_by_id(ab).is_none());
        assert!(g.get_edge_by_id(cb).is_none());
        assert!(g.get_edge_by_id(ac).is_some());
        assert_eq!(g.out_neighbors(a, "KNOWS"), vec![c]);
        assert!(g.out_neighbors(c, "KNOWS").is_empty());
        assert_eq!(g.find_by_label("Person"), &[a, c]);
        assert!(g.out_neighbors(b, "KNOWS").is_empty());
    }

    #[test]
    fn delete_node_with_self_loop() {
        let mut g = Graph::new();
        let a = person(&mut g);
        let e = g.add_edge(a, a, "LIKES").unwrap();
        g.delete_node(a).unwrap();
        assert!(g.get_edge_by_id(e).is_none());
        assert!(g.find_by_label("Person").is_empty());
    }

    #[test]
    fn ids_are_not_reused_after_delete() {
        let mut g = Graph::new();
        let a = person(&mut g);
        g.delete_node(a).unwrap();
        let b = person(&mut g);
        assert_ne!(a, b);
        assert!(g.get_node_by_id(a).is_none());
    }

    #[test]
    fn operations_on_deleted_node_fail() {
        let mut g = Graph::new();
        let a = person(&mut g);
        let b = person(&mut g);
        g.delete_node(a).unwrap();

        assert!(matches!(g.add_edge(a, b, "KNOWS"), Err(GraphError::NodeNotFound(_))));
        assert!(matches!(
            g.set_node_prop(a, "k", Value::Int(1)),
            Err(GraphError::NodeNotFound(_))
        ));
        assert!(matches!(g.remove_node_prop(a, "k"), Err(GraphError::NodeNotFound(_))));
        assert!(g.get_node_prop(a, "k").is_none());
        assert!(matches!(g.delete_node(a), Err(GraphError::NodeNotFound(_))));
    }
}
