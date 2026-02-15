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

/*  
    Previously, the lexer would throw an error in cases where a symbol was not recognized, 
    but I realized that this hindered the running of older .bf files,
    so I decided to change the lexer's behavior to simply ignore those symbols. 
*/

pub fn tokenize(source: String) -> Result<Vec<Token>, String> {
    // transform string into a vector of chars to make easy to iterate
    let source_chars: Vec<char> = source.chars().collect();
    // create the vector of tokens that will be returned
    let mut tokens: Vec<Token> = Vec::new();
    // iterate and populate tokens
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
            _ => {/* Ignoring not recognized symbols */},
        }
    }
    tokens.push(Token::EOF);
    Ok(tokens)
}
