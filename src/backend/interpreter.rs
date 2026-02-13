use crate::ast::Node;
pub fn interpret(tree: Vec<Node>) {
    println!("Interpreting...");
    for node in tree {
        println!("{:?}", node)
    }
} 