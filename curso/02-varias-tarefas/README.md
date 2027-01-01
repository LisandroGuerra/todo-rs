# Módulo 2: Várias tarefas

**Ao final você terá** uma lista com várias tarefas na tela, e saberá criar seus próprios tipos com `struct`, dar funções a eles com `impl` e guardar vários valores em um `Vec`.

Como antes, os exemplos falam de **livros**, e você aplica as ideias às **tarefas**. Para testar um exemplo, ponha os `struct`, `impl` e `fn` fora de `main`, e o resto dentro dela.

## 1. O problema

No módulo 1, uma tarefa eram quatro variáveis soltas: `id`, `titulo`, `concluida` e `prioridade`. Com três tarefas seriam doze, e nada no código diria quais andam juntas.

A solução é criar um tipo que reúna tudo: uma variável passa a guardar **uma tarefa inteira**.

## 2. `struct`: um tipo seu

Primeiro você descreve o tipo, fora de `main`:

```rust
struct Livro {
    titulo: String,
    paginas: u32,
    lido: bool,
}
```

É como um formulário em branco: diz quais **campos** existem e o tipo de cada um, mas ainda não há nenhum livro. O nome começa com letra maiúscula.

Depois, em `main`, você preenche o formulário:

```rust
let mut livro = Livro {
    titulo: String::from("Dom Casmurro"),
    paginas: 256,
    lido: false,
};
```

Para usar um campo, escreva a variável, um ponto e o nome dele:

```rust
println!("{} tem {} páginas", livro.titulo, livro.paginas);
livro.lido = true;
```

```text
Dom Casmurro tem 256 páginas
```

- **Todos os campos são obrigatórios** ao criar o valor.
- **Para mudar um campo**, a variável precisa de `mut`.
- **Dentro das chaves do texto só cabem variáveis simples.** `{livro.titulo}` não funciona. Deixe `{}` vazio e passe o campo depois da vírgula. Cada `{}` recebe um valor, na ordem.

## 3. `impl`: funções que pertencem ao tipo

Uma função que trabalha com um livro pode morar junto dele, em um bloco `impl`. Compare.

**Função solta**, que recebe cada valor:

```rust
fn descrever_livro(titulo: &str, paginas: u32, lido: bool) -> String {
    let situacao = if lido { "lido" } else { "na fila" };
    format!("{titulo} ({paginas} páginas): {situacao}")
}
```

**Método**, que recebe o livro inteiro:

```rust
impl Livro {
    fn descrever(&self) -> String {
        let situacao = if self.lido { "lido" } else { "na fila" };
        format!("{} ({} páginas): {situacao}", self.titulo, self.paginas)
    }
}
```

O que mudou:

1. A função foi para dentro de `impl Livro { ... }`.
2. Os três parâmetros viraram um só: **`&self`**, que é o próprio livro, emprestado para leitura.
3. Cada valor agora vem do livro: `lido` virou `self.lido`.

Para chamar, use o ponto. O livro à esquerda é o que chega como `self`, por isso os parênteses ficam vazios:

```rust
println!("{}", livro.descrever());
```

```text
Dom Casmurro (256 páginas): lido
```

## 4. Uma função para criar valores

Escrever todos os campos a cada livro cansa, e todo livro novo começa como não lido. Crie uma função que já cuida disso, dentro do mesmo `impl`:

```rust
impl Livro {
    fn novo(titulo: &str, paginas: u32) -> Livro {
        Livro {
            titulo: titulo.to_string(),
            paginas,
            lido: false,
        }
    }
}
```

- **Ela não tem `&self`**, porque o livro ainda não existe: é ela que o cria.
- **Ela devolve um `Livro`.** O valor entre chaves é a última linha, sem `;`.
- **`paginas,`** é um atalho para `paginas: paginas`, e vale quando o campo e a variável têm o mesmo nome e o mesmo tipo.
- **`titulo`** não pode usar o atalho: o parâmetro é `&str`, e o campo é `String`.

Para chamar, use o nome do tipo e `::`, como você já faz em `String::from`:

```rust
let livro = Livro::novo("Dom Casmurro", 256);
```

| Escrita | Quando | Exemplo |
|---|---|---|
| `Tipo::funcao()` | A função não precisa de um valor pronto | `Livro::novo("Iracema", 128)` |
| `valor.metodo()` | A função trabalha com um valor que existe (`&self`) | `livro.descrever()` |

