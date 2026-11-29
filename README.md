# demograph


A small in-memory property graph in Rust. It has no external dependencies.

## Quick start

Requires Rust 1.85 or newer.

```sh
git clone https://github.com/rohand2290/demograph.git
cd demograph
cargo run
```

The demo builds a graph where Rohan knows Alex and Sam, and Alex knows Sam. It then prints the names of everyone Rohan knows:

```text
Some(Str("Alex"))
Some(Str("Sam"))
```

## How it works

| Module | Contents |
| --- | --- |
| [`graph`](src/graph.rs) | Labeled nodes and typed, directed edges, with a label index and neighbor lookups |
| [`value`](src/value.rs) | Property values: `Str`, `Int`, `Float`, `Bool` |

## Usage

```rust
use std::collections::HashMap;

use demo_graph::graph::Graph;
use demo_graph::value::Value;

fn main() {
    let mut g = Graph::new();
    let name = Value::Str("Ada".to_string());
    g.add_node("Person", HashMap::from([("name".to_string(), name)]));

    // Print the name of every Person
    for &id in g.find_by_label("Person") {
        println!("{:?}", g.get_node_prop(id, "name")); // Some(Str("Ada"))
    }
}
```

`out_neighbors` and `in_neighbors` panic if the node ID doesn't exist.

## Roadmap

- Write operations (updating and deleting nodes, edges, and properties)
- A write-ahead log for durability
