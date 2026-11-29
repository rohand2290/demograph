# demograph

[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Edition 2024](https://img.shields.io/badge/Edition-2024-orange?style=for-the-badge&logo=rust&logoColor=white)](https://doc.rust-lang.org/edition-guide/rust-2024/)
[![GitHub](https://img.shields.io/badge/GitHub-demograph-181717?style=for-the-badge&logo=github&logoColor=white)](https://github.com/rohand2290/demograph)

[![Stars](https://img.shields.io/github/stars/rohand2290/demograph?style=for-the-badge&logo=github)](https://github.com/rohand2290/demograph/stargazers)
[![Forks](https://img.shields.io/github/forks/rohand2290/demograph?style=for-the-badge&logo=github)](https://github.com/rohand2290/demograph/forks)
[![Issues](https://img.shields.io/github/issues/rohand2290/demograph?style=for-the-badge&logo=github)](https://github.com/rohand2290/demograph/issues)
[![Last commit](https://img.shields.io/github/last-commit/rohand2290/demograph?style=for-the-badge&logo=github)](https://github.com/rohand2290/demograph/commits/main)

A small in-memory property graph in Rust, queried by a register-based virtual machine. It has no external dependencies.

## Quick start

Requires Rust 1.85 or newer.

```sh
git clone https://github.com/rohand2290/demograph.git
cd demograph
cargo run
```

The demo builds a graph where Rohan knows Alex and Sam, and Alex knows Sam. It then asks for the names of everyone Rohan knows:

```text
Some(Str("Alex"))
Some(Str("Sam"))
```

## How it works

| Module | Contents |
| --- | --- |
| [`graph`](src/graph.rs) | Labeled nodes and typed, directed edges, with a label index and neighbor lookups |
| [`value`](src/value.rs) | Property values: `Str`, `Int`, `Float`, `Bool` |
| [`vm`](src/vm.rs) | Executes a list of instructions against a graph |

The VM has 8 registers that hold node IDs and 4 cursors that iterate over lists of nodes.

| Instruction | Effect |
| --- | --- |
| `Scan` | Open a cursor over all nodes with a label |
| `Expand` | Open a cursor over a node's outgoing neighbors of one edge type |
| `Next` | Load the cursor's next node into a register, or jump to `done` if exhausted |
| `SkipIfNe` | Jump to `target` if a node property does not equal a value |
| `Emit` | Append a node property to the results |
| `Jump` | Jump to `target` |
| `Halt` | Stop execution |

## Usage

```rust
use std::collections::HashMap;

use demo_graph::graph::Graph;
use demo_graph::value::Value;
use demo_graph::vm::{Instr, Vm};

fn main() {
    let mut g = Graph::new();
    let name = Value::Str("Ada".to_string());
    g.add_node("Person", HashMap::from([("name".to_string(), name)]));

    // Emit the name of every Person
    let prog = vec![
        Instr::Scan { cursor: 0, label: "Person".to_string() },
        Instr::Next { cursor: 0, dst: 0, done: 4 },
        Instr::Emit { node: 0, key: "name".to_string() },
        Instr::Jump { target: 1 },
        Instr::Halt,
    ];

    let mut vm = Vm::new();
    vm.run(&g, &prog);
    println!("{:?}", vm.results); // [Some(Str("Ada"))]
}
```

Programs aren't validated. An out-of-range register, cursor, or jump target will panic. Use a new `Vm` for each run.
