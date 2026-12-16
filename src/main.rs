//! CLI do ARA 783 · Cache de Consultas:
//! demo, simular, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara783::exemplo::resultado_demo;
use ara783::grafico::grafico_svg;
use ara783::json::resultado_json;
use ara783::nucleo::{analisar_carga, relatorio_texto, simular};
use ara783::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 783 · Cache de Consultas — reaproveitar sem dado velho
Simulador local de cache de consultas: chave por SQL normalizado +
parâmetros, dependências por tabela, TTL, janela stale, invalidação
por escrita e despejo LRU. A geladeira do restaurante: cada resultado
guardado é um pote etiquetado, com validade.

Uso:
  ara783 demo                          roda o turno de demonstração embutido
  ara783 simular <carga.json>          simula uma carga de trabalho JSON
  ara783 simular <carga.json> --json   resultado em JSON
  ara783 grafico [caminho]             gera o SVG da geladeira (padrão: assets/grafico.svg)
  ara783 serve [porta]                 geladeira interativa em http://127.0.0.1:7830/
  ara783 --version                     versão
  ara783 --help                        esta ajuda

Exemplo de carga (exemplo/carga.json):
  {\"capacidade\": 4, \"ttl_segundos\": 60, \"stale_segundos\": 30,
   \"eventos\": [
     {\"t\": 0, \"tipo\": \"consulta\", \"sql\": \"SELECT nome FROM cardapio WHERE ativo = ?\",
      \"params\": [\"1\"], \"custo_ms\": 48},
     {\"t\": 20, \"tipo\": \"escrita\", \"tabela\": \"cardapio\"}]}

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            let r = resultado_demo();
            println!("ARA 783 · Cache de Consultas — turno de demonstração");
            print!("{}", relatorio_texto(&r, "exemplo/carga.json (embutida)"));
            ExitCode::SUCCESS
        }
        "simular" => simular_cli(&args[1..]),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico da geladeira escrito em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args
                .get(1)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara783 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}

fn simular_cli(args: &[String]) -> ExitCode {
    let Some(caminho) = args.first() else {
        eprintln!("uso: ara783 simular <carga.json> [--json]");
        return ExitCode::FAILURE;
    };
    let json = args.iter().any(|a| a == "--json");
    let texto = match std::fs::read_to_string(caminho) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("não consegui ler {caminho}: {e}");
            return ExitCode::FAILURE;
        }
    };
    match analisar_carga(&texto) {
        Ok((cfg, eventos)) => {
            let r = simular(cfg, &eventos);
            if json {
                println!("{}", resultado_json(&r));
            } else {
                println!("ARA 783 · Cache de Consultas");
                print!("{}", relatorio_texto(&r, caminho));
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("carga inválida em {caminho}: {e}");
            ExitCode::FAILURE
        }
    }
}
