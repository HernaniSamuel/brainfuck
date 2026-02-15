## brainfuck
<br>
This is an implementation of the brainfuck language made in rust by myself.
<br>
Brainfuck is an esoteric programming language, created by Urban Müller in 1993, notorious for its extreme minimalism. Consisting of just 8 commands, it is a Turing-complete language, designed to challenge programmers, not for practical use. It works based on a memory tape, pointers, increment/decrement of values ​​and loops, being famous for its obscure and difficult to read syntax.
<br>
In my implementation, I chose to use 30000 memory cells with wrapping and a pointer also with wrapping, replicating the behavior of the original version.
<br>
The brainfuck language consists of commands: "+" increments the cell by 1, "-" decrements the cell by 1, ">" advances one cell, "<" regresses 1 cell, "." shows the character in the cell, "," allows inserting a character into the cell via user input, "[" opens loop, "]" closes loop.
<br>
</br> The way to use it is to type this command 'brainfuck file.bf' in the terminal, correctly passing the path to the bf file <br>
I chose to modularize the software well and clearly divide responsibilities, which may sound overkill but makes sense in a learning and experimentation context.
<br>
I divided the software into lexer, parser, ast and backend/interpreter (I plan to continue the project by adding a compiler, JIT and optimizations)
<br>
Lexer:
<ul>
<li>Analyzes the source code, ignoring unknown symbols </li>
<li>Generates tokens according to symbols found in the source code</li>
<li>I made the lexer more permissive with unlisted symbols so that old code with comments can run without problems.</li>
</ul>
<br>
parser
<ul>
<li>Responsible for ensuring that tokens follow the grammar of the language</li>
<li>The parser starts by analyzing whether the loops (nested or not) are correctly closed, that is, whether for each "[" there is a "]", parser throws an error if loop grammar is wrong.</li>
<li>After that, given the simplicity of the language's grammar, the parser simply performs recursive pattern matching between the tokens coming from the lexer and the AST nodes to build the AST that represents the structure of the source code</li>
</ul>
<br>
AST - Abstract Syntax Tree - contains nodes that represents the intention of the code, here the syntax and grammar were solved and just the structure of the intention keep going to the backend. You can see the nodes in the enum Node in ast.rs 
<br>
For now, the backend only has the interpreter without optimizations yet, I intend to make a compiler, JIT, optimizations and a much more robust backend after I learn more about the low level through my Chip8 implementation project.
The interpreter works like this
<ul>
<li>A structure containing an array with 30000 elements of type u8 and a pointer of type usize. The structure is called VirtualMachine</li>
<li>When the pointer reaches the maximum value of the array, it returns to zero when incremented. The same occurs with the value of the memory cell when it reaches the value of 255, returning to 0</li>
<li>Just as the maximum value returns to 0 when increasing, a similar behavior also occurs when decreasing, when decreasing by 0 it returns to the maximum value</li>
<li>Each possible operation in brainfuck becomes a function of the VirtualMachine structure that allows you to modify the value of its pointer or elements of type u8 (memory cells)</li>
</ul>
I really enjoyed developing this project in Rust due to the immense help that the language provides in terms of feedback before even compiling the code, which helped to make the code much more robust, formatted and semantically correct before even seeing it working. Rust is actually a very special language in the sense that it fits into the brain and forces you to use software engineering and think in terms of memory, types and valid states.
<br>
Despite being a little annoying and sometimes hasty, the feedback from rust-analyzer combined with cargo clippy and cargo fmt helped me a lot in developing robust and correct code by writing everything manually (without using AI directly in the code). Rust is the only language that allows you to write code manually without letting you go crazy at runtime with hidden errors and sinister edge cases.
<br>
This project taught me a lot about the security, stability and robustness that the Rust language offers. I learned a lot about error and exception handling using result/option, modularization with mod/pub and about the language's ownership system.
<br>
I hope to return to this project soon to make a more robust and optimized backend. In the meantime, I'll be implementing Chip8 in Rust as well!