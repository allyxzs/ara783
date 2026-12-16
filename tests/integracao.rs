//! Testes de integração do ARA 783: núcleo do cache, demo/grafico
//! determinísticos e o roteador web (health/demo/POST/página).

use ara783::exemplo::{resultado_demo, CARGA_DEMO};
use ara783::grafico::grafico_svg;
use ara783::json::{analisar, resultado_json, Valor};
use ara783::nucleo::{
    analisar_carga, chave, normalizar_sql, relatorio_texto, simular, tabelas_de, Cache, Config,
    Desfecho,
};
use ara783::web::rotear;

fn cfg(capacidade: usize) -> Config {
    Config {
        capacidade,
        ttl: 60,
        stale: 30,
    }
}

#[test]
fn normalizacao_iguala_espacos_caixa_e_ponto_e_virgula() {
    assert_eq!(
        normalizar_sql("SELECT  nome,preco   FROM cardapio WHERE ativo=?;"),
        normalizar_sql("select nome, preco from cardapio where ativo = ?")
    );
    assert_eq!(
        normalizar_sql("SELECT a FROM t JOIN u ON u.id = t.u_id"),
        "select a from t join u on u.id=t.u_id"
    );
}

#[test]
fn chave_separa_parametros() {
    let a = chave("SELECT * FROM pedidos WHERE mesa = ?", &["7".into()]);
    let b = chave("SELECT * FROM pedidos WHERE mesa = ?", &["8".into()]);
    assert_ne!(a, b);
    assert_eq!(
        a,
        chave("select * from pedidos where mesa=?", &["7".into()])
    );
}

#[test]
fn tabelas_de_from_join_into_update() {
    assert_eq!(
        tabelas_de("SELECT * FROM pedidos JOIN clientes ON clientes.id = pedidos.cliente_id"),
        vec!["pedidos", "clientes"]
    );
    assert_eq!(tabelas_de("INSERT INTO estoque (item) VALUES (?)"), vec!["estoque"]);
    assert_eq!(tabelas_de("UPDATE cardapio SET preco = ?"), vec!["cardapio"]);
    assert!(tabelas_de("SELECT 1").is_empty());
}

#[test]
fn miss_depois_hit_com_idade() {
    let mut c = Cache::new(cfg(4));
    let (d, _) = c.consultar("SELECT nome FROM cardapio", &[], 48, 0);
    assert_eq!(d, Desfecho::Miss { expirou: false });
    let (d, _) = c.consultar("select nome from cardapio;", &[], 48, 15);
    assert_eq!(d, Desfecho::Hit { idade: 15 });
    assert_eq!(c.len(), 1);
}

#[test]
fn stale_dentro_da_janela_revalida() {
    let mut c = Cache::new(cfg(4));
    c.consultar("SELECT item FROM estoque", &[], 62, 0);
    // idade 75: passou do TTL 60, dentro da janela stale de 30
    let (d, _) = c.consultar("SELECT item FROM estoque", &[], 62, 75);
    assert_eq!(d, Desfecho::Stale { idade: 75 });
    // revalidado: 10s depois volta a ser hit fresco
    let (d, _) = c.consultar("SELECT item FROM estoque", &[], 62, 85);
    assert_eq!(d, Desfecho::Hit { idade: 10 });
}

#[test]
fn vencido_alem_da_janela_e_miss_com_expiracao() {
    let mut c = Cache::new(cfg(4));
    c.consultar("SELECT item FROM estoque", &[], 62, 0);
    let (d, _) = c.consultar("SELECT item FROM estoque", &[], 62, 200);
    assert_eq!(d, Desfecho::Miss { expirou: true });
}

#[test]
fn escrita_invalida_so_quem_depende_da_tabela() {
    let mut c = Cache::new(cfg(8));
    c.consultar("SELECT * FROM pedidos", &[], 35, 0);
    c.consultar("SELECT * FROM pedidos JOIN clientes ON clientes.id = pedidos.cliente_id", &[], 90, 1);
    c.consultar("SELECT * FROM cardapio", &[], 48, 2);
    assert_eq!(c.escrever("clientes"), 1); // só o join
    assert_eq!(c.escrever("pedidos"), 1);
    assert_eq!(c.len(), 1); // cardapio sobrevive
    assert_eq!(c.escrever("inexistente"), 0);
}

#[test]
fn lru_despeja_o_menos_usado_recentemente() {
    let mut c = Cache::new(cfg(2));
    c.consultar("SELECT * FROM a", &[], 10, 0);
    c.consultar("SELECT * FROM b", &[], 10, 1);
    // usa "a" de novo: "b" vira o menos recente
    let (d, _) = c.consultar("SELECT * FROM a", &[], 10, 2);
    assert!(matches!(d, Desfecho::Hit { .. }));
    let (_, despejos) = c.consultar("SELECT * FROM c", &[], 10, 3);
    assert_eq!(despejos, 1);
    // "b" foi despejado: consultar de novo é miss
    let (d, _) = c.consultar("SELECT * FROM b", &[], 10, 4);
    assert_eq!(d, Desfecho::Miss { expirou: false });
}

