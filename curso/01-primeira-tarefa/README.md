# Módulo 1: Uma tarefa na tela

**Ao final você terá** uma tarefa formatada na tela, como `[x] 1: Estudar Rust`, e saberá usar variáveis, tipos, textos e funções.

Os exemplos da aula falam de **livros**. Na prática, você aplica as mesmas ideias às **tarefas**.

Para testar um exemplo curto, coloque-o dentro de `fn main() { ... }` no seu `src/main.rs` e rode `cargo run`. Antes da prática, volte o arquivo ao que era.

## 1. Variáveis

```rust
let titulo = "Dom Casmurro";
println!("Livro: {titulo}");
```

`let` cria uma variável, e `{titulo}` dentro do texto mostra o valor dela.

Por padrão, uma variável **não pode mudar**. Este código não compila:

```rust
let paginas_lidas = 10;
paginas_lidas = 25;
println!("{paginas_lidas}");
```

```text
error[E0384]: cannot assign twice to immutable variable `paginas_lidas`
...
help: consider making this binding mutable
  |
2 |     let mut paginas_lidas = 10;
  |         +++
```

Para permitir a mudança, use `mut`:

```rust
let mut paginas_lidas = 10;
println!("Li {paginas_lidas} páginas");
paginas_lidas = 25;
println!("Agora li {paginas_lidas} páginas");
```

Assim, quem lê o código sabe de imediato o que pode mudar.

## 2. Tipos

Todo valor tem um tipo, conhecido na compilação. Em geral o Rust o descobre sozinho, mas você pode escrevê-lo:

```rust
let paginas: u32 = 256;
let nota: f64 = 4.5;
let lido: bool = true;
let inicial: char = 'D';
```

| Tipo | Guarda |
|---|---|
| `u8`, `u32`, `u64` | Inteiros sem sinal, de 8, 32 e 64 bits |
| `i32`, `i64` | Inteiros com sinal. `i32` é o padrão |
| `usize` | Inteiro sem sinal usado para tamanhos e posições |
| `f64` | Números com casas decimais |
| `bool` | `true` ou `false` |
| `char` | Um caractere, entre aspas **simples** |

## 3. `if` produz um valor

```rust
let lido = true;
let situacao = if lido { "lido" } else { "na fila" };
println!("Dom Casmurro: {situacao}");
```

```text
Dom Casmurro: lido
```

Se `lido` for `true`, `situacao` recebe `"lido"`. Se for `false`, recebe `"na fila"`.

Os dois lados precisam ter o mesmo tipo, e não há ponto e vírgula dentro das chaves.

## 4. Dois tipos de texto: `&str` e `String`

```rust
let fixo = "Dom Casmurro";               // &str
let mut dinamico = String::from("Dom");  // String
dinamico.push_str(" Casmurro");
```

- **`String`** é dona do texto. Pode crescer e ser alterada.
- **`&str`** é uma visão de um texto que está guardado em outro lugar. Serve para ler. Textos entre aspas no código são `&str`.

São tipos diferentes, e misturá-los é um erro muito comum:

```text
error[E0308]: mismatched types
  |
2 |     let autor: String = "Machado de Assis";
  |                ------   ^^^^^^^^^^^^^^^^^^ expected `String`, found `&str`
  |                |
  |                expected due to this
  |
help: try using a conversion method
  |
2 |     let autor: String = "Machado de Assis".to_string();
  |                                           ++++++++++++
```

Para converter:

- De `&str` para `String`: `"texto".to_string()` ou `String::from("texto")`.
- De `String` para `&str`: coloque `&` na frente, como em `&dinamico`.

O significado completo de "ser dona" e do `&` é o tema do módulo 3. Até lá, use esta regra: **para receber um texto em uma função, use `&str`; para devolver um texto novo, use `String`.**

## 5. Funções

Uma função dá nome a um trecho de código, para usá-lo várias vezes. Veja a mesma tarefa feita sem função e depois com ela.

**Sem função**, tudo fica dentro de `main`:

```rust
fn main() {
    let titulo = String::from("Dom Casmurro");
    let paginas: u32 = 256;
    let lido = true;

    let situacao = if lido { "lido" } else { "na fila" };
    println!("{titulo} ({paginas} páginas): {situacao}");
}
```

**Com função**, a parte que monta o texto sai de `main`:

