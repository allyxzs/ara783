//! Servidor web local (só 127.0.0.1) e a página-objeto: a geladeira
//! industrial de um restaurante, portas abertas, prateleiras de grade e
//! potes etiquetados com validade. Sem CDN, sem fonte externa —
//! HTML/CSS/JS inline, 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{resultado_demo, CARGA_DEMO};
use crate::json::resultado_json;
use crate::nucleo::{analisar_carga, simular};

pub const PORTA_PADRAO: u16 = 7830;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 783 · Cache de Consultas — geladeira em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 1_048_576 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let mut linhas = texto.lines();
    let primeira = linhas.next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = match texto.find("\r\n\r\n") {
        Some(pos) => &texto[pos + 4..],
        None => "",
    };
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let cabecalho = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cabecalho.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

/// Roteador puro (testável sem socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!("{{\"ok\":true,\"agente\":\"ara783\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => (200, JSON, resultado_json(&resultado_demo())),
        ("POST", "/api/simular") => {
            if corpo.trim().is_empty() {
                return (400, JSON, "{\"erro\":\"corpo vazio: envie a carga JSON\"}".to_string());
            }
            match analisar_carga(corpo) {
                Ok((cfg, eventos)) => (200, JSON, resultado_json(&simular(cfg, &eventos))),
                Err(e) => (
                    400,
                    JSON,
                    format!("{{\"erro\":{}}}", crate::json::texto_json(&e)),
                ),
            }
        }
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/simular") => (
            405,
            JSON,
            "{\"erro\":\"método não permitido nesta rota\"}".to_string(),
        ),
        _ => (404, JSON, "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

pub fn pagina() -> String {
    PAGINA.replace("__CARGA_DEMO__", &escapar_textarea(CARGA_DEMO))
}

fn escapar_textarea(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 783 · Cache de Consultas — a geladeira do restaurante</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family: Georgia, 'Times New Roman', serif; color:#33302a;
    background:
      repeating-linear-gradient(0deg, transparent 0 42px, #b9cfbc 42px 44px),
      repeating-linear-gradient(90deg, transparent 0 42px, #b9cfbc 42px 44px),
      #dce8dd; }
  header { text-align:center; padding:22px 12px 4px; }
  header h1 { margin:0; font-size:30px; letter-spacing:.02em; }
  header p { margin:4px 0 0; font-style:italic; color:#4c5b4e; }
  .cozinha { display:flex; gap:26px; justify-content:center; align-items:flex-start;
             padding:18px 14px 8px; flex-wrap:wrap; }
  /* ---------- a geladeira industrial ---------- */
  .geladeira { position:relative; width:560px; max-width:96vw; background:linear-gradient(100deg,#d3dadc,#aeb9bd 55%,#c7ced1);
    border:3px solid #6e7a7e; border-radius:16px; padding:16px 18px 20px;
    box-shadow: 0 18px 34px rgba(40,55,45,.35), inset 0 0 0 4px rgba(255,255,255,.25); }
  .geladeira::before, .geladeira::after { content:""; position:absolute; bottom:-16px; width:44px; height:16px;
    background:#4c565a; border-radius:0 0 6px 6px; }
  .geladeira::before { left:52px; } .geladeira::after { right:52px; }
  .topo { display:flex; justify-content:space-between; align-items:center; margin-bottom:10px; }
  .marca { font-family:'Courier New',monospace; font-weight:bold; letter-spacing:.22em; color:#46545a;
    border:2px solid #7d8b90; padding:3px 10px; background:#e8edef; }
  .visor { font-family:'Courier New',monospace; background:#22302a; color:#9fe8b4; padding:5px 12px;
    border-radius:5px; border:2px inset #46545a; font-size:17px; }
  .interior { position:relative; background:linear-gradient(#f4f8f6,#e3ede8); border:2px solid #9db3ac;
    border-radius:8px; padding:14px 14px 6px; min-height:452px;
    box-shadow: inset 0 10px 26px rgba(90,120,110,.35); }
  .lampada { position:absolute; top:0; left:50%; transform:translateX(-50%); width:150px; height:12px;
    background:#fff6cf; border:1px solid #d8c98a; border-top:none; border-radius:0 0 8px 8px;
    box-shadow:0 12px 30px 12px rgba(255,240,170,.55); }
  .prateleira { position:relative; display:flex; gap:18px; align-items:flex-end; min-height:118px;
    padding:16px 6px 0; margin-bottom:12px; }
  .prateleira::after { content:""; position:absolute; left:0; right:0; bottom:-7px; height:7px;
    background:repeating-linear-gradient(90deg,#8fa8a0 0 5px,transparent 5px 26px),
               linear-gradient(#a9c0b6,#7d948c); border-radius:3px; }
  /* o pote etiquetado */
  .pote { position:relative; flex:1; max-width:238px; height:102px; cursor:pointer;
    background:rgba(255,255,255,.66); border:2px solid #7d948c; border-radius:8px 8px 12px 12px;
    box-shadow: inset -10px 0 14px rgba(120,150,140,.25); }
  .pote .tampa { position:absolute; top:-13px; left:-5px; right:-5px; height:15px; border-radius:5px;
    border:1px solid rgba(60,45,20,.5); }
  .pote .conteudo { position:absolute; left:7px; right:7px; bottom:6px; height:42px; border-radius:6px; opacity:.5; }
  .etiqueta { position:absolute; top:16px; left:12px; right:12px; background:#f3e5c3;
    border:1px solid #c9b078; padding:5px 8px; transform:rotate(-1.4deg);
    font-family:'Courier New',monospace; font-size:13px; line-height:1.35;
    box-shadow:0 2px 3px rgba(90,70,30,.25); }
  .etiqueta b { font-size:15px; }
  .etiqueta .val { color:#2e6b46; font-weight:bold; }
  .pote.vencendo .etiqueta .val { color:#b06a1b; }
  .pote.vencido .etiqueta .val { color:#b3392e; }
  .pote.vencido { border-color:#b3392e; }
  .selo { position:absolute; top:-16px; right:-10px; width:30px; height:30px; border-radius:50%;
    background:#b3392e; color:#fdfaf2; border:2px solid #fdfaf2; display:flex;
    align-items:center; justify-content:center; font-weight:bold; transform:rotate(10deg);
    box-shadow:0 3px 5px rgba(0,0,0,.3); }
  .pote.selecionado { outline:3px dashed #33566e; outline-offset:3px; }
  .vazio { font-style:italic; color:#6b7d72; padding:30px 10px; text-align:center; }
  /* termômetro pendurado na grade */
  .termometro { position:absolute; top:34px; right:12px; width:16px; height:170px; background:#fdfaf2;
    border:2px solid #6e7a7e; border-radius:9px; }
  .termometro i { position:absolute; left:3px; right:3px; bottom:20px; height:86px; background:#3d7ea6; border-radius:4px; }
  .termometro::after { content:""; position:absolute; left:50%; bottom:-7px; transform:translateX(-50%);
    width:26px; height:26px; border-radius:50%; background:#3d7ea6; border:2px solid #6e7a7e; }
  .termometro span { position:absolute; top:-24px; left:50%; transform:translateX(-50%);
    font-family:'Courier New',monospace; font-size:13px; color:#33566e; white-space:nowrap; }
  .portas { display:flex; justify-content:space-between; margin-top:14px; }
  .puxador { width:150px; height:14px; border-radius:7px;
    background:linear-gradient(#eef2f3,#8b989d); border:1px solid #6e7a7e;
    box-shadow:0 3px 4px rgba(40,55,45,.35); }
  /* ---------- prancheta do turno ---------- */
  .prancheta { width:400px; max-width:96vw; background:#f7efdc; border:2px solid #a68d5f;
    border-radius:6px; padding:34px 22px 20px; position:relative;
    box-shadow:0 14px 26px rgba(70,55,25,.3);
    background-image:repeating-linear-gradient(transparent 0 27px,#e2d3ac 27px 28px); }
  .prancheta::before { content:""; position:absolute; top:-14px; left:50%; transform:translateX(-50%);
    width:110px; height:30px; background:#8a7a63; border:2px solid #5d4f38; border-radius:8px; }
  .prancheta h2 { margin:0 0 8px; font-size:20px; text-align:center; }
  .placar { font-family:'Courier New',monospace; font-size:15.5px; line-height:28px; white-space:pre-wrap; }
  .placar .hit { color:#2e6b46; } .placar .stale { color:#b06a1b; } .placar .miss { color:#b3392e; }
  .botoes { display:flex; gap:10px; flex-wrap:wrap; margin:14px 0 4px; }
  button { font-family:Georgia,serif; font-size:15px; padding:9px 16px; cursor:pointer;
    background:#33566e; color:#fdfaf2; border:2px solid #243f52; border-radius:6px;
    box-shadow:0 3px 0 #243f52; }
  button:active { transform:translateY(2px); box-shadow:0 1px 0 #243f52; }
  button.claro { background:#fdfaf2; color:#33566e; }
  textarea { width:100%; height:118px; font-family:'Courier New',monospace; font-size:12px;
    background:rgba(255,255,255,.75); border:1px solid #a68d5f; border-radius:5px; padding:8px; }
  .detalhe { margin-top:12px; background:#f3e5c3; border:1px dashed #a68d5f; padding:10px 12px;
    font-family:'Courier New',monospace; font-size:13px; transform:rotate(-.6deg); min-height:52px; }
  .linha-tempo { max-width:1020px; margin:18px auto 6px; padding:0 14px; }
  .linha-tempo h3 { margin:0 0 6px; }
  .linha-tempo ol { font-family:'Courier New',monospace; font-size:13.5px; line-height:1.65;
    background:rgba(253,250,242,.88); border:1px solid #b9cfbc; border-radius:8px; padding:14px 14px 14px 44px; }
  footer { text-align:center; padding:14px 10px 30px; color:#4c5b4e; font-style:italic; }
  code { font-family:'Courier New',monospace; }
</style>
</head>
<body>
<header>
  <h1>ARA 783 · Cache de Consultas</h1>
  <p>a geladeira do restaurante — reaproveitar sem dado velho: pote etiquetado, validade respeitada</p>
</header>
<div class="cozinha">
  <section class="geladeira" aria-label="Geladeira com os potes do cache">
    <div class="topo"><span class="marca">ARA·783 INOX</span><span class="visor" id="visor">3,0°C · hit rate —</span></div>
    <div class="interior">
      <div class="lampada"></div>
      <div class="termometro"><span>3°C</span><i></i></div>
      <div id="prateleiras"><p class="vazio">geladeira vazia — rode o turno na prancheta ao lado</p></div>
    </div>
    <div class="portas"><div class="puxador"></div><div class="puxador"></div></div>
  </section>
  <section class="prancheta" aria-label="Prancheta do turno">
    <h2>Prancheta do turno</h2>
    <div class="placar" id="placar">nenhum turno rodado ainda.
TTL = validade do pote · stale = serviu
vencendo e revalidou · escrita numa
tabela joga fora os potes dela.</div>
    <div class="botoes">
      <button id="btn-demo">Rodar turno da demo</button>
      <button id="btn-simular" class="claro">Simular carga abaixo</button>
    </div>
    <label for="carga">Carga de trabalho (JSON):</label>
    <textarea id="carga">__CARGA_DEMO__</textarea>
    <div class="detalhe" id="detalhe">clique num pote da geladeira para ler a etiqueta inteira.</div>
  </section>
</div>
<section class="linha-tempo">
  <h3>Diário do turno</h3>
  <ol id="diario"><li>—</li></ol>
</section>
<footer>100% local em <code>127.0.0.1:7830</code> · API: <code>GET /api/health</code> · <code>GET /api/demo</code> · <code>POST /api/simular</code></footer>
<script>
var cores = ['#d97b29','#5b8a72','#b3392e','#c9a227','#3d7ea6','#7a5c8a'];
function pct(v){ return (v*100).toFixed(1).replace('.', ',') + '%'; }
function mostrar(r){
  document.getElementById('visor').textContent = '3,0°C · hit rate ' + pct(r.hit_rate);
  document.getElementById('placar').innerHTML =
    'consultas: ' + r.consultas + ' em ' + r.fim_segundos + 's de turno\n' +
    '<span class="hit">hits frescos: ' + r.hits + '</span> · ' +
    '<span class="stale">stale: ' + r.stale + '</span> · ' +
    '<span class="miss">misses: ' + r.misses + '</span>\n' +
    'hit rate: ' + pct(r.hit_rate) + ' · invalidações: ' + r.invalidacoes + '\n' +
    'expirações: ' + r.expiracoes + ' · despejos LRU: ' + r.eviccoes_lru + '\n' +
    'custo sem cache: ' + r.custo_sem_cache_ms + ' ms\n' +
    'custo com cache: ' + r.custo_com_cache_ms + ' ms\n' +
    'economia estimada: ' + r.economia_ms + ' ms (' +
      r.economia_pct.toFixed(1).replace('.', ',') + '%)';
  var prat = document.getElementById('prateleiras');
  prat.innerHTML = '';
  if (!r.entradas.length) {
    prat.innerHTML = '<p class="vazio">nenhum pote sobrou no fim do turno</p>';
  }
  for (var i = 0; i < r.entradas.length; i += 2) {
    var prateleira = document.createElement('div');
    prateleira.className = 'prateleira';
    for (var j = i; j < Math.min(i + 2, r.entradas.length); j++) {
      (function(e, idx){
        var pote = document.createElement('div');
        pote.className = 'pote ' + e.estado;
        var validade = e.estado === 'fresco' ? 'válido · idade ' + e.idade_segundos + 's/' + e.ttl_segundos + 's'
          : e.estado === 'vencendo' ? 'VENCENDO · idade ' + e.idade_segundos + 's'
          : 'VENCIDO · idade ' + e.idade_segundos + 's';
        pote.innerHTML = '<div class="tampa" style="background:' + cores[idx % cores.length] + '"></div>' +
          '<div class="conteudo" style="background:' + cores[idx % cores.length] + '"></div>' +
          '<div class="etiqueta"><b>' + e.tabelas.join('+') + '</b>' +
          (e.params ? ' [' + e.params + ']' : '') +
          '<br><span class="val">' + validade + '</span> · ' + e.acessos + ' acesso(s)</div>' +
          (e.estado === 'vencido' ? '<div class="selo">!</div>' : '');
        pote.onclick = function(){
          var sel = document.querySelectorAll('.pote.selecionado');
          for (var k = 0; k < sel.length; k++) sel[k].classList.remove('selecionado');
          pote.classList.add('selecionado');
          document.getElementById('detalhe').textContent =
            'etiqueta: ' + e.sql + (e.params ? '  ::  params [' + e.params + ']' : '') +
            ' · depende de ' + e.tabelas.join(', ') +
            ' · idade ' + e.idade_segundos + 's · validade (TTL) ' + e.ttl_segundos + 's' +
            ' · estado: ' + e.estado + ' · refazer custaria ' + e.custo_ms + ' ms';
        };
        prateleira.appendChild(pote);
      })(r.entradas[j], j);
    }
    prat.appendChild(prateleira);
  }
  var diario = document.getElementById('diario');
  diario.innerHTML = '';
  r.registros.forEach(function(reg){
    var li = document.createElement('li');
    li.textContent = 't=' + reg.t + 's  ' + reg.descricao;
    diario.appendChild(li);
  });
}
function erro(msg){
  document.getElementById('placar').textContent = 'não deu: ' + msg;
}
document.getElementById('btn-demo').onclick = function(){
  fetch('/api/demo').then(function(r){ return r.json(); }).then(mostrar)
    .catch(function(e){ erro(e); });
};
document.getElementById('btn-simular').onclick = function(){
  fetch('/api/simular', {method:'POST', headers:{'Content-Type':'application/json'},
    body: document.getElementById('carga').value})
    .then(function(r){ return r.json(); })
    .then(function(r){ if (r.erro) { erro(r.erro); } else { mostrar(r); } })
    .catch(function(e){ erro(e); });
};
document.getElementById('btn-demo').click();
</script>
</body>
</html>
"##;