#[test]
fn capacidade_zero_nao_guarda_nada() {
    let mut c = Cache::new(cfg(0));
    let (d, _) = c.consultar("SELECT * FROM a", &[], 10, 0);
    assert_eq!(d, Desfecho::Miss { expirou: false });
    assert!(c.is_empty());
}

#[test]
fn demo_tem_placar_esperado() {
    let r = resultado_demo();
    assert_eq!(r.consultas, 14);
    assert_eq!(r.hits, 3);
    assert_eq!(r.stale, 1);
    assert_eq!(r.misses, 10);
    assert_eq!(r.invalidacoes, 3); // pedidos (1) + clientes (2, com o join)
    assert_eq!(r.expiracoes, 1);
    assert_eq!(r.eviccoes, 2);
    assert_eq!(r.entradas.len(), 4);
    assert!((r.hit_rate() - 4.0 / 14.0).abs() < 1e-9);
    assert!(r.economia_ms() > 0);
    assert!(r.entradas.iter().any(|e| e.estado == "vencido"));
    assert!(r.entradas.iter().any(|e| e.estado == "vencendo"));
}

#[test]
fn demo_e_deterministica() {
    assert_eq!(resultado_json(&resultado_demo()), resultado_json(&resultado_demo()));
    let texto = relatorio_texto(&resultado_demo(), "demo");
    assert!(texto.contains("Hit rate"));
    assert!(texto.contains("STALE"));
}

#[test]
fn grafico_e_deterministico_e_mostra_a_geladeira() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.starts_with("<svg"));
    assert!(a.contains("ARA 783"));
    assert!(a.contains("VENCIDO"));
}

#[test]
fn analisar_carga_com_padrao_e_erros() {
    let (c, ev) = analisar_carga(
        r#"{"eventos":[{"t":0,"tipo":"consulta","sql":"SELECT 1 FROM t"}]}"#,
    )
    .unwrap();
    assert_eq!(c.capacidade, 128);
    assert_eq!(ev[0].custo_ms, 40);
    assert!(analisar_carga("{}").is_err());
    assert!(analisar_carga(r#"{"eventos":[]}"#).is_err());
    assert!(analisar_carga(r#"{"eventos":[{"tipo":"voar"}]}"#).is_err());
    assert!(analisar_carga(r#"{"eventos":[{"tipo":"consulta"}]}"#).is_err());
    assert!(analisar_carga(r#"{"eventos":[{"tipo":"escrita"}]}"#).is_err());
    assert!(analisar_carga("não é json").is_err());
    // escrita tira a tabela do SQL quando ela não vem no campo
    let (_, ev) = analisar_carga(
        r#"{"eventos":[{"t":1,"tipo":"escrita","sql":"UPDATE estoque SET qtd = ?"}]}"#,
    )
    .unwrap();
    assert_eq!(ev[0].tabela, "estoque");
}

#[test]
fn simulacao_conta_economia() {
    let (c, ev) = analisar_carga(
        r#"{"capacidade":4,"ttl_segundos":60,"stale_segundos":30,"eventos":[
            {"t":0,"tipo":"consulta","sql":"SELECT * FROM t","custo_ms":100},
            {"t":10,"tipo":"consulta","sql":"SELECT * FROM t","custo_ms":100},
            {"t":20,"tipo":"consulta","sql":"SELECT * FROM t","custo_ms":100}]}"#,
    )
    .unwrap();
    let r = simular(c, &ev);
    assert_eq!(r.custo_sem_cache_ms, 300);
    assert_eq!(r.custo_com_cache_ms, 102); // 100 + 1 + 1
    assert_eq!(r.economia_ms(), 198);
}

#[test]
fn parser_json_valores_e_escapes() {
    let v = analisar(r#"{"a":[1,2.5,"x\nç",true,null],"b":{"c":"é"}}"#).unwrap();
    assert_eq!(v.campo("a").and_then(Valor::lista).unwrap().len(), 5);
    assert_eq!(
        v.campo("b").and_then(|b| b.campo("c")).and_then(Valor::texto),
        Some("é")
    );
    assert!(analisar("{").is_err());
    assert!(analisar("[1,]").is_err());
}

#[test]
fn web_health_demo_post_e_pagina() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara783\",\"porta\":7830}");

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    let v = analisar(&corpo).unwrap();
    assert_eq!(v.campo("consultas").and_then(Valor::numero), Some(14.0));

    let (status, _, corpo) = rotear("POST", "/api/simular", CARGA_DEMO);
    assert_eq!(status, 200);
    assert!(corpo.contains("\"hit_rate\""));

    let (status, _, _) = rotear("POST", "/api/simular", "{quebrado");
    assert_eq!(status, 400);
    let (status, _, _) = rotear("POST", "/api/simular", "");
    assert_eq!(status, 400);

    let (status, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("geladeira"));
    assert!(corpo.contains("prancheta"));
    assert!(corpo.contains("termometro") || corpo.contains("termômetro"));

    assert_eq!(rotear("GET", "/nada", "").0, 404);
    assert_eq!(rotear("DELETE", "/api/demo", "").0, 405);
}
