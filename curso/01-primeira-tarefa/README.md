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

## Desafio: cortar títulos longos

Opcional. O módulo 2 não depende dele.

Um título muito comprido atrapalha a leitura da lista. Você vai criar a função `encurtar`, que recebe um título e um limite de caracteres:

- Se o título **cabe** no limite, ela o devolve inteiro.
- Se **não cabe**, ela devolve só o começo, seguido de `...`.

### Etapa 1: a função mais simples possível

Comece com uma versão que ainda não corta nada.

1. Fora de `main`, crie a função:

   ```rust
   fn encurtar(titulo: &str, limite: usize) -> String {
       titulo.to_string()
   }
   ```

   `to_string()` transforma o `&str` recebido na `String` que a função deve devolver.

2. No fim de `main`, acrescente duas linhas de teste:

   ```rust
   println!("{}", encurtar("Revisão", 7));
   println!("{}", encurtar("Estudar ownership em Rust", 20));
   ```

3. Rode. Abaixo das tarefas, os dois títulos aparecem inteiros:

   ```text
   Revisão
   Estudar ownership em Rust
   ```

   O aviso `unused variable: limite` é esperado, porque a função ainda não usa o limite.

### Antes da etapa 2: `chars`, `take` e `collect`

Para pegar o começo de um texto, você vai usar três operações em sequência. Veja com o título de um livro:

```rust
let titulo = "Dom Casmurro";
let inicio: String = titulo.chars().take(3).collect();
println!("{inicio}");
```

```text
Dom
```

| Parte | O que faz | O que temos depois dela |
|---|---|---|
| `titulo.chars()` | Separa o texto em caracteres | `D`, `o`, `m`, espaço, `C`, `a`... |
| `.take(3)` | Deixa passar só os 3 primeiros | `D`, `o`, `m` |
| `.collect()` | Junta o que passou em um valor só | `"Dom"` |

Pense em uma esteira: `chars` põe as letras na esteira, uma a uma. `take` deixa passar só as primeiras. `collect` fica no fim, com a caixa que recebe o que chegou.

- **O tipo `String` precisa estar escrito** em `let inicio: String`. O `collect` sabe montar vários tipos de valor, e é assim que você diz qual quer.
- **Se o texto for menor que o número do `take`**, não há erro: passam todos os caracteres.

Essa esteira se chama **iterador** e é o tema do módulo 8. Por enquanto, basta saber usar esta linha.

### Etapa 2: cortar sempre

Agora troque o conteúdo da função por uma versão que corta qualquer título.

1. Apague `titulo.to_string()` e escreva no lugar:

   ```rust
   let inicio: String = titulo.chars().take(5).collect();
   ```

   É a mesma linha do exemplo do livro, com outro número. **Ainda não rode:** ela só guarda o começo do título em `inicio`. Falta devolvê-lo.

2. Na linha de baixo, devolva `inicio` seguido de três pontos. Use `format!`, sem `;` no final.
3. Rode. Os dois títulos são cortados em 5 caracteres, porque o número está fixo:

   ```text
   Revis...
   Estud...
   ```

   O aviso `unused variable: limite` continua, porque o limite ainda não é usado.

4. Troque o `5` por `limite` e rode de novo. Agora cada chamada corta no limite que recebeu, 7 e 20, e o aviso some:

   ```text
   Revisão...
   Estudar ownership em...
   ```

O segundo título ficou certo. O primeiro não: ele cabe no limite e não deveria ganhar `...`.

### Etapa 3: cortar só quando precisa

Até aqui você escreveu dois comportamentos, um em cada etapa:

- **Etapa 1:** devolver o título inteiro.
- **Etapa 2:** devolver o começo com `...`.

Agora a função vai ter os dois e escolher um deles a cada chamada. Para escolher, ela compara o tamanho do título com o limite:

| Título | Tamanho | Limite | Cabe? | Devolve |
|---|---|---|---|---|
| `Revisão` | 7 | 7 | sim | o título inteiro |
| `Estudar ownership em Rust` | 25 | 20 | não | o começo com `...` |

**Um exemplo com livros.** Esta função também escolhe entre dois textos:

```rust
fn descrever_tamanho(paginas: u32, limite: u32) -> String {
    if paginas <= limite {
        "livro curto".to_string()
    } else {
        let sobra = paginas - limite;
        format!("livro longo, passa {sobra} páginas")
    }
}
```

