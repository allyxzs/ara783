//! Núcleo do cache de consultas: chave por SQL normalizado + parâmetros,
//! dependências por tabela, TTL, janela stale-while-revalidate, invalidação
//! por escrita e despejo LRU. Relógio lógico em segundos — a simulação é
//! determinística e não lê o relógio da máquina.

use crate::json::{analisar, Valor};

#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub capacidade: usize,
    pub ttl: u64,
    pub stale: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            capacidade: 128,
            ttl: 60,
            stale: 30,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Evento {
    pub t: u64,
    pub tipo: String, // "consulta" ou "escrita"
    pub sql: String,
    pub params: Vec<String>,
    pub custo_ms: u64,
    pub tabela: String,
}

#[derive(Debug, Clone)]
pub struct Registro {
    pub t: u64,
    pub resultado: &'static str, // hit | miss | stale | escrita
    pub descricao: String,
}

#[derive(Debug, Clone)]
pub struct EntradaInfo {
    pub sql: String,
    pub params: Vec<String>,
    pub tabelas: Vec<String>,
    pub idade: u64,
    pub estado: &'static str, // fresco | vencendo (stale) | vencido
    pub acessos: u64,
    pub custo_ms: u64,
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub consultas: u64,
    pub hits: u64,
    pub misses: u64,
    pub stale: u64,
    pub invalidacoes: u64,
    pub expiracoes: u64,
    pub eviccoes: u64,
    pub custo_sem_cache_ms: u64,
    pub custo_com_cache_ms: u64,
    pub capacidade: usize,
    pub ttl: u64,
    pub stale_janela: u64,
    pub fim: u64,
    pub registros: Vec<Registro>,
    pub entradas: Vec<EntradaInfo>,
}

impl Resultado {
    /// Fração servida sem ir ao banco (hit fresco + stale revalidado).
    pub fn hit_rate(&self) -> f64 {
        if self.consultas == 0 {
            0.0
        } else {
            (self.hits + self.stale) as f64 / self.consultas as f64
        }
    }
    pub fn economia_ms(&self) -> u64 {
        self.custo_sem_cache_ms.saturating_sub(self.custo_com_cache_ms)
    }
    pub fn economia_pct(&self) -> f64 {
        if self.custo_sem_cache_ms == 0 {
            0.0
        } else {
            self.economia_ms() as f64 * 100.0 / self.custo_sem_cache_ms as f64
        }
    }
}

