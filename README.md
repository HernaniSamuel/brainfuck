Brainfuck compiler made by me without using AI. I'm making this to learn rust and compilers.

-- cinco mil células de memória de 1 byte de tamanho cada uma
-- cada célula pode ter um valor entre 0 e 255, um erro deve ser dado caso o valor ultrapasse esses limites
-- extensão .bf
-- a linguagem tem oito comandos, vamos listar eles em uma lista enumerada:
    1. ">": Acessa a célula de memória seguinte, incrementando o ponteiro
    2. "<": Acessa a célula de memória anterior, decrementando o ponteiro
    3. "+": Incrementa 1 na célula selecionada
    4. "-": Decrementa 1 na célula selecionada
    5. ".": Imprime na tela o caractere que a célula selecionada representa
    6. ",": Salva na célula o código da próxima tecla a ser pressionada 
    7. "[": Estrutura de controle que repete os comandos enquanto a célula selecionada for diferente de zero
    8. "]": Fim da estrutura


Modelando o problema
Acredito que seja melhor começar com um interpretador, uma vez que isso provavelmente irá envolver o uso de unsafe e ponteiros crus
Em um interpretador, criamos um vetor de 5000 u8 que serão iniciados em zero e que são convertidos para char sob demanda
Primeiramente, precisamos de uma AST (já que o loop é um bloco) com os comandos possíveis para desacoplar sintaxe de semantica
A AST é um enum de enums onde apenas o enum do loop pode receber mais nós, os comandos possíveis estão listados abaixo
enum Program{
    Vec<Node>,
}
enum Node{
    NextCell,
    PreviousCell,
    Increment,
    Decrement,
    Print,
    Input,
    Loop(Vec<Node>),
}

O parser recebe os tokens do lexer e os converte na AST
Tokens: IncrementPointer, DecrementPointer, IncrementValue, DecrementValue, PrintValue, InputValue, LoopStart, LoopEnd

O lexer percorre o documento ignorando tabs, whitespaces e newlines e faz uma lista de chars.as_bytes e compara com os símbolos que ele precisa
Basicamente, o lexer é uma struct que contem um índice que passa sobre todo o arquivo e lida com os símbolos convertendo eles em tokens, ignorando ou emitindo erro
O parser verifica se a gramática está correta, no caso, vendo se o loop fecha corretamente e monta a AST, o parser também é uma struct que consome os tokens do lexer
Agora vem o interpretador, que monta as células e contém um visitor da AST e executa as funções responsáveis por cada ação na memória (que é virtual no Vec<u8>)
As funções são correspondentes aos nós da AST. O limite do array, como tentar < na célula zero ou > na célula 255 será tratado como um erro
