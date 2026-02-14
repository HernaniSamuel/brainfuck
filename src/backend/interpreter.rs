use crate::ast::Node;

const MEMORY_SIZE: usize = 30_000;

#[derive(Debug, Clone)]
struct VirtualMachine {
    pointer: usize,
    memory: [u8; MEMORY_SIZE],
}

impl VirtualMachine {
    fn new() -> Self {
        Self {
            pointer: 0,
            memory: [0; MEMORY_SIZE],
        }
    }

    fn next_cell(&mut self) {
        if self.pointer == MEMORY_SIZE - 1 {
            self.pointer = 0
        } else {
            self.pointer += 1
        }
    }

    fn previous_cell(&mut self) {
        if self.pointer == 0 {
            self.pointer = MEMORY_SIZE
        } else {
            self.pointer -= 1
        }
    }

    fn increment(&mut self) {
        self.memory[self.pointer] = self.memory[self.pointer].wrapping_add(1);
    }

    fn decrement(&mut self) {
        self.memory[self.pointer] = self.memory[self.pointer].wrapping_sub(1);
    }

    fn print(&self) {
        print!("{}", self.memory[self.pointer] as char)
    }

    fn input(&mut self) {
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let character: char = input.trim().chars().next().expect("Failed to read char");

        self.memory[self.pointer] = character as u8
    }
}

fn recoursive_interpret(vm: &mut VirtualMachine, instructions: &Vec<Node>) {
    for instruction in instructions {
        match instruction {
            Node::NextCell => vm.next_cell(),
            Node::PreviousCell => vm.previous_cell(),
            Node::Increment => vm.increment(),
            Node::Decrement => vm.decrement(),
            Node::Input => vm.input(),
            Node::Print => vm.print(),
            Node::Loop(content) => {
                while vm.memory[vm.pointer] > 0 {
                    recoursive_interpret(vm, content);
                }
            }
        }
    }
}

pub fn interpret(tree: Vec<Node>) {
    let mut vm: VirtualMachine = VirtualMachine::new();
    recoursive_interpret(&mut vm, &tree)
}