```rust
fn descrever_livro(titulo: &str, paginas: u32, lido: bool) -> String {
    let situacao = if lido { "lido" } else { "na fila" };
    format!("{titulo} ({paginas} páginas): {situacao}")
}

fn main() {
    let titulo = String::from("Dom Casmurro");
    let paginas: u32 = 256;
    let lido = true;

    println!("{}", descrever_livro(&titulo, paginas, lido));
}
```

Os dois programas mostram a mesma coisa:

```text
Dom Casmurro (256 páginas): lido
```

O que mudou de um para o outro:

1. **A função fica fora de `main`**, antes ou depois dela. A ordem não importa.
2. **A primeira linha é a assinatura.** Ela diz o nome, o que a função recebe e o que devolve:

   ```text
   fn descrever_livro(titulo: &str, paginas: u32, lido: bool) -> String
      nome            o que recebe, cada um com seu tipo         o que devolve
   ```

3. **`println!` virou `format!`.** Os dois montam o texto do mesmo jeito, mas `println!` o mostra na tela, e `format!` o devolve como `String`.
4. **A última linha da função não tem ponto e vírgula.** É assim que se diz "este é o valor devolvido".
5. **`main` chama a função** pelo nome, passando os valores na mesma ordem da assinatura. `titulo` vai com `&` porque é uma `String` e a função recebe `&str`.
6. **`println!("{}", ...)`** mostra o que a função devolveu. Dentro das chaves só cabem nomes de variáveis. Para uma chamada de função, deixe `{}` vazio e escreva a chamada depois da vírgula.

Se você puser ponto e vírgula no final, a função deixa de devolver o valor:

```text
error[E0308]: mismatched types
 --> src/main.rs:1:21
  |
1 | fn dobro(n: u32) -> u32 {
  |    -----            ^^^ expected `u32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     n * 2;
  |          - help: remove this semicolon to return this value
