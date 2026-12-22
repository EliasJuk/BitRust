// src/utils/mod.rs

use num_bigint::BigUint;
use num_traits::One;
use std::env;
use std::fs::OpenOptions;
use std::io::{self, Write};

/// Função para limpar a tela do terminal
pub fn clear_console() {
    let mut stdout = io::stdout().lock();

    if let Err(error) = stdout
        .write_all(b"\x1b[2J\x1b[1;1H")
        .and_then(|_| stdout.flush())
    {
        eprintln!("Falha ao limpar o terminal: {error}");
    }
}

/// Função para pausar a execução até o usuário pressionar Enter
pub fn pause_until_enter() {
    let output = {
        let mut stdout = io::stdout().lock();

        write!(stdout, "\nPressione Enter para voltar ao menu... ").and_then(|_| stdout.flush())
    };

    if let Err(error) = output {
        eprintln!("Falha ao exibir a mensagem: {error}");
        return;
    }

    let mut input = String::new();

    if let Err(error) = io::stdin().read_line(&mut input) {
        eprintln!("Falha ao ler a entrada: {error}");
    }
}

/// Exibe uma mensagem e lê uma entrada do usuário.
pub fn read_input(prompt: &str) -> io::Result<Option<String>> {
    {
        let mut stdout = io::stdout().lock();

        write!(stdout, "{}", prompt)?;
        stdout.flush()?;
    }

    let mut input = String::new();

    match io::stdin().read_line(&mut input)? {
        0 => Ok(None),
        _ => Ok(Some(input.trim().to_string())),
    }
}

/// Função para calcular o número de combinações entre o StartHash e o EndHash
pub fn calcular_combinacoes(start_hash: &str, end_hash: &str) -> Result<BigUint, String> {
    // Convertendo as strings hexadecimais para BigInt
    let start = match hex_to_bigint(start_hash) {
        Ok(value) => value,
        Err(e) => return Err(format!("Erro no StartHash: {}", e)),
    };

    let end = match hex_to_bigint(end_hash) {
        Ok(value) => value,
        Err(e) => return Err(format!("Erro no EndHash: {}", e)),
    };

    // Calcula a diferença entre os dois valores
    let diff = if end > start {
        end - start
    } else {
        start - end
    };

    Ok(diff + BigUint::one())
}

/// Função para converter de hexadecimal para BigInt
pub fn hex_to_bigint(hex: &str) -> Result<BigUint, String> {
    let hex = hex.trim().to_lowercase(); // Remove espaços e converte para minúsculas

    // Verifica se o valor é "null" ou está vazio
    if hex.is_empty() || hex == "null" {
        return Err("Valor inválido: 'null' ou vazio.".to_string());
    }

    // Verifica se a string contém apenas caracteres hexadecimais
    if hex.chars().all(|c| c.is_ascii_hexdigit()) {
        match BigUint::parse_bytes(hex.as_bytes(), 16) {
            Some(value) => Ok(value),
            None => Err("Erro na conversão do valor hexadecimal para BigInt.".to_string()),
        }
    } else {
        Err("A string contém caracteres não hexadecimais.".to_string())
    }
}

/// Função para salvar o resultado no arquivo resultado.txt
pub fn salvar_resultado(endereco: &str, _chave_privada: &str) {
    // Obtem o diretório do executável
    let exe_dir = env::current_exe()
        .expect("Falha ao obter o diretório do executável")
        .parent() // Obtém o diretório pai
        .expect("Falha ao obter o diretório pai do executável")
        .to_path_buf();

    // Concatena o nome do arquivo com o diretório do executável
    let arquivo_path = exe_dir.join("resultado.txt");

    // Abre o arquivo (cria se não existir, apende caso já exista)
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(arquivo_path)
        .expect("Não foi possível abrir o arquivo");

    // Escreve no arquivo
    writeln!(file, "Endereço encontrado: {}", endereco).expect("Falha ao escrever no arquivo");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_zero() {
        assert_eq!(hex_to_bigint("0").unwrap(), BigUint::from(0u32));
    }

    #[test]
    fn parses_valid_hex() {
        assert_eq!(hex_to_bigint("ff").unwrap(), BigUint::from(255u32));
    }

    #[test]
    fn accepts_uppercase_hex() {
        assert_eq!(hex_to_bigint("FF").unwrap(), BigUint::from(255u32));
    }

    #[test]
    fn accepts_surrounding_whitespace() {
        assert_eq!(hex_to_bigint("  ff  ").unwrap(), BigUint::from(255u32));
    }

    #[test]
    fn rejects_empty_input() {
        assert!(hex_to_bigint("").is_err());
    }

    #[test]
    fn rejects_null_input() {
        assert!(hex_to_bigint("null").is_err());
    }

    #[test]
    fn rejects_invalid_hex() {
        assert!(hex_to_bigint("xyz").is_err());
    }

    #[test]
    fn rejects_negative_input() {
        assert!(hex_to_bigint("-1").is_err());
    }

    #[test]
    fn parses_single_hex_digit() {
        assert_eq!(hex_to_bigint("a").unwrap(), BigUint::from(10u32));
    }

    #[test]
    fn accepts_leading_zeros() {
        assert_eq!(hex_to_bigint("000f").unwrap(), BigUint::from(15u32));
    }

    #[test]
    fn rejects_whitespace_only() {
        assert!(hex_to_bigint("   ").is_err());
    }

    #[test]
    fn rejects_hex_prefix() {
        assert!(hex_to_bigint("0xff").is_err());
    }

    #[test]
    fn rejects_internal_whitespace() {
        assert!(hex_to_bigint("ff ff").is_err());
    }

    #[test]
    fn rejects_uppercase_null() {
        assert!(hex_to_bigint("NULL").is_err());
    }
}
