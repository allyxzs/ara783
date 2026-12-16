# Changelog

## 1.0.0 — 2026-12-16

- Lançamento do ARA 783 · Cache de Consultas (família 7xx Engenharia &
  Qualidade): simulador local de cache de consultas em Rust, só stdlib,
  zero crates externas.
- Núcleo: chave por SQL normalizado + parâmetros, dependências por tabela
  (FROM/JOIN/INTO/UPDATE), TTL, janela stale-while-revalidate, invalidação
  por escrita, despejo LRU por capacidade, hit rate e economia estimada,
  com relógio lógico determinístico.
- CLI `demo` / `simular <carga.json> [--json]` / `grafico` / `serve` /
  `--version`; API JSON em 127.0.0.1:7830 (`/api/health`, `/api/demo`,
  `POST /api/simular`).
- Interface-objeto: a geladeira industrial de um restaurante — prateleiras
  de grade, potes etiquetados com validade, termômetro, selo de vencido e
  prancheta do turno.
