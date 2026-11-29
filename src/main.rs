use std::collections::HashMap;

use demo_graph::graph::Graph;
use demo_graph::value::Value;

fn main() {
    // graph: Rohan knows Alex and Sam, Alex knows Sam
    let mut g = Graph::new();
    let rohan = g.add_node("Person", HashMap::from([("name".to_string(), Value::Str("Rohan".to_string()))]));
    let alex = g.add_node("Person", HashMap::from([("name".to_string(), Value::Str("Alex".to_string()))]));
    let sam = g.add_node("Person", HashMap::from([("name".to_string(), Value::Str("Sam".to_string()))]));
    g.add_edge(rohan, alex, "KNOWS").unwrap();
    g.add_edge(rohan, sam, "KNOWS").unwrap();
    g.add_edge(alex, sam, "KNOWS").unwrap();

    // names of everyone Rohan knows
    for &friend in &g.out_neighbors(rohan, "KNOWS") {
        println!("{:?}", g.get_node_prop(friend, "name"));
    }
}
