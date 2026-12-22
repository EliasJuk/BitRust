// src/menu_task.rs

use crate::modules::{address_generate, private_to_public_key, puzzle_wallet, wif_generate};
use crate::utils;

use colored::*;

pub fn generate_wif() {
    // Limpar a tela e exibir o menu
    utils::clear_console();
    println!("Example: b3d8c534b0d494ccda1b4dcc47cdc0aa701e39f89c326035f73558e590163dcb");

    // Pergunta para o usuário digitar a chave privada em formato hexadecimal
    let private_key_hex =
        match utils::read_input("\nDigite a chave privada em formato hexadecimal: ") {
            Ok(Some(input)) => input,
            Ok(None) => return,
            Err(error) => {
                eprintln!("Falha ao ler a entrada: {error}");
                return;
            }
        };

    let private_key_hex = private_key_hex.as_str();

    // Chama a função para gerar a chave WIF
    match wif_generate::key_to_wif(private_key_hex) {
        Ok(wif) => {
            println!("\nChave WIF gerada: {}", wif.yellow().bold());
        }
        Err(e) => {
            println!("\nErro: {}", e);
        }
    }

    utils::pause_until_enter();
}

pub fn generate_public_key() {
    utils::clear_console();

    // Pergunta pela chave privada
    println!("Example: c875d4c6b3a2b9db1449be3a3a58d8feadfdf0be49792d7b9e79bde47bafccdb");
    let private_key_hex = match utils::read_input("\nDigite a chave privada: ") {
        Ok(Some(input)) => input,
        Ok(None) => return,
        Err(error) => {
            eprintln!("Falha ao ler a entrada: {error}");
            return;
        }
    };

    let private_key_hex = private_key_hex.as_str();

    // Chama a função para gerar a chave pública comprimida
    match private_to_public_key::private_to_public_key(private_key_hex) {
        Ok(public_key) => {
            // Imprimi a chave pública comprimida em formato hexadecimal
            println!(
                "\nChave pública comprimida: {}",
                format!("{:?}", public_key).blue()
            );
            println!(
                "Chave pública comprimida (hex): {}",
                hex::encode(public_key).yellow().bold()
            );
        }
        Err(e) => {
            println!("Erro: {}", e);
        }
    }

    utils::pause_until_enter();
}

pub fn generate_address() {
    utils::clear_console();
    println!("Example: 02bf1eed286583fe3f3718678083b0b9946ff6c9efe50efd3a274f326eb97c528f");

    // Perguntar pela chave pública comprimida
    let compressed_public_key = match utils::read_input("\nDigite a chave pública comprimida: ") {
        Ok(Some(input)) => input,
        Ok(None) => return,
        Err(error) => {
            eprintln!("Falha ao ler a entrada: {error}");
            return;
        }
    };

    let compressed_public_key = compressed_public_key.as_str();

    // Chamar a função para gerar o endereço Bitcoin
    match address_generate::address_generate(compressed_public_key) {
        Ok(address) => {
            println!("\nEndereço Bitcoin gerado: {}", address.yellow().bold());
        }
        Err(e) => {
            println!("Erro: {}", e);
        }
    }

    utils::pause_until_enter();
}

pub fn puzzle_wallet_challenge() {
    utils::clear_console();
    puzzle_wallet::puzzle_wallet();
}

pub fn donate() {
    utils::clear_console();
    println!(
        "{}",
        "DONATE BTC: bc1qsck9w2x3hkmvjx86dkh94kv4jclx039rj9vd4n".yellow()
    );
    println!(
        "{}",
        "DONATE ETH: 0xb9e0ef47726a05E15f5258572F91B94E618a84F9".green()
    );
    println!(
        "{}",
        "DONATE SOL: 2DcgVYuVqtMZQUSeQiMAx5nQ7RJeuLcL6vM6md2znuVE".magenta()
    );

    utils::pause_until_enter();
}
