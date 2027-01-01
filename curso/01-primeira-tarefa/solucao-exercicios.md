# Módulo 1: solução dos exercícios

> Tente resolver antes de ler. Voltar para a [aula](README.md).

## Exercícios 1 e 2

O `src/main.rs` completo, com `marcador` e a prioridade:

```rust
fn marcador(concluida: bool) -> char {
    if concluida { 'x' } else { ' ' }
}

fn formatar_tarefa(id: u32, titulo: &str, concluida: bool, prioridade: u8) -> String {
    let marca = marcador(concluida);
    format!("[{marca}] {id}: {titulo} (prioridade {prioridade})")
}

fn main() {
    println!("Lista de Tarefas");
    println!("================");

    let id: u32 = 1;
    let titulo = String::from("Estudar Rust");
    let mut concluida = false;
    let prioridade: u8 = 2;
    println!("{}", formatar_tarefa(id, &titulo, concluida, prioridade));

    concluida = true;
    println!("{}", formatar_tarefa(id, &titulo, concluida, prioridade));
}
```

```text
Lista de Tarefas
================
[ ] 1: Estudar Rust (prioridade 2)
[x] 1: Estudar Rust (prioridade 2)
```

O corpo de `marcador` é só o `if`, sem `;`: o valor dele é o valor devolvido.

Com `300`, o compilador responde `literal out of range for u8`. Um `u8` vai de 0 a 255.

## Exercício 3

`len()` conta **bytes** e mostra 6. `chars().count()` conta **caracteres** e mostra 4. O Rust guarda textos em UTF-8, onde `ç` e `ã` ocupam 2 bytes cada.

## Desafio

A função `encurtar` e o uso dela em `formatar_tarefa`. O resto do arquivo não muda:

```rust
fn encurtar(titulo: &str, limite: usize) -> String {
    if titulo.chars().count() <= limite {
        titulo.to_string()
    } else {
        let inicio: String = titulo.chars().take(limite).collect();
        format!("{inicio}...")
    }
}

fn formatar_tarefa(id: u32, titulo: &str, concluida: bool, prioridade: u8) -> String {
    let marca = marcador(concluida);
    let titulo_curto = encurtar(titulo, 20);
    format!("[{marca}] {id}: {titulo_curto} (prioridade {prioridade})")
}
```

O limite é contado em caracteres, e não em bytes. Com `len()`, `"Revisão"` teria tamanho 8 e seria cortado por engano.
