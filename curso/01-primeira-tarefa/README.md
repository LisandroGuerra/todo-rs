# Módulo 1: Uma tarefa na tela

**Ao final você terá** uma tarefa formatada na tela, como `[x] 1: Estudar Rust`, e saberá usar variáveis, tipos, textos e funções.

Os exemplos da aula falam de **livros**. Na prática, você aplica as mesmas ideias às **tarefas**.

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
let situacao = if lido { "lido" } else { "na fila" };
```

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

```rust
fn descrever_livro(titulo: &str, paginas: u32, lido: bool) -> String {
    let situacao = if lido { "lido" } else { "na fila" };
    format!("{titulo} ({paginas} páginas): {situacao}")
}

fn main() {
    let titulo = String::from("Dom Casmurro");
    println!("{}", descrever_livro(&titulo, 256, true));
}
```

```text
Dom Casmurro (256 páginas): lido
```

- Os parâmetros sempre têm o tipo escrito. O tipo devolvido vem depois de `->`.
- `format!` funciona como `println!`, mas devolve uma `String` em vez de mostrá-la na tela.
- A última linha **não tem ponto e vírgula**: ela é o valor devolvido.
- Dentro de `{}` no texto só cabem nomes de variáveis. Para mostrar o resultado de uma chamada, deixe `{}` vazio e passe o valor depois da vírgula.

Um ponto e vírgula a mais no final muda o significado:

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

O `()` significa "nenhum valor". Com o `;`, a linha é executada, mas o resultado é descartado.

## Prática

No `src/main.rs` do seu projeto `todo`:

1. Em `main`, crie as variáveis de uma tarefa: `id` (`u32`), `titulo` (`String`) e `concluida` (`bool`, começando em `false`).
2. Escreva a função abaixo, que devolve a tarefa formatada:

   ```rust
   fn formatar_tarefa(id: u32, titulo: &str, concluida: bool) -> String
   ```

3. Mostre a tarefa, marque-a como concluída e mostre de novo. A saída deve ser:

   ```text
   Lista de tarefas
   ================
   [ ] 1: Estudar Rust
   [x] 1: Estudar Rust
   ```

4. Rode `cargo fmt` e `cargo clippy`. Não deve sobrar nenhum aviso.

<details>
<summary>Dica 1: como escolher entre <code>x</code> e espaço</summary>

Use um `if` que produz um valor, como no `situacao` da seção 3.
</details>

<details>
<summary>Dica 2: erro ao passar o título para a função</summary>

`titulo` é `String`, mas a função recebe `&str`. Veja como converter na seção 4.
</details>

## Exercícios

1. **Separar responsabilidades.** Crie `fn marcador(concluida: bool) -> char` e use-a dentro de `formatar_tarefa`.
2. **Prioridade.** Acrescente uma prioridade do tipo `u8` à tarefa e mostre-a no final: `[ ] 1: Estudar Rust (prioridade 2)`. O que acontece se você tentar o valor `300`?
3. **Tamanho de texto.** Compare `"ação".len()` com `"ação".chars().count()`. Por que os números são diferentes?

<details>
<summary>Resposta do exercício 3</summary>

`len()` conta **bytes** e devolve 6. `chars().count()` conta **caracteres** e devolve 4. O Rust guarda textos em UTF-8, onde `ç` e `ã` ocupam 2 bytes cada.
</details>

## Desafio

Escreva `fn encurtar(titulo: &str, limite: usize) -> String`. Se o título tiver mais caracteres que o limite, ela devolve só os primeiros, seguidos de `...`. Caso contrário, devolve o título inteiro.

| Chamada | Resultado |
|---|---|
| `encurtar("Estudar ownership em Rust", 20)` | `Estudar ownership em...` |
| `encurtar("Revisão", 7)` | `Revisão` |

<details>
<summary>Dica</summary>

`titulo.chars().take(5)` percorre os 5 primeiros caracteres, e `.collect()` pode juntá-los em uma `String`: `let inicio: String = titulo.chars().take(5).collect();`
</details>

## Confira se você sabe

- [ ] Por que `let` sem `mut` impede a mudança de valor?
- [ ] Quando usar `&str` e quando usar `String`?
- [ ] O que muda em uma função quando a última linha termina com `;`?

**Anterior:** [Módulo 0: Preparação](../00-preparacao/README.md)
