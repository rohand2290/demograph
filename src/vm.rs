use crate::{graph::Graph, value::Value};

const NUM_REGISTERS: usize = 8;
const NUM_CURSORS: usize = 4;


#[derive(Debug)]
pub enum Instr {
    Scan { cursor: usize, label: String },
    Expand { cursor: usize, from: usize, edge_type: String },
    Next { cursor: usize, dst: usize, done: usize },
    SkipIfNe { node: usize, key: String, value: Value, target: usize },
    Emit { node: usize, key: String },
    Jump { target: usize },
    Halt,
}

struct Cursor {
    items: Vec<usize>,
    pos: usize
}


pub struct Vm {
    pc: usize,
    registers: [usize; NUM_REGISTERS],
    cursors: [Cursor; NUM_CURSORS],
    pub results: Vec<Option<Value>>,

}


impl Vm {

    pub fn new() -> Self {
        Vm {
            pc: 0,
            registers: [0; NUM_REGISTERS],
            cursors: std::array::from_fn(|_| Cursor { items: Vec::new(), pos: 0 }),
            results: Vec::new()
        }
    }

    pub fn run(&mut self, graph: &Graph, instructions: &[Instr]){
        loop {
            match &instructions[self.pc] {
                Instr::Scan { cursor, label } => {
                    self.cursors[*cursor] = Cursor {
                        items: graph.find_by_label(label).to_vec(),
                        pos: 0,
                    };
                    self.pc += 1;
                },
                Instr::Expand { cursor, from, edge_type } => {
                    let node = self.registers[*from];
                    self.cursors[*cursor] = Cursor {
                        items: graph.out_neighbors(node, edge_type),
                        pos: 0
                    };
                    self.pc += 1;
                },
                Instr::Next { cursor, dst, done } => {
                    let c = &mut self.cursors[*cursor];
                    if c.pos < c.items.len() {
                        self.registers[*dst] = c.items[c.pos];
                        c.pos += 1;
                        self.pc += 1;
                    } else {
                    self.pc = *done;
                    }
                }
                Instr::SkipIfNe { node, key, value, target } => {
                    let id = self.registers[*node];
                    if graph.get_node_prop(id, key) == Some(value) {
                        self.pc += 1;
                    } else {
                        self.pc = *target;
                    }
                }
                Instr::Emit { node, key } => {
                    let id = self.registers[*node];
                    self.results.push(graph.get_node_prop(id, key).cloned());
                    self.pc += 1;
                }
                Instr::Jump { target } => self.pc = *target,
                Instr::Halt => return,
            }
        }

    }

}
