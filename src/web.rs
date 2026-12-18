
use crate::nucleo::{analyze, demo_input, Input};
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1579 — E-commerce Rights Checker</title><style>
:root{--acc:#34d399}*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 15% -10%,color-mix(in srgb,var(--acc) 35%,transparent),transparent),#0b0f17;color:#eef2f8}
.wrap{max-width:1120px;margin:auto;padding:26px 18px 44px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{margin:0;font-size:clamp(26px,4vw,42px)}.sub{color:#b9c4d6;max-width:640px}.pills{display:flex;gap:6px;flex-wrap:wrap;align-items:center}
.pills button{border:1px solid var(--acc);background:transparent;color:#fff;border-radius:999px;padding:7px 15px;cursor:pointer;font-weight:700}
.pills button.on{background:var(--acc);color:#0b0f17}.layout{display:grid;gap:18px;margin-top:20px}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);border-radius:22px;padding:20px;backdrop-filter:blur(10px);min-width:0}
.hero-txt b{font-size:24px;display:block}.hero-txt small{color:#b9c4d6}
textarea{width:100%;min-height:230px;background:#0d1320;color:#d9f7ff;border:1px solid rgba(255,255,255,.2);border-radius:14px;padding:12px;font-family:ui-monospace,monospace}
.row{display:flex;gap:10px;flex-wrap:wrap;margin-top:12px}.row button{border:0;border-radius:999px;padding:11px 20px;font-weight:800;cursor:pointer;background:var(--acc);color:#0b0f17}
.row button.ghost{background:transparent;color:#fff;border:1px solid var(--acc)}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px}.metric{background:rgba(0,0,0,.28);border-radius:16px;padding:14px}
.metric b{font-size:32px;color:var(--acc);display:block;overflow-wrap:anywhere}.metric span{color:#b9c4d6;font-size:13px}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#0d1320;border-radius:14px;padding:14px;max-height:420px;overflow:auto}
.warn{border-left:4px solid var(--acc);color:#dbe4f2}.foot{color:#8fa0b8;font-size:13px;margin-top:16px}
.layout{grid-template-columns:1.15fr .85fr}.ret{display:flex;gap:18px;align-items:center}.loop{font-size:96px;line-height:1;color:var(--acc);border:4px solid var(--acc);border-radius:50%;width:150px;height:150px;display:grid;place-items:center;flex:none}
@media(max-width:760px){.layout{grid-template-columns:1fr}.loop{width:104px;height:104px;font-size:64px}}
</style></head><body><div class="wrap">
<header><div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<div class="pills"><span data-i18n="langLabel"></span><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div></header>
<div class="layout"><section class="card"><div class="hero ret"><div class="loop">↩</div><div class="hero-txt"><b data-i18n="hero"></b><small data-i18n="heroNote"></small></div></div></section>
<section class="card"><label data-i18n="input"></label><textarea id="inp">{
 &quot;purchaseDate&quot;: &quot;2026-12-10&quot;,
 &quot;deliveryDate&quot;: &quot;2026-12-14&quot;,
 &quot;referenceDate&quot;: &quot;2026-12-18&quot;,
 &quot;price&quot;: 349.9,
 &quot;shippingPaid&quot;: 19.9,
 &quot;withdrawalDays&quot;: 7,
 &quot;defectDays&quot;: 90
}</textarea>
<div class="row"><button id="run" data-i18n="run"></button><button id="demo" class="ghost" data-i18n="demo"></button></div></section></div>
<section class="card" style="margin-top:18px"><h2 data-i18n="metrics"></h2><div class="metrics" id="metrics"></div>
<h2 data-i18n="result"></h2><p id="hint" data-i18n="resultHint"></p><pre id="out"></pre></section>
<section class="card warn" style="margin-top:18px" data-i18n="disclaimer"></section>
<p class="foot" data-i18n="privacy"></p></div>
<script>
const I18N={"en": {"title": "ARA 1579 — E-commerce Rights Checker", "subtitle": "The return arrow has a deadline — count it before it closes.", "hero": "Cart return arrow", "heroNote": "Withdrawal window, defect window, refund estimate", "disclaimer": "General information and planning only — not legal advice. Rules vary by place and change over time; verify with official bodies and seek a qualified lawyer or public defender for your case.", "input": "Your data (JSON)", "run": "Run analysis", "demo": "Load demo", "result": "Result", "resultHint": "Run the analysis to see the result here.", "metrics": "Key numbers", "privacy": "Local only · 127.0.0.1 · no external network", "langLabel": "Language"}, "pt": {"title": "ARA 1579 — E-commerce Rights Checker", "subtitle": "A seta de devolução tem prazo — conte antes que ele feche.", "hero": "Seta de devolução do carrinho", "heroNote": "Janela de arrependimento, janela de defeito, reembolso estimado", "disclaimer": "Informação geral e planejamento apenas — não é aconselhamento jurídico. As regras variam por local e mudam com o tempo; verifique junto a órgãos oficiais e procure um advogado qualificado ou a defensoria pública para o seu caso.", "input": "Seus dados (JSON)", "run": "Executar análise", "demo": "Carregar demonstração", "result": "Resultado", "resultHint": "Execute a análise para ver o resultado aqui.", "metrics": "Números principais", "privacy": "Somente local · 127.0.0.1 · sem rede externa", "langLabel": "Idioma"}, "es": {"title": "ARA 1579 — E-commerce Rights Checker", "subtitle": "La flecha de devolución tiene plazo — cuéntalo antes de que cierre.", "hero": "Flecha de devolución del carrito", "heroNote": "Ventana de desistimiento, ventana de defecto, reembolso estimado", "disclaimer": "Solo información general y planificación — no es asesoramiento legal. Las reglas varían según el lugar y cambian con el tiempo; verifica con organismos oficiales y busca un abogado calificado o la defensoría pública para tu caso.", "input": "Tus datos (JSON)", "run": "Ejecutar análisis", "demo": "Cargar demostración", "result": "Resultado", "resultHint": "Ejecuta el análisis para ver el resultado aquí.", "metrics": "Números clave", "privacy": "Solo local · 127.0.0.1 · sin red externa", "langLabel": "Idioma"}};const DEMO={"purchaseDate": "2026-12-10", "deliveryDate": "2026-12-14", "referenceDate": "2026-12-18", "price": 349.9, "shippingPaid": 19.9, "withdrawalDays": 7, "defectDays": 90};
let lang=localStorage.getItem("ara1579-lang")||"en";if(!I18N[lang])lang="en";
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
document.querySelectorAll("[data-i18n]").forEach(e=>{e.textContent=I18N[lang][e.dataset.i18n]||e.textContent});
document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1579-lang",lang);apply();});
async function run(){let body;try{body=JSON.parse(document.getElementById("inp").value)}catch(e){document.getElementById("out").textContent=String(e);return}
const r=await fetch("/api/check",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
const j=await r.json();document.getElementById("hint").textContent="";
document.getElementById("out").textContent=(j.lines?j.lines.join("\n")+"\n\n":"")+JSON.stringify(j,null,1);
document.getElementById("metrics").innerHTML=(j.metrics||[]).map(m=>'<div class="metric"><b>'+m.value+'</b><span>'+m.label+'</span></div>').join("");}
document.getElementById("run").onclick=run;
document.getElementById("demo").onclick=()=>{document.getElementById("inp").value=JSON.stringify(DEMO,null,1);run();};
apply();run();
</script></body></html>
"##;
fn json_str(body: &str, key: &str) -> Option<String> {
  let pat = format!("\"{key}\"");
  let i = body.find(&pat)? + pat.len();
  let rest = body[i..].trim_start().strip_prefix(':')?.trim_start();
  let rest = rest.strip_prefix('"')?;
  Some(rest[..rest.find('"')?].to_string())
}
fn json_num(body: &str, key: &str) -> Option<f64> {
  let pat = format!("\"{key}\"");
  let i = body.find(&pat)? + pat.len();
  let rest = body[i..].trim_start().strip_prefix(':')?.trim_start();
  let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(rest.len());
  rest[..end].parse().ok()
}
pub fn parse_input(body: &str) -> Result<Input, String> {
  Ok(Input {
    purchase_date: json_str(body, "purchaseDate").ok_or("purchaseDate is required")?,
    delivery_date: json_str(body, "deliveryDate").ok_or("deliveryDate is required")?,
    reference_date: json_str(body, "referenceDate").unwrap_or_else(|| "2026-12-18".into()),
    price: json_num(body, "price").ok_or("price is required")?,
    shipping_paid: json_num(body, "shippingPaid").unwrap_or(0.0),
    withdrawal_days: json_num(body, "withdrawalDays").unwrap_or(7.0) as i64,
    defect_days: json_num(body, "defectDays").unwrap_or(90.0) as i64 })
}
pub fn route(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
  match (method, path) {
    ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
    ("GET", "/api/health") => (200, "application/json", "{\"ok\":true,\"agente\":\"ara1579\",\"porta\":15790}".into()),
    ("GET", "/api/demo") => { let i = demo_input(); (200, "application/json", analyze(&i).unwrap().to_json(&i)) }
    ("POST", "/api/check") => match parse_input(body).and_then(|i| analyze(&i).map(|r| r.to_json(&i))) {
      Ok(j) => (200, "application/json", j),
      Err(e) => (400, "application/json", format!("{{\"error\":\"{e}\"}}")) },
    _ => (404, "application/json", "{\"error\":\"not found\"}".into()),
  }
}
pub fn serve() -> std::io::Result<()> {
  let listener = TcpListener::bind("127.0.0.1:15790")?;
  println!("http://127.0.0.1:15790");
  for stream in listener.incoming() {
    let mut s = stream?;
    let mut buf = [0u8; 16384];
    let n = s.read(&mut buf)?;
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut parts = req.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_string();
    let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
    let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (code, ctype, payload) = route(&method, &path, &body);
    let resp = format!("HTTP/1.1 {code} OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}", payload.len());
    s.write_all(resp.as_bytes())?;
  }
  Ok(())
}
