# Módulo 2: solução dos exercícios

> Tente resolver antes de ler. Voltar para a [aula](README.md).

## Exercício 1

O `impl Tarefa` completo:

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
        let alerta = if self.urgente() { " !" } else { "" };
        format!(
            "[{marca}] {}: {titulo_curto} (prioridade {}){alerta}",
            self.id, self.prioridade
        )
    }

    fn urgente(&self) -> bool {
        self.prioridade >= 3
    }
}
```

## Exercício 2

```rust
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

    let mut concluidas = 0;
    for tarefa in &tarefas {
        if tarefa.concluida {
            concluidas += 1;
        }
    }
    println!("{concluidas} de {} concluídas", tarefas.len());
}
```

O último `println!` fica fora do `for`. Dentro dele, a contagem apareceria uma vez por tarefa.

## Exercício 3

O programa **compila** e mostra a lista inteira. Só então ele para, ao chegar na linha errada:

```text
index out of bounds: the len is 3 but the index is 10
```

A mensagem diz que a lista tem 3 valores e que a posição pedida foi a 10. O tamanho de um `Vec` pode mudar enquanto o programa roda, e por isso o compilador não verifica a posição. Essa parada se chama **panic**. O módulo 4 mostra como pedir uma posição sem correr esse risco.

## Desafio

O tipo `Lista` e a nova `main`. O resto do arquivo não muda:

```rust
struct Lista {
    nome: String,
    tarefas: Vec<Tarefa>,
}

impl Lista {
    fn mostrar(&self) {
        println!("{}", self.nome);
        println!("================");

        for tarefa in &self.tarefas {
            println!("{}", tarefa.formatar());
        }

        let mut concluidas = 0;
        for tarefa in &self.tarefas {
            if tarefa.concluida {
                concluidas += 1;
            }
        }
        println!("{concluidas} de {} concluídas", self.tarefas.len());
    }
}

fn main() {
    let mut tarefas = vec![
        Tarefa::nova(1, "Estudar Rust", 2),
        Tarefa::nova(2, "Ler o capítulo 5", 1),
        Tarefa::nova(3, "Praticar ownership", 3),
    ];
    tarefas[0].concluida = true;

    let lista = Lista {
        nome: String::from("Lista de Tarefas"),
        tarefas,
    };
    lista.mostrar();
}
```