/// Normaliza o SQL para a chave: minúsculas, espaços colapsados, sem espaço
/// em volta de `=`, `,`, parênteses e ponto, sem `;` final. Assim
/// `SELECT  nome,preco FROM t WHERE ativo=?;` e a versão espaçada batem.
pub fn normalizar_sql(sql: &str) -> String {
    let minusculas = sql.trim().trim_end_matches(';').trim().to_lowercase();
    let colapsado = minusculas.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::with_capacity(colapsado.len());
    let chars: Vec<char> = colapsado.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c == ' ' {
            let antes = chars.get(i.wrapping_sub(1)).copied();
            let depois = chars.get(i + 1).copied();
            let cola_antes = matches!(antes, Some('=' | ',' | '(' | '.'));
            let cola_depois = matches!(depois, Some('=' | ',' | '(' | ')' | '.'));
            if cola_antes || cola_depois {
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// Chave do pote: SQL normalizado + parâmetros na ordem.
pub fn chave(sql: &str, params: &[String]) -> String {
    format!("{} :: {}", normalizar_sql(sql), params.join(","))
}

/// Tabelas das quais a consulta depende: palavra depois de FROM, JOIN,
/// INTO ou UPDATE (sem duplicar, na ordem em que aparecem).
pub fn tabelas_de(sql: &str) -> Vec<String> {
    let norm = normalizar_sql(sql);
    let tokens: Vec<&str> = norm
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|t| !t.is_empty())
        .collect();
    let mut tabelas: Vec<String> = Vec::new();
    for (i, tok) in tokens.iter().enumerate() {
        if matches!(*tok, "from" | "join" | "into" | "update") {
            if let Some(&prox) = tokens.get(i + 1) {
                if !matches!(prox, "select" | "where" | "on") && !tabelas.iter().any(|t| t == prox)
                {
                    tabelas.push(prox.to_string());
                }
            }
        }
    }
    tabelas
}

struct Entrada {
    chave: String,
    sql: String,
    params: Vec<String>,
    tabelas: Vec<String>,
    criado_em: u64,
    custo_ms: u64,
    acessos: u64,
    ultimo_uso: u64, // sequência lógica para o LRU
}

pub struct Cache {
    cfg: Config,
    entradas: Vec<Entrada>,
    sequencia: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Desfecho {
    Hit { idade: u64 },
    Stale { idade: u64 },
    Miss { expirou: bool },
}

impl Cache {
    pub fn new(cfg: Config) -> Self {
        Cache {
            cfg,
            entradas: Vec::new(),
            sequencia: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.entradas.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entradas.is_empty()
    }

    /// Consulta no instante lógico `agora`. Hit fresco serve do pote;
    /// vencido mas dentro da janela stale serve o velho e revalida na hora
    /// (stale-while-revalidate); fora da janela, ou ausente, é miss e o
    /// resultado novo entra no cache (despejando o LRU se lotado).
    /// Devolve (desfecho, despejos LRU causados).
    pub fn consultar(
        &mut self,
        sql: &str,
        params: &[String],
        custo_ms: u64,
        agora: u64,
    ) -> (Desfecho, u64) {
        self.sequencia += 1;
        let seq = self.sequencia;
        let chave = chave(sql, params);
        if let Some(e) = self.entradas.iter_mut().find(|e| e.chave == chave) {
            let idade = agora.saturating_sub(e.criado_em);
            e.acessos += 1;
            e.ultimo_uso = seq;
            if idade <= self.cfg.ttl {
                return (Desfecho::Hit { idade }, 0);
            }
            if idade <= self.cfg.ttl + self.cfg.stale {
                e.criado_em = agora; // revalidado depois de servir o stale
                e.custo_ms = custo_ms;
                return (Desfecho::Stale { idade }, 0);
            }
            e.criado_em = agora;
            e.custo_ms = custo_ms;
            return (Desfecho::Miss { expirou: true }, 0);
        }
        let mut despejos = 0;
        if self.cfg.capacidade > 0 {
            while self.entradas.len() >= self.cfg.capacidade {
                if let Some((pos, _)) = self
                    .entradas
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, e)| e.ultimo_uso)
                {
                    self.entradas.remove(pos);
                    despejos += 1;
                } else {
                    break;
                }
            }
            self.entradas.push(Entrada {
                chave,
                sql: normalizar_sql(sql),
                params: params.to_vec(),
                tabelas: tabelas_de(sql),
                criado_em: agora,
                custo_ms,
                acessos: 1,
                ultimo_uso: seq,
            });
        }
        (Desfecho::Miss { expirou: false }, despejos)
    }

    /// Escrita numa tabela joga fora todo pote que depende dela.
    pub fn escrever(&mut self, tabela: &str) -> usize {
        let tabela = tabela.trim().to_lowercase();
        let antes = self.entradas.len();
        self.entradas
            .retain(|e| !e.tabelas.iter().any(|t| *t == tabela));
        antes - self.entradas.len()
    }

    fn retrato(&self, fim: u64) -> Vec<EntradaInfo> {
        let mut infos: Vec<EntradaInfo> = self
            .entradas
            .iter()
            .map(|e| {
                let idade = fim.saturating_sub(e.criado_em);
                let estado = if idade <= self.cfg.ttl {
                    "fresco"
                } else if idade <= self.cfg.ttl + self.cfg.stale {
                    "vencendo"
                } else {
                    "vencido"
                };
                EntradaInfo {
                    sql: e.sql.clone(),
                    params: e.params.clone(),
                    tabelas: e.tabelas.clone(),
                    idade,
                    estado,
                    acessos: e.acessos,
                    custo_ms: e.custo_ms,
                }
            })
            .collect();
        infos.sort_by(|a, b| a.sql.cmp(&b.sql).then(a.params.cmp(&b.params)));
        infos
    }
}

/// Lê a carga de trabalho JSON: {capacidade, ttl_segundos, stale_segundos,
/// eventos:[{t, tipo, sql, params, custo_ms, tabela}]}. Campos de config
/// são opcionais; eventos é obrigatório e não vazio.
pub fn analisar_carga(texto: &str) -> Result<(Config, Vec<Evento>), String> {
    let raiz = analisar(texto)?;
    let mut cfg = Config::default();
    if let Some(n) = raiz.campo("capacidade").and_then(Valor::numero) {
        cfg.capacidade = n.max(0.0) as usize;
    }
    if let Some(n) = raiz.campo("ttl_segundos").and_then(Valor::numero) {
        cfg.ttl = n.max(0.0) as u64;
    }
    if let Some(n) = raiz.campo("stale_segundos").and_then(Valor::numero) {
        cfg.stale = n.max(0.0) as u64;
    }
    let lista = raiz
        .campo("eventos")
        .and_then(Valor::lista)
        .ok_or("a carga precisa de \"eventos\": [...]")?;
    if lista.is_empty() {
        return Err("\"eventos\" está vazio — nada para simular".to_string());
    }
    let mut eventos = Vec::new();
    for (i, item) in lista.iter().enumerate() {
        let tipo = item
            .campo("tipo")
            .and_then(Valor::texto)
            .unwrap_or("consulta")
            .to_lowercase();
        if tipo != "consulta" && tipo != "escrita" {
            return Err(format!("evento {i}: tipo \"{tipo}\" não é consulta nem escrita"));
        }
        let sql = item
            .campo("sql")
            .and_then(Valor::texto)
            .unwrap_or("")
            .to_string();
        let mut tabela = item
            .campo("tabela")
            .and_then(Valor::texto)
            .unwrap_or("")
            .to_string();
        if tipo == "consulta" && sql.trim().is_empty() {
            return Err(format!("evento {i}: consulta sem \"sql\""));
        }
        if tipo == "escrita" && tabela.trim().is_empty() {
            tabela = tabelas_de(&sql).into_iter().next().unwrap_or_default();
            if tabela.is_empty() {
                return Err(format!("evento {i}: escrita sem \"tabela\" (nem SQL de onde tirar)"));
            }
        }
        let params = item
            .campo("params")
            .and_then(Valor::lista)
            .map(|l| l.iter().map(Valor::como_param).collect())
            .unwrap_or_default();
        eventos.push(Evento {
            t: item.campo("t").and_then(Valor::numero).unwrap_or(0.0).max(0.0) as u64,
            tipo,
            sql,
            params,
            custo_ms: item
                .campo("custo_ms")
                .and_then(Valor::numero)
                .unwrap_or(40.0)
                .max(0.0) as u64,
            tabela,
        });
    }
    Ok((cfg, eventos))
}

/// Roda a carga inteira no relógio lógico dos eventos.
pub fn simular(cfg: Config, eventos: &[Evento]) -> Resultado {
    let mut cache = Cache::new(cfg);
    let mut r = Resultado {
        consultas: 0,
        hits: 0,
        misses: 0,
        stale: 0,
        invalidacoes: 0,
        expiracoes: 0,
        eviccoes: 0,
        custo_sem_cache_ms: 0,
        custo_com_cache_ms: 0,
        capacidade: cfg.capacidade,
        ttl: cfg.ttl,
        stale_janela: cfg.stale,
        fim: eventos.iter().map(|e| e.t).max().unwrap_or(0),
        registros: Vec::new(),
        entradas: Vec::new(),
    };
    for ev in eventos {
        if ev.tipo == "escrita" {
            let fora = cache.escrever(&ev.tabela);
            r.invalidacoes += fora as u64;
            r.registros.push(Registro {
                t: ev.t,
                resultado: "escrita",
                descricao: format!(
                    "escrita em {} → {} pote(s) invalidado(s)",
                    ev.tabela.to_lowercase(),
                    fora
                ),
            });
            continue;
        }
        r.consultas += 1;
        r.custo_sem_cache_ms += ev.custo_ms;
        let (desfecho, despejos) = cache.consultar(&ev.sql, &ev.params, ev.custo_ms, ev.t);
        r.eviccoes += despejos;
        let rotulo = rotulo_consulta(&ev.sql, &ev.params);
        let (resultado, descricao, custo) = match desfecho {
            Desfecho::Hit { idade } => {
                r.hits += 1;
                (
                    "hit",
                    format!("HIT  {rotulo} (idade {idade}s, servido do pote)"),
                    1,
                )
            }
            Desfecho::Stale { idade } => {
                r.stale += 1;
                (
                    "stale",
                    format!(
                        "STALE {rotulo} (idade {idade}s > TTL {}s: serviu o velho e revalidou)",
                        cfg.ttl
                    ),
                    2,
                )
            }
            Desfecho::Miss { expirou } => {
                r.misses += 1;
                if expirou {
                    r.expiracoes += 1;
                }
                let motivo = if expirou {
                    "pote vencido além da janela stale, refez no banco"
                } else {
                    "sem pote, foi ao banco e guardou"
                };
                ("miss", format!("MISS {rotulo} ({motivo})"), ev.custo_ms)
            }
        };
        r.custo_com_cache_ms += custo;
        let mut descricao = descricao;
        if despejos > 0 {
            descricao.push_str(&format!(" · despejou {despejos} pote(s) LRU (geladeira cheia)"));
        }
        r.registros.push(Registro {
            t: ev.t,
            resultado,
            descricao,
        });
    }
    r.entradas = cache.retrato(r.fim);
    r
}

fn rotulo_consulta(sql: &str, params: &[String]) -> String {
    let tabelas = tabelas_de(sql);
    let base = if tabelas.is_empty() {
        normalizar_sql(sql)
    } else {
        tabelas.join("+")
    };
    if params.is_empty() {
        base
    } else {
        format!("{base} [{}]", params.join(", "))
    }
}

pub fn fmt_pct(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}

pub fn relatorio_texto(r: &Resultado, origem: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "Carga: {origem} · geladeira para {} pote(s) · TTL {}s · janela stale {}s · turno de {}s\n\n",
        r.capacidade, r.ttl, r.stale_janela, r.fim
    ));
    for reg in &r.registros {
        s.push_str(&format!("  t={:>3}s  {}\n", reg.t, reg.descricao));
    }
    s.push_str(&format!(
        "\nPlacar do turno: {} consultas · {} hits · {} stale · {} misses\n",
        r.consultas, r.hits, r.stale, r.misses
    ));
    s.push_str(&format!(
        "Hit rate (fresco + stale): {}% · invalidações por escrita: {} · expirações: {} · despejos LRU: {}\n",
        fmt_pct(r.hit_rate() * 100.0),
        r.invalidacoes,
        r.expiracoes,
        r.eviccoes
    ));
    s.push_str(&format!(
        "Custo sem cache: {} ms · com cache: {} ms · economia estimada: {} ms ({}%)\n",
        r.custo_sem_cache_ms,
        r.custo_com_cache_ms,
        r.economia_ms(),
        fmt_pct(r.economia_pct())
    ));
    s.push_str(&format!(
        "\nPotes na geladeira no fim do turno ({}):\n",
        r.entradas.len()
    ));
    for e in &r.entradas {
        s.push_str(&format!(
            "  [{}] {} [{}] · tabelas {} · idade {}s de {}s de validade · {} acesso(s)\n",
            e.estado.to_uppercase(),
            e.sql,
            e.params.join(", "),
            e.tabelas.join("+"),
            e.idade,
            r.ttl,
            e.acessos
        ));
    }
    s
}
