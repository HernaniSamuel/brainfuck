use crate::ast::Node;
use crate::lexer::Token;

// Check if all [ have its own ]
fn check_loop_integrity(tokens: Vec<Token>) -> Result<bool, String> {
    let mut loop_start_counter: i32 = 0;
    for token in tokens {
        if token == Token::LoopStart {
            loop_start_counter += 1;
        }
        if token == Token::LoopEnd {
            loop_start_counter -= 1;
        }
        if loop_start_counter < 0 {
                return Err("Unbalanced loop".to_string());
        }
    }
    if loop_start_counter != 0 {
        Err("Unbalanced loop".to_string())
    } else {
        Ok(true)
    }
}

pub fn parse(tokens: Vec<Token>) -> Result<Vec<Node>, String> {
    let mut nodes: Vec<Node> = Vec::new();
    let mut index: usize = 0;
    match check_loop_integrity(tokens.clone()) {
        Ok(_) => {}
        Err(e) => return Err(e),
    }
    while index < tokens.len() {
        match parse_common(&tokens, &mut index) {
            Ok(Some(node)) => nodes.push(node),
            Ok(None) => { /* ignore */ }
            Err(e) => return Err(e),
        };
        index += 1;
    }

    // return
    Ok(nodes)
}

fn parse_common(tokens: &Vec<Token>, index: &mut usize) -> Result<Option<Node>, String> {
    let token: &Token = &tokens[*index];
    match token {
        Token::IncrementPointer => Ok(Some(Node::NextCell)),
        Token::DecrementPointer => Ok(Some(Node::PreviousCell)),
        Token::IncrementValue => Ok(Some(Node::Increment)),
        Token::DecrementValue => Ok(Some(Node::Decrement)),
        Token::InputValue => Ok(Some(Node::Input)),
        Token::PrintValue => Ok(Some(Node::Print)),
        Token::LoopStart => Ok(Some(Node::Loop(parse_loop(index, &tokens)?))),
        Token::LoopEnd => Ok(None),
        Token::EOF => Ok(None),
    }
}

// recoursive function calls for internal loops 
fn parse_loop(index: &mut usize, tokens: &Vec<Token>) -> Result<Vec<Node>, String> {
    let mut loop_content: Vec<Node> = Vec::new();
    *index += 1;
    while tokens[*index] != Token::LoopEnd {
        match parse_common(&tokens, index) {
            Ok(Some(node)) => loop_content.push(node),
            Ok(None) => { /* ignore */ }
            Err(e) => return Err(e),
        };
        *index += 1;
    }
        
    // return
    Ok(loop_content)
}
