use clap::Parser;

use crate::{
    db::{AppError, Database},
    input::{CLI, Commands},
};

mod db;
mod input;

fn main() -> Result<(), AppError> {
    let cli = CLI::parse();

    let db = Database::new()?;

    match cli.command {
        Commands::Add { description, name } => match db.add(&name, &description) {
            Ok(_) => println!("✅ Tarefa '{}' adicionada com sucesso!", name),
            Err(e) => eprintln!("Erro ao adicionar tarefa: {}", e),
        },
        Commands::List => match db.list() {
            Ok(todos) => {
                println!("--- Tarefas ---");
                println!(
                    "{:<5} | {:<3} | {:<30} | {:<80} | {:<15}",
                    "DONE", "ID", "NAME", "DESCRIPTION", "CREATED AT"
                );

                todos.iter().for_each(|t| println!("{t}"));
            }
            Err(e) => eprintln!("Erro ao buscar todo's: {e}"),
        },
        Commands::Done { id } => match db.done(id) {
            Ok(0) => println!("⚠️ Nenhuma tarefa encontrada com o ID {}.", id),
            Ok(n) => println!("✅ Tarefa {} marcada como concluída!", n),
            Err(e) => eprintln!("Erro ao completar tarefa: {}", e),
        },
        Commands::Delete { id } => match db.delete(id) {
            Ok(0) => println!("⚠️ Nenhuma tarefa encontrada com o ID {}.", id),
            Ok(n) => println!("✅ Tarefa {} deletada com sucesso! {} linha afetada", id, n),
            Err(e) => eprintln!("Erro ao deletar tarefa: {}", e),
        },
    }

    Ok(())
}
