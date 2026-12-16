//! ARA 783 · Cache de Consultas — reaproveitar sem dado velho, 100% local.
//!
//! Cache de consultas simulado com chave por SQL normalizado + parâmetros,
//! dependências por tabela, TTL, janela stale-while-revalidate, invalidação
//! ao escrever numa tabela e despejo LRU por capacidade. Só stdlib, zero
//! crates externas; o servidor escuta apenas em 127.0.0.1:7830.

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