## 5. `Vec`: uma lista de valores

Um `Vec` (de *vector*) guarda vários valores do mesmo tipo, em ordem:

```rust
let mut livros = vec![
    Livro::novo("Dom Casmurro", 256),
    Livro::novo("Iracema", 128),
];
livros.push(Livro::novo("O Cortiço", 304));

println!("{} livros", livros.len());
println!("{}", livros[0].titulo);
```

```text
3 livros
Dom Casmurro
```

- `vec![...]` cria a lista já com valores.
- `push` acrescenta um valor no fim. Por mudar a lista, exige `mut`.
- `len()` diz quantos valores há.
- `livros[0]` é o **primeiro**. A contagem começa no zero, então o segundo é `livros[1]`.

## 6. `for`: repetir para cada valor

```rust
for livro in &livros {
    println!("{}", livro.descrever());
}
```

```text
Dom Casmurro (256 páginas): na fila
Iracema (128 páginas): na fila
O Cortiço (304 páginas): na fila
```

Leia assim: "para cada `livro` da lista `livros`, faça o que está entre chaves". O bloco roda uma vez por livro, e a cada volta `livro` é o seguinte.

O `&` empresta a lista ao `for`, e por isso ela continua disponível depois. O módulo 3 explica o que acontece sem ele.

## Prática

São cinco passos. **Rode `cargo run` ao fim de cada um.** Nos três primeiros, a saída não muda: você só reorganiza o código.

```text
Lista de Tarefas
================
[ ] 1: Estudar Rust (prioridade 2)
[x] 1: Estudar Rust (prioridade 2)
```

O ponto de partida é o seu `src/main.rs` do fim do módulo 1, com os exercícios 1 e 2. Se você não fez o desafio, não há função `encurtar`: nos passos abaixo, use o título direto onde aparecer `titulo_curto`.

### Passo 1: criar o tipo `Tarefa`

O modelo é a seção 2.

1. No topo do arquivo, fora de qualquer função, crie `struct Tarefa` com quatro campos:

   | Campo | Tipo |
   |---|---|
   | `id` | `u32` |
   | `titulo` | `String` |
   | `concluida` | `bool` |
   | `prioridade` | `u8` |

2. Em `main`, apague as quatro linhas que criam `id`, `titulo`, `concluida` e `prioridade`. No lugar, crie uma variável só, `let mut tarefa = Tarefa { ... };`, com os mesmos valores.

3. Nas duas chamadas de `formatar_tarefa`, ponha `tarefa.` na frente de cada valor. O `&` do título fica antes de tudo:

   ```rust
   println!("{}", formatar_tarefa(tarefa.id, &tarefa.titulo, tarefa.concluida, tarefa.prioridade));
   ```

4. Entre as duas chamadas, a linha `concluida = true;` passa a ser `tarefa.concluida = true;`.

5. Rode. A saída é a mesma. O `cargo fmt` vai quebrar as linhas compridas em várias, e isso é normal.

### Passo 2: transformar a função em método

O modelo é a comparação da seção 3.

1. Abaixo do `struct`, crie um bloco vazio:

   ```rust
   impl Tarefa {
   }
   ```

2. Recorte a função `formatar_tarefa` inteira e cole-a dentro do bloco. No Neovim, com o cursor na linha do `fn`, `V$%d` recorta a função e `p` cola.

3. Troque a assinatura por esta. O nome encurta porque a função já pertence a `Tarefa`:

   ```rust
   fn formatar(&self) -> String {
   ```

4. Dentro dela, cada valor agora vem de `self`:
   - `marcador(concluida)` vira `marcador(self.concluida)`.
   - `encurtar(titulo, 20)` vira `encurtar(&self.titulo, 20)`. O `&` é necessário porque `self.titulo` é uma `String`.

5. No `format!`, `{id}` e `{prioridade}` não existem mais como variáveis. Deixe esses dois `{}` vazios e passe os campos depois do texto, na ordem:

   ```rust
   format!("[{marca}] {}: {titulo_curto} (prioridade {})", self.id, self.prioridade)
   ```

6. Em `main`, as duas linhas que mostram a tarefa ficam curtas:

   ```rust
   println!("{}", tarefa.formatar());
   ```

7. Rode. A saída é a mesma.