- `<=` significa "menor ou igual".
- Só um dos dois blocos é executado.
- Um bloco pode ter várias linhas, como o do `else`. A **última**, sem `;`, é o valor devolvido.

**Agora, a sua função.** Ela está assim, com as duas linhas da etapa 2:

```text
fn encurtar(titulo: &str, limite: usize) -> String {
    linha do let inicio
    linha do format!
}
```

1. **Acima** da linha do `let inicio`, acrescente estas três:

   ```rust
   if titulo.chars().count() <= limite {
       titulo.to_string()
   } else {
   ```

   A primeira pergunta se o título cabe. A segunda é a resposta para "sim", igual à etapa 1.

2. **Abaixo** da linha do `format!`, acrescente um `}` para fechar o `else`. As suas duas linhas ficam dentro dele, sem nenhuma alteração: são a resposta para "não".

3. Confira a forma final:

   ```text
   fn encurtar(titulo: &str, limite: usize) -> String {
       if o título cabe no limite {
           título inteiro
       } else {
           linha do let inicio
           linha do format!
       }
   }
   ```

4. Rode. `Revisão` perdeu o `...`, e o outro título continua cortado:

   ```text
   Revisão
   Estudar ownership em...
   ```

**Por que `to_string()` em um lado e `format!` no outro?** Os dois devolvem uma `String`, mas servem para coisas diferentes:

| Use | Quando | Exemplo |
|---|---|---|
| `titulo.to_string()` | O texto já está pronto, e você só precisa convertê-lo de `&str` para `String` | `Revisão` |
| `format!("{inicio}...")` | Você precisa montar um texto novo, juntando partes | `Estudar ownership em` + `...` |

`format!("{titulo}")` também funciona e dá o mesmo resultado, mas não há nada para montar. O `cargo clippy` avisa nesse caso com `useless use of format!` (uso desnecessário) e sugere o `to_string()`.

E por que não devolver só `titulo`? Porque ele é um `&str`, e a assinatura promete uma `String`. O compilador recusaria com `expected String, found &str`.

### Etapa 4: usar na lista

A função `encurtar` está pronta, mas só as linhas de teste a usam. Agora a lista vai usá-la: quem monta o texto da tarefa é `formatar_tarefa`, então é ela que deve encurtar o título.

O caminho do título passa a ser este:

```text
main  →  formatar_tarefa  →  encurtar
         (monta o texto)     (corta, se precisar)
```

1. Em `main`, apague as duas linhas de teste, as que chamam `encurtar`. As duas que mostram a tarefa ficam.

2. Em `formatar_tarefa`, logo abaixo da linha do `let marca`, acrescente:

   ```rust
   let titulo_curto = encurtar(titulo, 20);
   ```

   É a mesma ideia da linha de cima: chamar uma função e guardar o que ela devolve. O `20` é o limite de caracteres da lista. Aqui `titulo` vai **sem** `&`, porque dentro desta função ele já é um `&str`, como mostra a assinatura.

3. Na linha do `format!`, troque `{titulo}` por `{titulo_curto}`. O resto do texto não muda.

4. Rode. A saída é a de antes, porque `Estudar Rust` tem 12 caracteres e cabe no limite:

   ```text
   Lista de Tarefas
   ================
   [ ] 1: Estudar Rust (prioridade 2)
   [x] 1: Estudar Rust (prioridade 2)
   ```

5. Para ver o corte funcionando, mude o título em `main`, só o texto entre aspas:

   ```rust
   let titulo = String::from("Estudar ownership em Rust");
   ```

   Rode de novo:

   ```text
   Lista de Tarefas
   ================
   [ ] 1: Estudar ownership em... (prioridade 2)
   [x] 1: Estudar ownership em... (prioridade 2)
   ```

6. Volte o título para `Estudar Rust`. Depois rode `cargo fmt` e `cargo clippy`: não deve sobrar nenhum aviso.

Se aparecer `function encurtar is never used`, faltou o item 2: a função existe, mas ninguém a chama.

As respostas estão na [solução dos exercícios](solucao-exercicios.md).

## Confira se você sabe

- [ ] Por que `let` sem `mut` impede a mudança de valor?
- [ ] Quando usar `&str` e quando usar `String`?
- [ ] O que muda em uma função quando a última linha termina com `;`?

**Anterior:** [Módulo 0: Preparação](../00-preparacao/README.md)

**Próximo:** [Módulo 2: Várias tarefas](../02-varias-tarefas/README.md)
