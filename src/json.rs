//! JSON manual (só stdlib): um parser de valores completo o bastante para
//! a carga de trabalho (objetos, listas, textos, números, bool, null) e a
//! serialização do resultado da simulação.

use crate::nucleo::Resultado;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn campo(&self, nome: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == nome).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    /// Representação curta para parâmetro de consulta (texto ou número).
    pub fn como_param(&self) -> String {
        match self {
            Valor::Texto(s) => s.clone(),
            Valor::Num(n) if n.fract() == 0.0 => format!("{}", *n as i64),
            Valor::Num(n) => format!("{n}"),
            Valor::Bool(b) => b.to_string(),
            Valor::Nulo => "null".to_string(),
            _ => String::new(),
        }
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn espiar(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn pular_espacos(&mut self) {
        while matches!(self.espiar(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }
    fn esperar(&mut self, c: char) -> Result<(), String> {
        self.pular_espacos();
        if self.espiar() == Some(c) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava '{c}' na posição {}", self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.pular_espacos();
        match self.espiar() {
            Some('{') => {
                self.pos += 1;
                let mut pares = Vec::new();
                self.pular_espacos();
                if self.espiar() == Some('}') {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err(format!("chave não textual na posição {}", self.pos)),
                    };
                    self.esperar(':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.pular_espacos();
                    match self.espiar() {
                        Some(',') => self.pos += 1,
                        Some('}') => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err(format!("esperava ',' ou '}}' na posição {}", self.pos)),
                    }
                }
            }
            Some('[') => {
                self.pos += 1;
                let mut itens = Vec::new();
                self.pular_espacos();
                if self.espiar() == Some(']') {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.pular_espacos();
                    match self.espiar() {
                        Some(',') => self.pos += 1,
                        Some(']') => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err(format!("esperava ',' ou ']' na posição {}", self.pos)),
                    }
                }
            }
            Some('"') => Ok(Valor::Texto(self.texto()?)),
            Some(c) if c == '-' || c.is_ascii_digit() => self.numero(),
            Some(_) => {
                let resto: String = self.chars[self.pos..].iter().take(5).collect();
                if resto.starts_with("true") {
                    self.pos += 4;
                    Ok(Valor::Bool(true))
                } else if resto.starts_with("false") {
                    self.pos += 5;
                    Ok(Valor::Bool(false))
                } else if resto.starts_with("null") {
                    self.pos += 4;
                    Ok(Valor::Nulo)
                } else {
                    Err(format!("valor inesperado na posição {}", self.pos))
                }
            }
            None => Err("fim inesperado do JSON".to_string()),
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.pos += 1; // aspas iniciais
        let mut out = String::new();
        loop {
            match self.espiar() {
                None => return Err("texto JSON sem fechamento".to_string()),
                Some('"') => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some('\\') => {
                    self.pos += 1;
                    match self.espiar() {
                        Some('"') => out.push('"'),
                        Some('\\') => out.push('\\'),
                        Some('/') => out.push('/'),
                        Some('n') => out.push('\n'),
                        Some('r') => out.push('\r'),
                        Some('t') => out.push('\t'),
                        Some('b') => out.push('\u{0008}'),
                        Some('f') => out.push('\u{000c}'),
                        Some('u') => {
                            let hex: String =
                                self.chars[self.pos + 1..].iter().take(4).collect();
                            let mut code = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido".to_string())?;
                            self.pos += 4;
                            if (0xD800..0xDC00).contains(&code)
                                && self.chars.get(self.pos + 1) == Some(&'\\')
                                && self.chars.get(self.pos + 2) == Some(&'u')
                            {
                                let hex2: String =
                                    self.chars[self.pos + 3..].iter().take(4).collect();
                                if let Ok(baixo) = u32::from_str_radix(&hex2, 16) {
                                    if (0xDC00..0xE000).contains(&baixo) {
                                        code = 0x10000 + ((code - 0xD800) << 10) + (baixo - 0xDC00);
                                        self.pos += 6;
                                    }
                                }
                            }
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err(format!("escape inválido na posição {}", self.pos)),
                    }
                    self.pos += 1;
                }
                Some(c) => {
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while matches!(self.espiar(), Some(c) if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')) {
            self.pos += 1;
        }
        let trecho: String = self.chars[inicio..self.pos].iter().collect();
        trecho
            .parse::<f64>()
            .map(Valor::Num)
            .map_err(|_| format!("número inválido: {trecho}"))
    }
}

pub fn analisar(texto: &str) -> Result<Valor, String> {
    let mut p = Parser {
        chars: texto.chars().collect(),
        pos: 0,
    };
    let v = p.valor()?;
    p.pular_espacos();
    if p.pos != p.chars.len() {
        return Err(format!("lixo depois do JSON na posição {}", p.pos));
    }
    Ok(v)
}

pub fn texto_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn resultado_json(r: &Resultado) -> String {
    let registros: Vec<String> = r
        .registros
        .iter()
        .map(|x| {
            format!(
                "{{\"t\":{},\"resultado\":{},\"descricao\":{}}}",
                x.t,
                texto_json(x.resultado),
                texto_json(&x.descricao)
            )
        })
        .collect();
    let entradas: Vec<String> = r
        .entradas
        .iter()
        .map(|e| {
            let tabelas: Vec<String> = e.tabelas.iter().map(|t| texto_json(t)).collect();
            format!(
                "{{\"sql\":{},\"params\":{},\"tabelas\":[{}],\"idade_segundos\":{},\"ttl_segundos\":{},\"estado\":{},\"acessos\":{},\"custo_ms\":{}}}",
                texto_json(&e.sql),
                texto_json(&e.params.join(", ")),
                tabelas.join(","),
                e.idade,
                r.ttl,
                texto_json(e.estado),
                e.acessos,
                e.custo_ms
            )
        })
        .collect();
    format!(
        "{{\"consultas\":{},\"hits\":{},\"misses\":{},\"stale\":{},\"invalidacoes\":{},\"expiracoes\":{},\"eviccoes_lru\":{},\"hit_rate\":{:.4},\"custo_sem_cache_ms\":{},\"custo_com_cache_ms\":{},\"economia_ms\":{},\"economia_pct\":{:.2},\"capacidade\":{},\"ttl_segundos\":{},\"stale_segundos\":{},\"fim_segundos\":{},\"registros\":[{}],\"entradas\":[{}]}}",
        r.consultas,
        r.hits,
        r.misses,
        r.stale,
        r.invalidacoes,
        r.expiracoes,
        r.eviccoes,
        r.hit_rate(),
        r.custo_sem_cache_ms,
        r.custo_com_cache_ms,
        r.economia_ms(),
        r.economia_pct(),
        r.capacidade,
        r.ttl,
        r.stale_janela,
        r.fim,
        registros.join(","),
        entradas.join(",")
    )
}
