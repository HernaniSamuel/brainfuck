#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    IncrementPointer, // >
    DecrementPointer, // <
    IncrementValue,   // +
    DecrementValue,   // -
    PrintValue,       // .
    InputValue,       // ,
    LoopStart,        // [
    LoopEnd,          // ]
    EOF,              // End of file
}

pub fn tokenize(source: String) -> Result<Vec<Token>, String> {
    // transform string into a vector of chars to make easy to iterate
    let source_chars: Vec<char> = source.chars().collect();
    // create the vector of tokens that will be returned
    let mut tokens: Vec<Token> = Vec::new();
    // iterate and populate tokens and handle errors
    for character in source_chars {
        match character {
            '>' => tokens.push(Token::IncrementPointer),
            '<' => tokens.push(Token::DecrementPointer),
            '+' => tokens.push(Token::IncrementValue),
            '-' => tokens.push(Token::DecrementValue),
            '.' => tokens.push(Token::PrintValue),
            ',' => tokens.push(Token::InputValue),
            '[' => tokens.push(Token::LoopStart),
            ']' => tokens.push(Token::LoopEnd),
            ' ' | '\t' | '\n' | '\r' => {}
            _ => return Err(format!(" there is an invalid symbol '{}'", character)),
        }
    }
    tokens.push(Token::EOF);
    Ok(tokens)
}
