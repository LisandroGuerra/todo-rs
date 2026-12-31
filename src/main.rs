fn formatar_tarefa(id: u32, titulo: &str, concluida: bool) -> String {
    let marca = if concluida { "x" } else { " " };
    format!("[{marca}] {id}: {titulo}")
}

fn main() {
    println!("Lista de Tarefas");
    println!("================");

    let id: u32 = 1;
    let titulo = String::from("Estudar Rust");
    let mut concluida: bool = false;
    println!("{}", formatar_tarefa(id, &titulo, concluida));
    concluida = true;
    println!("{}", formatar_tarefa(id, &titulo, concluida));
}
