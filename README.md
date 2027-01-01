# todo-rs

Um curso de Rust em português, construindo do zero **um único projeto**: uma lista de tarefas para o terminal.

A cada módulo o aplicativo ganha uma função nova, e cada conceito da linguagem aparece quando o projeto precisa dele.

> **Em construção.** Os módulos com link já estão disponíveis.

## Para quem é

Para quem já programou um pouco em qualquer linguagem e sabe usar o terminal. Não é preciso conhecer Rust.

## Módulos

| # | O app ganha | Você aprende |
|---|---|---|
| [0](curso/00-preparacao/README.md) | Projeto criado e rodando | cargo, clippy, rustfmt |
| [1](curso/01-primeira-tarefa/README.md) | Uma tarefa na tela | variáveis, tipos, `String` e `&str`, funções |
| [2](curso/02-varias-tarefas/README.md) | Várias tarefas | `struct`, `Vec`, `impl` |
| 3 | Adicionar, concluir e remover | ownership, borrowing, `&mut` |
| 4 | Comandos no terminal | `enum`, `match`, `Option` |
| 5 | Erros tratados | `Result`, `?`, erros próprios |
| 6 | Código organizado e testado | módulos, `cargo test` |
| 7 | Tarefas salvas em disco | arquivos, `serde`, JSON |
| 8 | Filtros e ordenação | closures, iteradores |
| 9 | Armazenamento trocável | traits, generics, lifetimes |
| 10 | Versão 1.0 | `clap`, integração contínua, release |

## Como estudar

1. Leia a aula e digite os exemplos, sem copiar e colar.
2. Faça a prática no seu próprio projeto `todo`.
3. Resolva os exercícios. Abra as dicas só depois de tentar.
4. Compare com a solução de referência.

As aulas ficam em `curso/`, e o código do aplicativo fica na raiz do repositório. O fim de cada módulo é marcado com uma tag git (`modulo-01`, `modulo-02`...). Para ver o código de um módulo já concluído:

```bash
git clone https://github.com/LisandroGuerra/todo-rs.git
cd todo-rs
git switch --detach modulo-01
```
