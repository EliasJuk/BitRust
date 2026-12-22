// src/modules/desafio_info.rs

use crate::data::ranges;
use crate::utils::{calcular_combinacoes, clear_console, pause_until_enter, read_input};

pub fn desafio_info() {
    clear_console();

    let lista = ranges::get_lista();

    let input = match read_input("Digite o número do desafio (1-160): ") {
        Ok(Some(input)) => input,
        Ok(None) => return,
        Err(error) => {
            eprintln!("Falha ao ler a entrada: {error}");
            return;
        }
    };

    let input = input.as_str();

    match lista.iter().find(|&d| d.0 == input) {
        Some(desafio) => {
            println!("Desafio encontrado:");
            println!("Bits: {}", desafio.0);
            println!("StartHex: {}", desafio.1);
            println!("EndHex: {}", desafio.2);
            println!("PublicKey: {}", desafio.3);
            println!("Address: {}", desafio.4);
            println!("Status: {}", desafio.5);

            let start_hash = desafio.1;
            let end_hash = desafio.2;

            match calcular_combinacoes(start_hash, end_hash) {
                Ok(combinacoes) => {
                    println!("Número de combinações no range: {}", combinacoes);
                }
                Err(e) => {
                    println!("Erro: {}", e);
                }
            }
        }

        None => {
            println!("Desafio não encontrado!");
        }
    }

    pause_until_enter();
}
