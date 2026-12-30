# Módulo 0: Preparação

**Ao final você terá** um projeto Rust criado, rodando e versionado, e saberá usar as ferramentas do dia a dia.

## 1. Instalar o Rust

O instalador oficial é o `rustup`. Siga as instruções do seu sistema em <https://rustup.rs> e confira:

```bash
rustc --version
cargo --version
```

O curso usa a edição 2024 da linguagem, que exige Rust 1.85 ou mais novo. Para atualizar, use `rustup update`.

No editor, instale o **rust-analyzer**. No VS Code, é a extensão de mesmo nome. Ele mostra tipos e erros enquanto você digita.

## 2. Criar o projeto

```bash
cargo new todo
cd todo
```

Se você já está dentro de uma pasta que quer usar, o equivalente é `cargo init --name todo`.

O cargo cria:

```text
todo/
├── .gitignore     ignora target/, onde fica o que é compilado
├── Cargo.toml     nome, versão e dependências do projeto
└── src/
    └── main.rs    o código
```

O `src/main.rs` já vem com um programa:

```rust
fn main() {
    println!("Hello, world!");
}
```

- `fn main()` é a função por onde o programa começa.
- `println!` escreve uma linha na tela. O `!` indica que é uma **macro**, e não uma função comum. Por enquanto, basta saber que o `!` faz parte da chamada.
- O ponto e vírgula encerra a instrução.

## 3. As ferramentas

| Comando | O que faz | Quando usar |
|---|---|---|
| `cargo check` | Verifica se o código compila, sem gerar o executável | O tempo todo, é o mais rápido |
| `cargo run` | Compila, se necessário, e executa | Para ver o resultado |
| `cargo fmt` | Formata o código no estilo padrão | Antes de cada commit |
| `cargo clippy` | Aponta código que compila, mas pode melhorar | Antes de cada commit |

Rode `cargo run` duas vezes. Na segunda, a linha `Compiling` não aparece, porque nada mudou.

## 4. Ler um erro do compilador

Ler erros com calma é a habilidade mais útil para aprender Rust. Apague o `)` da linha do `println!` e rode `cargo check`:

```text
error: mismatched closing delimiter: `}`
 --> src/main.rs:2:13
  |
1 | fn main() {
  |           - closing delimiter possibly meant for this
2 |     println!("Hello, world!";
  |             ^ unclosed delimiter
3 | }
  | ^ mismatched closing delimiter
```

Leia nesta ordem:

1. **A primeira linha** diz o que está errado.
2. **A seta `-->`** diz onde: arquivo, linha e coluna.
3. **Os `^` e `-`** marcam os trechos envolvidos. Aqui, `unclosed delimiter` aponta para o parêntese que ficou aberto.

Muitos erros também trazem uma linha `help:` com uma sugestão e um código, como `E0384`. Com o código, `rustc --explain E0384` abre uma explicação completa.

Desfaça a alteração antes de continuar.

## 5. Guardar o progresso com git

Um **commit** é uma fotografia do projeto em um momento. Com um commit ao fim de cada etapa, você pode comparar versões e voltar atrás se algo quebrar.

O `cargo new` já cria um repositório git na pasta. No terminal, dentro da pasta do projeto, são três passos:

```bash
git status                                         # 1. ver o que mudou
git add .                                          # 2. escolher o que entra (o ponto é "tudo")
git commit -m "Módulo 0: preparação do projeto"    # 3. gravar, com uma mensagem
```

Para conferir, rode `git log --oneline`. Seu commit aparece na primeira linha.

Se o git responder `Please tell me who you are` (ou `Por favor, me diga quem você é`), é o primeiro uso dele neste computador. Informe seu nome e e-mail uma única vez e repita o passo 3:

```bash
git config --global user.name "Seu Nome"
git config --global user.email "voce@exemplo.com"
```

O commit fica **só no seu computador**. Se o projeto estiver ligado a um repositório no GitHub, `git push` envia os commits para lá.

## Prática

1. Crie o projeto `todo`.
2. Faça o programa mostrar exatamente:

   ```text
   Lista de Tarefas
   ================
   ```

3. Rode `cargo fmt` e `cargo clippy`.
4. Faça um commit, seguindo os três passos da seção 5.

## Exercícios

1. Escreva `printn!` no lugar de `println!`. O que o compilador sugere?
2. Troque `println!` por `print!`. O que muda na saída?
3. Desalinhe o código de propósito e rode `cargo fmt`. O que ele corrige?
4. O `Cargo.lock` apareceu depois da primeira compilação. Ele deve ir para o git?

<details>
<summary>Exercício 3: meu editor alinha sozinho ao salvar</summary>

Ele está rodando o mesmo formatador do `cargo fmt`, o `rustfmt`. Para ver o comando agir, desligue a formatação automática durante o exercício.
</details>

<details>
<summary>Resposta do exercício 4</summary>

Sim. Ele registra a versão exata de cada dependência, para que todos compilem o mesmo programa. Já a pasta `target/` fica de fora, porque pode ser gerada de novo.
</details>

## Confira se você sabe

- [ ] Qual é a diferença entre `cargo check` e `cargo run`?
- [ ] Onde ficam o nome e a versão do projeto?
- [ ] Em um erro, onde está escrita a linha do problema?

**Próximo:** [Módulo 1: Uma tarefa na tela](../01-primeira-tarefa/README.md)