### Passo 3: uma função para criar tarefas

O modelo é `Livro::novo`, na seção 4.

1. Dentro do `impl Tarefa`, acima de `formatar`, crie a função com esta assinatura:

   ```rust
   fn nova(id: u32, titulo: &str, prioridade: u8) -> Tarefa {
   ```

   `concluida` não é parâmetro, porque toda tarefa nova começa pendente.

2. Dentro dela, devolva uma `Tarefa { ... }` com os quatro campos:
   - `id` e `prioridade` usam o atalho.
   - `titulo` precisa de `to_string()`.
   - `concluida` é sempre `false`.

   Feche as chaves da `Tarefa` **sem** `;`.

3. Em `main`, troque todo o `let mut tarefa = Tarefa { ... };` por uma linha:

   ```rust
   let mut tarefa = Tarefa::nova(1, "Estudar Rust", 2);
   ```

4. Rode. A saída é a mesma.

### Passo 4: várias tarefas

Agora a saída muda. Os modelos são as seções 5 e 6.

1. Em `main`, apague tudo o que está abaixo dos dois `println!` do cabeçalho.

2. No lugar, crie a lista `tarefas` com `vec![...]` e três tarefas, usando `Tarefa::nova`:

   | id | título | prioridade |
   |---|---|---|
   | 1 | `Estudar Rust` | 2 |
   | 2 | `Ler o capítulo 5` | 1 |
   | 3 | `Praticar ownership` | 3 |

   Separe as tarefas com vírgula e termine com `];`.

3. Abaixo, escreva um `for` que passa por `&tarefas` e mostra cada uma com `formatar()`.

4. Rode:

   ```text
   Lista de Tarefas
   ================
   [ ] 1: Estudar Rust (prioridade 2)
   [ ] 2: Ler o capítulo 5 (prioridade 1)
   [ ] 3: Praticar ownership (prioridade 3)
   ```

### Passo 5: concluir uma tarefa da lista

1. Entre a criação da lista e o `for`, marque a primeira tarefa como concluída:

   ```rust
   tarefas[0].concluida = true;
   ```

2. Rode. O programa **não compila**, e é de propósito:

   ```text
   error[E0596]: cannot borrow `tarefas` as mutable, as it is not declared as mutable
   ```

   Mudar uma tarefa é mudar a lista onde ela está, e a lista não tem essa permissão.

3. Corrija a linha em que `tarefas` **é criada**, como você fez com `concluida` no módulo 1.

4. Rode de novo:

   ```text
   Lista de Tarefas
   ================
   [x] 1: Estudar Rust (prioridade 2)
   [ ] 2: Ler o capítulo 5 (prioridade 1)
   [ ] 3: Praticar ownership (prioridade 3)
   ```

Para terminar, rode `cargo fmt` e `cargo clippy`. Não deve sobrar nenhum aviso.

### Se travar

| O compilador diz | Verifique |
|---|---|
| `missing field ... in initializer of Tarefa` | Faltou preencher um campo ao criar a tarefa |
| `cannot find value concluida in this scope` | Faltou `self.` na frente do campo, dentro do método |
| `field access isn't supported` | Há um `{self.id}` no texto. Deixe `{}` vazio e passe o campo depois da vírgula |
| `expected &str, found String` | Faltou o `&` em `&self.titulo` |
| `expected String, found &str` | Faltou `to_string()` no título, dentro de `nova` |
| `no associated function or constant named nova found` | `nova` está fora do `impl Tarefa`, ou com outro nome |
| `Tarefa doesn't implement Display` | Faltou `.formatar()`: o `println!` não sabe mostrar uma tarefa sozinho |

Quando terminar, compare com a [solução da prática](solucao.md). Ela mostra o código ao fim de **cada passo**.

## Exercícios

Continue no mesmo `src/main.rs`.

### Exercício 1: destacar as urgentes

Tarefas com prioridade 3 ou maior ganham um `!` no fim da linha.

1. Dentro do `impl Tarefa`, abaixo de `formatar`, crie o método `urgente`. Ele recebe `&self` e devolve um `bool`.
2. O corpo é uma comparação só, sem `if` e sem `;`. `>=` significa "maior ou igual", e o resultado de uma comparação já é um `bool`:

   ```rust
   self.prioridade >= 3
   ```