```

O `()` significa "nenhum valor".

## Prática

Você vai fazer com uma tarefa o mesmo caminho que a seção 5 fez com um livro: primeiro tudo em `main`, depois com uma função. São cinco passos. **Rode `cargo run` ao fim de cada um** e só avance quando a saída bater.

O ponto de partida é o `src/main.rs` do módulo 0:

```rust
fn main() {
    println!("Lista de Tarefas");
    println!("================");
}
```

### Passo 1: mostrar o título

Dentro de `main`, abaixo dos dois `println!`:

1. Crie a variável `titulo`, uma `String` com o texto `Estudar Rust`. (Seção 4)
2. Mostre-a com `println!`. (Seção 1)

```text
Lista de Tarefas
================
Estudar Rust
```

### Passo 2: mostrar o número

1. Acima de `titulo`, crie a variável `id`, do tipo `u32`, com o valor `1`. (Seção 2)
2. Mude o `println!` do título para mostrar o número, dois-pontos, um espaço e o título.

```text
Lista de Tarefas
================
1: Estudar Rust
```

### Passo 3: mostrar se está concluída

1. Abaixo de `titulo`, crie a variável `concluida` com o valor `false`.
2. Abaixo dela, crie a variável `marca` usando um `if`: ela vale `"x"` se `concluida` for verdadeira e `" "` (um espaço entre aspas) se não for. O modelo é a variável `situacao`. (Seção 3)
3. Mude o `println!` para começar com `[{marca}]`. Os colchetes são texto comum.

```text
Lista de Tarefas
================
[ ] 1: Estudar Rust
```

Troque `false` por `true` e rode de novo: deve aparecer `[x]`. Depois volte para `false`.

### Passo 4: criar a função

A saída não muda neste passo, só a organização do código. O modelo é a comparação "sem função" e "com função" da seção 5.

1. **Fora** de `main`, acima dela, copie este esqueleto:

   ```rust
   fn formatar_tarefa(id: u32, titulo: &str, concluida: bool) -> String {
       // primeiro: a linha que cria `marca`
       // depois: o texto montado com `format!`, sem ponto e vírgula no final
   }
   ```

2. Recorte de `main` a linha que cria `marca` e cole-a no lugar do primeiro comentário.
3. No lugar do segundo comentário, escreva o mesmo texto do seu `println!`, agora com `format!` e sem `;`.
4. Em `main`, troque o `println!` da tarefa por um que mostre o resultado de `formatar_tarefa`, passando `id`, `titulo` e `concluida`. Lembre-se do `&` em `titulo`.

### Passo 5: concluir a tarefa

Neste passo o programa vai **parar de compilar por um momento**. É de propósito: você vai encontrar um erro e corrigi-lo com a ajuda do compilador.

Confira antes se `concluida` começa em `false`.

1. No fim de `main`, depois do `println!` da tarefa, acrescente uma linha que muda `concluida` para `true`. Não escreva `let`: a variável já existe.
2. Abaixo dessa linha nova, repita o `println!` da tarefa, igual ao primeiro.
3. Rode `cargo run`. Em vez da saída, aparece este erro:

   ```text
   error[E0384]: cannot assign twice to immutable variable `concluida`
   ```

   Ele diz que `concluida` não pode mudar de valor, porque foi criada sem permissão para isso.

4. Corrija a linha em que `concluida` **é criada**, e não a linha apontada pelos `^^^`. A parte `help:` do erro mostra o que acrescentar. É o mesmo caso de `paginas_lidas`, na seção 1.
5. Rode de novo. Agora a saída deve ser:

```text
Lista de Tarefas
================
[ ] 1: Estudar Rust
[x] 1: Estudar Rust
```

Para terminar, rode `cargo fmt` e `cargo clippy`. Não deve sobrar nenhum aviso.

### Se travar

| O compilador diz | Verifique |
|---|---|
| `expected &str, found String` | Faltou o `&` antes de `titulo` na chamada da função |
| `expected String, found ()` | Sobrou um `;` no fim da linha do `format!` |
| `cannot find value marca in this scope` | `marca` foi criada em uma função e usada em outra. No passo 4, ela só existe dentro de `formatar_tarefa` |
| `cannot assign twice to immutable variable` | Faltou `mut` na criação da variável |

Quando terminar, compare com a [solução da prática](solucao.md). Seu código não precisa ser idêntico.

## Exercícios

Continue no mesmo `src/main.rs`.

### Exercício 1: uma função para a marca

Hoje `formatar_tarefa` faz duas coisas: escolhe a marca e monta o texto. Separe a primeira em outra função.

1. Crie, fora de `main`, a função `fn marcador(concluida: bool) -> char`.
2. Dentro dela, ponha só o `if`. Como o tipo devolvido é `char`, use aspas simples: `'x'` e `' '`.
3. Em `formatar_tarefa`, a variável `marca` passa a receber o resultado de `marcador(concluida)`.

A saída do programa continua igual.

### Exercício 2: prioridade

Faça a tarefa mostrar também uma prioridade:

```text
[ ] 1: Estudar Rust (prioridade 2)
[x] 1: Estudar Rust (prioridade 2)
```

São quatro mudanças:

1. Em `main`, crie a variável `prioridade`, do tipo `u8`, com o valor `2`.
2. Na assinatura de `formatar_tarefa`, acrescente um quarto parâmetro para ela.
3. No `format!`, acrescente o trecho novo do texto.
4. Nas duas chamadas, passe `prioridade` como quarto valor.

Depois, troque o `2` por `300` e leia o erro. Qual é o maior valor que cabe em um `u8`?

### Exercício 3: o tamanho de um texto

Acrescente estas linhas no fim de `main` e rode:

```rust
println!("{}", "ação".len());
println!("{}", "ação".chars().count());
```

A palavra tem 4 letras. O que cada linha está contando? Apague as duas linhas depois.

## Desafio

O desafio é opcional e usa um recurso novo, explicado aqui. O módulo 2 não depende dele.

Crie uma função que corta títulos longos demais:

```rust
fn encurtar(titulo: &str, limite: usize) -> String
```

| Chamada | Resultado |
|---|---|
| `encurtar("Estudar ownership em Rust", 20)` | `Estudar ownership em...` |
| `encurtar("Revisão", 7)` | `Revisão` |

Peças de que você precisa:

- `titulo.chars().count()` dá o número de caracteres do título.
- `if a <= b { ... } else { ... }` compara dois números. Cada lado do `if` deve terminar com uma `String`, sem `;`.
- `titulo.to_string()` transforma o título inteiro em `String`.
- Esta linha guarda em `inicio` os 5 primeiros caracteres:

  ```rust
  let inicio: String = titulo.chars().take(5).collect();
  ```

Para testar, mostre o resultado das duas chamadas da tabela com `println!("{}", ...)`.

As respostas estão na [solução dos exercícios](solucao-exercicios.md).

## Confira se você sabe

- [ ] Por que `let` sem `mut` impede a mudança de valor?
- [ ] Quando usar `&str` e quando usar `String`?
- [ ] O que muda em uma função quando a última linha termina com `;`?

**Anterior:** [Módulo 0: Preparação](../00-preparacao/README.md)

**Próximo:** Módulo 2: Várias tarefas (em construção)
