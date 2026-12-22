// src/main.rs

use colored::*;
use std::io;
use std::io::Write;

mod utils;

mod modules {
    pub mod address_generate;
    pub mod desafio_info;
    pub mod private_to_public_key;
    pub mod puzzle_wallet;
    pub mod wif_generate;
}

mod data {
    pub mod ranges;
}

mod menu_task;

fn main() {
    loop {
        // Limpar a tela e exibir o menu
        utils::clear_console();

        println!(
            "{}",
            "╔═══════════════════════════════╗"
                .bold()
                .truecolor(190, 60, 190)
        );
        println!(
            "{}",
            "║                               ║"
                .bold()
                .truecolor(190, 60, 190)
        );
        println!(
            "{}",
            format!("║           {}            ║", "BIT RUST".blue().bold())
                .truecolor(190, 60, 190)
        );
        println!(
            "{}",
            format!("║             {}              ║", "v0.1".yellow().bold())
                .truecolor(190, 60, 190)
        );
        println!(
            "{}",
            "║                               ║"
                .bold()
                .truecolor(190, 60, 190)
        );
        println!(
            "{}",
            "╚═by CaptainJuk═════════════════╝"
                .bold()
                .truecolor(190, 60, 190)
        );
        println!();
        println!("-------------------------------------------");
        println!(" 1 - CONVERT PRIVATE KEY TO WIF");
        println!(" 2 - GENERATE PUBLIC KEY");
        println!(" 3 - GENERATE BTC ADDRESS");
        println!("-------------------------------------------");
        println!("{}", " 4 - PUZZLE WALLET".bold().yellow());
        println!(" 6 -  ");
        println!("-------------------------------------------");
        println!(" 7 - DESAFIO INFO");
        println!(" 8 -  ");
        println!("{}", " 9 - DONATE".green());
        println!("-------------------------------------------");
        println!(" 0 - EXIT");
        println!("-------------------------------------------");

        // Solicitar a escolha do usuário
        let output = {
            let mut stdout = io::stdout().lock();

            write!(stdout, "Escolha uma opção: ").and_then(|_| stdout.flush())
        };

        if let Err(error) = output {
            eprintln!("Falha ao exibir o menu: {error}");
            break;
        }

        let mut choice = String::new();

        match io::stdin().read_line(&mut choice) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("Falha ao ler a entrada: {error}");
                break;
            }
        }
        let choice: i32 = match choice.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Opção inválida. Tente novamente.");
                continue;
            }
        };

        // Processar a escolha do usuário
        match choice {
            1 => menu_task::generate_wif(),
            2 => menu_task::generate_public_key(),
            3 => menu_task::generate_address(),
            4 => menu_task::puzzle_wallet_challenge(),
            5 => println!(),
            7 => modules::desafio_info::desafio_info(),
            9 => menu_task::donate(),
            0 => {
                println!("Saindo...");
                break;
            }
            _ => println!("Opção inválida. Tente novamente."),
        }
    }
}
