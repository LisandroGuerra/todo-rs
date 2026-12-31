# Módulo 1: solução da prática

> Tente resolver antes de ler. Se travou, volte primeiro às dicas da [aula](README.md).

Depois da prática, o `src/main.rs` deve ficar parecido com este:

```rust
fn formatar_tarefa(id: u32, titulo: &str, concluida: bool) -> String {
    let marca = if concluida { "x" } else { " " };
    format!("[{marca}] {id}: {titulo}")
}

fn main() {
    println!("Lista de Tarefas");
    println!("================");

    let id: u32 = 1;
    let titulo = String::from("Estudar Rust");
    let mut concluida = false;
    println!("{}", formatar_tarefa(id, &titulo, concluida));

    concluida = true;
    println!("{}", formatar_tarefa(id, &titulo, concluida));
}
```

A saída de `cargo run`:

```text
Lista de Tarefas
================
[ ] 1: Estudar Rust
[x] 1: Estudar Rust
```

## Por que assim

- **Só `concluida` tem `mut`**, porque é a única variável que muda.
- **`&titulo`** empresta o texto para a função, que recebe `&str`. Por isso `titulo` pode ser usado de novo na segunda chamada.
- **`marca` recebe o resultado do `if`**, sem repetir o `format!` para cada caso.
- **A linha do `format!` não tem ponto e vírgula**, porque é o valor devolvido pela função.

## O seu ficou diferente?

Pode estar certo mesmo assim. Nomes de variáveis, a ordem das funções no arquivo e `"Estudar Rust".to_string()` no lugar de `String::from("Estudar Rust")` não mudam o resultado. O que importa é:

- [ ] A saída é igual à esperada.
- [ ] A função tem a assinatura pedida na aula.
- [ ] `cargo clippy` não mostra avisos.

**Voltar:** [aula do módulo 1](README.md)
