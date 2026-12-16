<p align="center"><img src="assets/demo.gif" alt="ARA 783 em ação: a geladeira enche de potes etiquetados e a prancheta fecha o turno" width="820"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 783: geladeira com potes etiquetados" width="150"></p>

# ARA 783 · Cache de Consultas

**Reaproveitar sem dado velho — pote etiquetado, validade respeitada.**

Simulador local de cache de consultas em Rust (só biblioteca padrão, zero
crates externas). Cada resultado guardado é um pote na geladeira industrial
de um restaurante: etiqueta com as tabelas de que depende, validade (TTL) na
fita crepe, selo vermelho quando vence. Você alimenta uma carga de trabalho
— consultas e escritas ao longo do tempo — e ele mostra, evento a evento,
o que foi servido do pote, o que venceu, o que a escrita jogou fora e quanto
tempo o cache economizou.

## O que ele faz

- **Chave por SQL normalizado + parâmetros** — `SELECT  nome,preco FROM
  cardapio WHERE ativo=?;` e a versão espaçada/maiúscula caem no mesmo pote;
  parâmetro diferente, pote diferente.
- **Dependências por tabela** — extraídas de `FROM`, `JOIN`, `INTO` e
  `UPDATE`; uma escrita em `clientes` invalida também a consulta com join
  em `pedidos + clientes`, e só ela.
- **TTL + janela stale** — dentro da validade é hit; vencido mas dentro da
  janela stale, serve o velho e revalida na hora
  (stale-while-revalidate); além da janela, expira e refaz no banco.
- **Despejo LRU por capacidade** — geladeira cheia, sai o pote menos usado
  recentemente.
- **Placar do turno** — hits, stale, misses, hit rate, invalidações,
  expirações, despejos e economia estimada em ms (hit custa 1 ms, stale
  2 ms, miss custa o `custo_ms` da consulta).
- **Relógio lógico determinístico** — o tempo vem dos eventos da carga, não
  da máquina: mesma carga, mesmo resultado, byte a byte.

## A demo (saída real)

`./bin/ara783 demo` roda o turno embutido de `exemplo/carga.json` — um
restaurante com geladeira para 4 potes, TTL de 60s e janela stale de 30s:

```text
ARA 783 · Cache de Consultas — turno de demonstração
Carga: exemplo/carga.json (embutida) · geladeira para 4 pote(s) · TTL 60s · janela stale 30s · turno de 200s

  t=  0s  MISS cardapio [1] (sem pote, foi ao banco e guardou)
  t=  5s  HIT  cardapio [1] (idade 5s, servido do pote)
  t= 10s  MISS pedidos [7] (sem pote, foi ao banco e guardou)
  t= 15s  HIT  cardapio [1] (idade 15s, servido do pote)
  t= 20s  escrita em pedidos → 1 pote(s) invalidado(s)
  t= 25s  MISS pedidos [7] (sem pote, foi ao banco e guardou)
  t= 30s  MISS estoque [5] (sem pote, foi ao banco e guardou)
  t= 40s  MISS clientes [1] (sem pote, foi ao banco e guardou)
  t= 50s  MISS pedidos+clientes (sem pote, foi ao banco e guardou) · despejou 1 pote(s) LRU (geladeira cheia)
  t= 55s  MISS cardapio [1] (sem pote, foi ao banco e guardou) · despejou 1 pote(s) LRU (geladeira cheia)
  t= 95s  escrita em clientes → 2 pote(s) invalidado(s)
  t=100s  MISS clientes [1] (sem pote, foi ao banco e guardou)
  t=105s  STALE estoque [5] (idade 75s > TTL 60s: serviu o velho e revalidou)
  t=110s  HIT  cardapio [1] (idade 55s, servido do pote)
  t=130s  MISS pedidos [7] (sem pote, foi ao banco e guardou)
  t=200s  MISS estoque [5] (pote vencido além da janela stale, refez no banco)

Placar do turno: 14 consultas · 3 hits · 1 stale · 10 misses
Hit rate (fresco + stale): 28,6% · invalidações por escrita: 3 · expirações: 1 · despejos LRU: 2
Custo sem cache: 677 ms · com cache: 476 ms · economia estimada: 201 ms (29,7%)

Potes na geladeira no fim do turno (4):
  [VENCENDO] select count(*) from pedidos where mesa=? [7] · tabelas pedidos · idade 70s de 60s de validade · 1 acesso(s)
  [FRESCO] select item,qtd from estoque where qtd < ? [5] · tabelas estoque · idade 0s de 60s de validade · 3 acesso(s)
  [VENCIDO] select nome from clientes where vip=? [1] · tabelas clientes · idade 100s de 60s de validade · 1 acesso(s)
  [VENCIDO] select nome,preco from cardapio where ativo=? [1] · tabelas cardapio · idade 145s de 60s de validade · 2 acesso(s)
```

