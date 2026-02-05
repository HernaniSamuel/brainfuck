#[derive(Debug, Clone)]
pub enum Node {
    NextCell,
    PreviousCell,
    Increment,
    Decrement,
    Print,
    Input,
    Loop(Vec<Node>),
}
