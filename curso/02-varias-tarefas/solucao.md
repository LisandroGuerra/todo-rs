# Módulo 2: solução da prática

> Tente resolver antes de ler. Voltar para a [aula](README.md).

Cada passo mostra só o que mudou. As funções `encurtar` e `marcador` ficam iguais do começo ao fim.

## Passo 1

```rust
struct Tarefa {
    id: u32,
    titulo: String,
    concluida: bool,
    prioridade: u8,
}

fn main() {
    println!("Lista de Tarefas");
    println!("================");

    let mut tarefa = Tarefa {
        id: 1,
        titulo: String::from("Estudar Rust"),
        concluida: false,
        prioridade: 2,
    };
    println!(
        "{}",
        formatar_tarefa(
            tarefa.id,
            &tarefa.titulo,
            tarefa.concluida,
            tarefa.prioridade
        )
    );
    tarefa.concluida = true;
    println!(
        "{}",
        formatar_tarefa(
            tarefa.id,
            &tarefa.titulo,
            tarefa.concluida,
            tarefa.prioridade
        )
    );
}
```

## Passo 2

`formatar_tarefa` deixa de existir e vira um método:

```rust
impl Tarefa {
    fn formatar(&self) -> String {
        let marca = marcador(self.concluida);
        let titulo_curto = encurtar(&self.titulo, 20);
        format!(
            "[{marca}] {}: {titulo_curto} (prioridade {})",
            self.id, self.prioridade
        )
    }
}

fn main() {
    println!("Lista de Tarefas");
    println!("================");

    let mut tarefa = Tarefa {
        id: 1,
        titulo: String::from("Estudar Rust"),
        concluida: false,
        prioridade: 2,
    };
    println!("{}", tarefa.formatar());
    tarefa.concluida = true;
    println!("{}", tarefa.formatar());
}
```

## Passo 3

```rust
impl Tarefa {
    fn nova(id: u32, titulo: &str, prioridade: u8) -> Tarefa {
        Tarefa {
            id,
            titulo: titulo.to_string(),
            concluida: false,
            prioridade,
        }
    }

    fn formatar(&self) -> String {
        let marca = marcador(self.concluida);
        let titulo_curto = encurtar(&self.titulo, 20);
        format!(
            "[{marca}] {}: {titulo_curto} (prioridade {})",
            self.id, self.prioridade
        )
    }
}

fn main() {
    println!("Lista de Tarefas");
    println!("================");

    let mut tarefa = Tarefa::nova(1, "Estudar Rust", 2);
    println!("{}", tarefa.formatar());
    tarefa.concluida = true;
    println!("{}", tarefa.formatar());
}
```

## Passo 4

```rust
fn main() {
    println!("Lista de Tarefas");
    println!("================");

    let tarefas = vec![
        Tarefa::nova(1, "Estudar Rust", 2),
        Tarefa::nova(2, "Ler o capítulo 5", 1),
        Tarefa::nova(3, "Praticar ownership", 3),
    ];

    for tarefa in &tarefas {
        println!("{}", tarefa.formatar());
    }
}
```

## Passo 5: o arquivo completo

```rust
struct Tarefa {
    id: u32,
    titulo: String,
    concluida: bool,
    prioridade: u8,
}

impl Tarefa {
    fn nova(id: u32, titulo: &str, prioridade: u8) -> Tarefa {
        Tarefa {
            id,
            titulo: titulo.to_string(),
            concluida: false,
            prioridade,
        }
    }

    fn formatar(&self) -> String {
        let marca = marcador(self.concluida);
        let titulo_curto = encurtar(&self.titulo, 20);
        format!(
            "[{marca}] {}: {titulo_curto} (prioridade {})",
            self.id, self.prioridade
        )
    }
}

fn encurtar(titulo: &str, limite: usize) -> String {
    if titulo.chars().count() <= limite {
        titulo.to_string()
    } else {
        let inicio: String = titulo.chars().take(limite).collect();
        format!("{inicio}...")
    }
}

fn marcador(concluida: bool) -> char {
    if concluida { 'x' } else { ' ' }
}

fn main() {
    println!("Lista de Tarefas");
    println!("================");

    let mut tarefas = vec![
        Tarefa::nova(1, "Estudar Rust", 2),
        Tarefa::nova(2, "Ler o capítulo 5", 1),
        Tarefa::nova(3, "Praticar ownership", 3),
    ];
    tarefas[0].concluida = true;

    for tarefa in &tarefas {
        println!("{}", tarefa.formatar());
    }
}
```

```text
Lista de Tarefas
================
[x] 1: Estudar Rust (prioridade 2)
[ ] 2: Ler o capítulo 5 (prioridade 1)
[ ] 3: Praticar ownership (prioridade 3)
```
