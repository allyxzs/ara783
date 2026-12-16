//! Carga de demonstração embutida: o mesmo arquivo de exemplo/carga.json,
//! simulado de forma determinística e offline (relógio lógico, sem rede).

use crate::nucleo::{analisar_carga, simular, Resultado};

pub const CARGA_DEMO: &str = include_str!("../exemplo/carga.json");

pub fn resultado_demo() -> Resultado {
    let (cfg, eventos) = analisar_carga(CARGA_DEMO).expect("carga de demonstração válida");
    simular(cfg, &eventos)
}
