use std::collections::HashMap;

use demo_graph::graph::Graph;
use demo_graph::value::Value;
use demo_graph::vm::{Instr, Vm};


fn main() {
    // graph: Rohan knows Alex and Sam, Alex knows Sam
    let mut g = Graph::new();
    let rohan = g.add_node("Person", HashMap::from([("name".to_string(), Value::Str("Rohan".to_string()))]));
    let alex = g.add_node("Person", HashMap::from([("name".to_string(), Value::Str("Alex".to_string()))]));
    let sam = g.add_node("Person", HashMap::from([("name".to_string(), Value::Str("Sam".to_string()))]));
    g.add_edge(rohan, alex, "KNOWS");
    g.add_edge(rohan, sam, "KNOWS");
    g.add_edge(alex, sam, "KNOWS");

    // program: names of everyone Rohan knows
    let prog = vec![
        Instr::Scan { cursor: 0, label: "Person".to_string() },                                                  // 0
        Instr::Next { cursor: 0, dst: 0, done: 7 },                                                              // 1
        Instr::SkipIfNe { node: 0, key: "name".to_string(), value: Value::Str("Rohan".to_string()), target: 1 }, // 2
        Instr::Expand { cursor: 1, from: 0, edge_type: "KNOWS".to_string() },                                    // 3
        Instr::Next { cursor: 1, dst: 1, done: 1 },                                                              // 4
        Instr::Emit { node: 1, key: "name".to_string() },                                                        // 5
        Instr::Jump { target: 4 },                                                                               // 6
        Instr::Halt,                                                                                             // 7
    ];

    let mut vm = Vm::new();
    vm.run(&g, &prog);

    for r in &vm.results {
        println!("{:?}", r);
    }
}
