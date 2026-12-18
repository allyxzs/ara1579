
use ara1579::nucleo::{analyze, chart_svg, demo_input, DISCLAIMER_EN, DISCLAIMER_ES, DISCLAIMER_PT};
use ara1579::web::{parse_input, serve};
use std::process::exit;
fn main() {
  let raw: Vec<String> = std::env::args().skip(1).collect();
  let mut lang = "en".to_string(); let mut args: Vec<String> = Vec::new(); let mut i = 0;
  while i < raw.len() {
    if raw[i] == "--lang" && i + 1 < raw.len() { lang = raw[i + 1].clone(); i += 2; }
    else { args.push(raw[i].clone()); i += 1; }
  }
  let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
  let run = |input: &ara1579::Input| analyze(input);
  match cmd {
    "--version" | "version" => println!("ara1579 1.0.0"),
    "demo" => {
      let input = demo_input(); let r = run(&input).unwrap();
      println!("ARA 1579 — E-commerce Rights Checker (demo, 2026-12-18)");
      for l in &r.lines { println!("{l}"); }
      println!("{}", match lang.as_str() { "pt" => DISCLAIMER_PT, "es" => DISCLAIMER_ES, _ => DISCLAIMER_EN });
    }
    "check" => {
      let path = args.get(1).unwrap_or_else(|| { eprintln!("usage: ara1579 check exemplo/order.json"); exit(1) });
      let body = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("error: {e}"); exit(1) });
      match parse_input(&body).and_then(|input| analyze(&input).map(|r| r.to_json(&input))) {
        Ok(j) => println!("{j}"), Err(e) => { eprintln!("error: {e}"); exit(1); } }
    }
    "grafico" => {
      let input = demo_input(); let svg = chart_svg(&analyze(&input).unwrap(), &input);
      if let Some(path) = args.get(1) { std::fs::write(path, svg).unwrap(); } else { print!("{svg}"); }
    }
    "serve" => { if let Err(e) = serve() { eprintln!("error: {e}"); exit(1); } }
    other => { eprintln!("error: unknown command {other} (demo, check, grafico, serve, --version)"); exit(1); }
  }
}