3. Em `formatar`, acima do `format!`, crie a variável `alerta` com um `if`: ela vale `" !"` se `self.urgente()` for verdadeiro e `""` (texto vazio) se não for.
4. No texto do `format!`, acrescente `{alerta}` logo depois do último parêntese.

```text
[x] 1: Estudar Rust (prioridade 2)
[ ] 2: Ler o capítulo 5 (prioridade 1)
[ ] 3: Praticar ownership (prioridade 3) !
```

### Exercício 2: contar as concluídas

Mostre no fim da lista quantas tarefas estão concluídas: `1 de 3 concluídas`.

A ideia é ter um contador que começa em zero e aumenta a cada tarefa concluída.

1. No fim de `main`, crie a variável `concluidas` com o valor `0`. Ela vai mudar, então precisa de `mut`.
2. Abaixo, escreva um segundo `for` que passa por `&tarefas`.
3. Dentro dele, ponha um `if` que verifica `tarefa.concluida`. Este `if` não precisa de `else`: se a tarefa não estiver concluída, nada acontece.
4. Dentro do `if`, aumente o contador. `+=` soma e guarda o resultado na mesma variável:

   ```rust
   concluidas += 1;
   ```

5. **Depois** do `for`, mostre o resultado. O total vem de `tarefas.len()`.

### Exercício 3: uma posição que não existe

A lista tem três tarefas. Acrescente no fim de `main` uma linha que pede a décima primeira, e rode:

```rust
println!("{}", tarefas[10].titulo);
```

1. O programa compilou?
2. Em que momento o erro apareceu: antes ou depois de a lista ser mostrada?
3. O que a mensagem informa?

Apague a linha depois.

## Desafio: um tipo para a lista

Opcional. O módulo 3 não depende dele.

Hoje `main` sabe detalhes demais: mostra o cabeçalho, percorre as tarefas e conta. Você vai criar um tipo `Lista` que cuida disso, e a saída final não muda.

### Etapa 1: criar o tipo

1. Abaixo do `impl Tarefa`, crie o `struct Lista` com dois campos: `nome`, do tipo `String`, e `tarefas`, do tipo `Vec<Tarefa>`. `Vec<Tarefa>` lê-se "lista de tarefas": entre `<` e `>` vai o tipo dos valores guardados.
2. Em `main`, depois da linha `tarefas[0].concluida = true;`, crie a lista:

   ```rust
   let lista = Lista {
       nome: String::from("Lista de Tarefas"),
       tarefas,
   };
   ```

Ainda não rode. A lista de tarefas foi entregue para `lista`, e o `for` de `main`, que usa `tarefas`, não compila mais. A próxima etapa resolve.

### Etapa 2: levar o código para um método

1. Abaixo do `struct Lista`, crie um bloco `impl Lista` com o método `mostrar`. Ele só mostra coisas na tela, sem devolver nada, por isso não tem `->`:

   ```rust
   impl Lista {
       fn mostrar(&self) {
       }
   }
   ```

2. Recorte de `main` e cole dentro de `mostrar`, nesta ordem: os dois `println!` do cabeçalho, o `for` que mostra as tarefas e a contagem do exercício 2.
3. Dentro de `mostrar`, troque `tarefas` por `self.tarefas` nos dois `for` e no `len()`. Nos `for`, o `&` continua na frente: `&self.tarefas`.
4. Troque o primeiro `println!` por um que mostra `self.nome`.
5. No fim de `main`, chame o método:

   ```rust
   lista.mostrar();
   ```

6. Rode:

   ```text
   Lista de Tarefas
   ================
   [x] 1: Estudar Rust (prioridade 2)
   [ ] 2: Ler o capítulo 5 (prioridade 1)
   [ ] 3: Praticar ownership (prioridade 3) !
   1 de 3 concluídas
   ```

As respostas estão na [solução dos exercícios](solucao-exercicios.md).

## Confira se você sabe

- [ ] Qual é a diferença entre o `struct` e o `impl`?
- [ ] Por que `nova` é chamada com `::` e `formatar` com um ponto?
- [ ] O que é o `self` dentro de um método?
- [ ] Qual é a posição do primeiro valor de um `Vec`?

**Anterior:** [Módulo 1: Uma tarefa na tela](../01-primeira-tarefa/README.md)

**Próximo:** Módulo 3: Adicionar, concluir e remover (em construção)
