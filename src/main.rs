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

fn formatar_tarefa(id: u32, titulo: &str, concluida: bool, prioridade: u8) -> String {
    let marca = marcador(concluida);
    let titulo_curto = encurtar(titulo, 20);
    format!("[{marca}] {id}: {titulo_curto} (prioridade {prioridade})")
}

fn main() {
    println!("Lista de Tarefas");
    println!("================");

    let id: u32 = 1;
    let titulo = String::from("Estudar Rust");
    let mut concluida: bool = false;
    let prioridade: u8 = 2;
    println!("{}", formatar_tarefa(id, &titulo, concluida, prioridade));
    concluida = true;
    println!("{}", formatar_tarefa(id, &titulo, concluida, prioridade));
}