Repare no enredo: a escrita em `pedidos` (t=20s) joga o pote fora; a
geladeira lota e despeja por LRU (t=50s e t=55s); a escrita em `clientes`
(t=95s) invalida dois potes de uma vez, incluindo o do join; o `estoque`
é servido stale aos 75s de idade e revalidado; no fim, dois potes estão
vencidos com selo vermelho.

## A geladeira

<p align="center"><img src="assets/print.png" alt="Geladeira industrial com potes etiquetados, termômetro e prancheta do turno" width="820"></p>

A página web é a própria geladeira: portas de inox com puxadores, interior
iluminado, prateleiras de grade, termômetro pendurado, visor digital com o
hit rate e a prancheta do turno ao lado. Clique num pote para ler a etiqueta
inteira (SQL normalizado, parâmetros, tabelas, idade, validade); cole outra
carga JSON na prancheta e simule sem sair da página.

<p align="center"><img src="assets/grafico.svg" alt="Gráfico gerado pelo próprio código: potes finais e placar na porta da geladeira" width="820"></p>

O `assets/grafico.svg` acima é gerado pelo próprio programa
(`./bin/ara783 grafico`), de forma determinística — o `make check` confere
byte a byte.

## Como rodar

Requer Rust (cargo) no PATH. Nenhuma crate é baixada.

```sh
make demo        # turno de demonstração embutido
make simular     # simula exemplo/carga.json
make serve       # geladeira interativa em http://127.0.0.1:7830/
make test        # testes
make check       # testes + gráfico byte a byte + demo + simulação JSON
```

Ou direto pelo lançador:

```sh
./bin/ara783 demo
./bin/ara783 simular exemplo/carga.json
./bin/ara783 simular minha-carga.json --json
./bin/ara783 grafico assets/grafico.svg
./bin/ara783 serve          # http://127.0.0.1:7830/
./bin/ara783 --version
```

### Formato da carga

```json
{"capacidade": 4, "ttl_segundos": 60, "stale_segundos": 30,
 "eventos": [
   {"t": 0,  "tipo": "consulta", "sql": "SELECT nome FROM cardapio WHERE ativo = ?",
     "params": ["1"], "custo_ms": 48},
   {"t": 20, "tipo": "escrita", "tabela": "cardapio"}]}
```

`capacidade`, `ttl_segundos` e `stale_segundos` são opcionais (padrões 128,
60 e 30). Numa escrita, a tabela pode vir do campo `tabela` ou ser tirada do
`sql` (`UPDATE`/`INSERT INTO`). `custo_ms` padrão: 40.

## API JSON (só 127.0.0.1:7830)

| Rota | O que faz |
| --- | --- |
| `GET /` | a geladeira interativa |
| `GET /api/health` | `{"ok":true,"agente":"ara783","porta":7830}` |
| `GET /api/demo` | resultado do turno de demonstração em JSON |
| `POST /api/simular` | corpo = carga JSON; devolve placar, diário e potes finais |

```sh
curl http://127.0.0.1:7830/api/health
curl -X POST --data-binary @exemplo/carga.json http://127.0.0.1:7830/api/simular
```

## Testes

16 testes de integração (`tests/integracao.rs`) cobrindo normalização de
SQL, chave por parâmetros, extração de tabelas, hit/stale/expiração,
invalidação por tabela (incluindo join), despejo LRU, capacidade zero,
placar exato da demo, determinismo da demo e do gráfico, parser JSON,
erros de carga e o roteador web (health, demo, POST, página, 404/405).

```sh
make test
```

## Privacidade

100% local e privado: o servidor escuta apenas em `127.0.0.1:7830`, sem
rede externa, sem CDN, sem contas, sem telemetria. Suas consultas e cargas
nunca saem da sua máquina. É um simulador para estudar política de cache —
não conecta em banco nenhum.

## Estrutura

```text
src/nucleo.rs    cache: chave, tabelas, TTL/stale, invalidação, LRU, simulação
src/json.rs      parser e serializador JSON próprios (só stdlib)
src/exemplo.rs   carga de demonstração embutida
src/grafico.rs   grafico.svg gerado pelo código
src/web.rs       servidor 127.0.0.1:7830 + a geladeira (HTML/CSS/JS inline)
src/main.rs      CLI demo/simular/grafico/serve
exemplo/carga.json   turno de exemplo do restaurante
tools/make_assets.py print.png e demo.gif (PIL)
tests/integracao.rs  testes de integração
```

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
