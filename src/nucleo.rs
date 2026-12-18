
pub const DISCLAIMER_EN: &str = "General information and planning only — not legal advice. Rules vary by place and change over time; verify with official bodies and seek a qualified lawyer or public defender for your case.";
pub const DISCLAIMER_PT: &str = "Informação geral e planejamento apenas — não é aconselhamento jurídico. As regras variam por local e mudam com o tempo; verifique junto a órgãos oficiais e procure um advogado qualificado ou a defensoria pública para o seu caso.";
pub const DISCLAIMER_ES: &str = "Solo información general y planificación — no es asesoramiento legal. Las reglas varían según el lugar y cambian con el tiempo; verifica con organismos oficiales y busca un abogado calificado o la defensoría pública para tu caso.";
#[derive(Debug, Clone)]
pub struct Input { pub purchase_date: String, pub delivery_date: String, pub reference_date: String,
  pub price: f64, pub shipping_paid: f64, pub withdrawal_days: i64, pub defect_days: i64 }
#[derive(Debug, Clone)]
pub struct Result1579 { pub withdrawal_deadline: String, pub defect_deadline: String,
  pub days_left: i64, pub withdrawal_open: bool, pub defect_open: bool, pub refund_estimate: f64,
  pub lines: Vec<String> }
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
  let y = if m <= 2 { y - 1 } else { y };
  let era = if y >= 0 { y } else { y - 399 } / 400;
  let yoe = y - era * 400;
  let mp = (m + 9) % 12;
  let doy = (153 * mp + 2) / 5 + d - 1;
  let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
  era * 146097 + doe - 719468
}
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
  let z = z + 719468;
  let era = if z >= 0 { z } else { z - 146096 } / 146097;
  let doe = z - era * 146097;
  let yoe = (doe - doe / 1000 + doe / 36524 - doe / 146096) / 365;
  let y = yoe + era * 400;
  let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
  let mp = (5 * doy + 2) / 153;
  let d = doy - (153 * mp + 2) / 5 + 1;
  let m = if mp < 10 { mp + 3 } else { mp - 9 };
  (if m <= 2 { y + 1 } else { y }, m, d)
}
pub fn parse_date(s: &str) -> Result<i64, String> {
  let p: Vec<&str> = s.split('-').collect();
  if p.len() != 3 { return Err(format!("date must be YYYY-MM-DD: {s}")); }
  let y: i64 = p[0].parse().map_err(|_| "bad year")?;
  let m: i64 = p[1].parse().map_err(|_| "bad month")?;
  let d: i64 = p[2].parse().map_err(|_| "bad day")?;
  if !(1..=12).contains(&m) || !(1..=31).contains(&d) { return Err("date out of range".into()); }
  Ok(days_from_civil(y, m, d))
}
pub fn fmt_date(days: i64) -> String { let (y, m, d) = civil_from_days(days); format!("{y:04}-{m:02}-{d:02}") }
fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }
pub fn analyze(input: &Input) -> Result<Result1579, String> {
  if input.price < 0.0 || input.shipping_paid < 0.0 || input.withdrawal_days < 0 || input.defect_days < 0 {
    return Err("price, shipping and day windows must be non-negative".into());
  }
  let _purchase = parse_date(&input.purchase_date)?;
  let delivery = parse_date(&input.delivery_date)?;
  let reference = parse_date(&input.reference_date)?;
  let w_deadline = delivery + input.withdrawal_days;
  let d_deadline = delivery + input.defect_days;
  let days_left = w_deadline - reference;
  let withdrawal_open = days_left >= 0;
  let refund = if withdrawal_open { r2(input.price + input.shipping_paid) } else { 0.0 };
  let lines = vec![
    format!("withdrawal deadline {} ({}, {} days left) · defect deadline {}",
      fmt_date(w_deadline), if withdrawal_open { "open" } else { "closed" }, days_left, fmt_date(d_deadline)),
    format!("refund estimate {:.2} (price {:.2} + shipping {:.2})", refund, input.price, input.shipping_paid)];
  Ok(Result1579 { withdrawal_deadline: fmt_date(w_deadline), defect_deadline: fmt_date(d_deadline),
    days_left, withdrawal_open, defect_open: reference <= d_deadline, refund_estimate: refund, lines })
}
pub fn demo_input() -> Input { Input { purchase_date: "2026-12-10".into(), delivery_date: "2026-12-14".into(),
  reference_date: "2026-12-18".into(), price: 349.9, shipping_paid: 19.9, withdrawal_days: 7, defect_days: 90 } }
impl Result1579 {
  pub fn metrics(&self, input: &Input) -> Vec<(&'static str, f64)> {
    vec![("days left", self.days_left as f64), ("refund estimate", self.refund_estimate),
         ("withdrawal days", input.withdrawal_days as f64), ("defect days", input.defect_days as f64)]
  }
  pub fn to_json(&self, input: &Input) -> String {
    let metrics: Vec<String> = self.metrics(input).iter()
      .map(|(l, v)| format!("{{\"label\":\"{l}\",\"value\":{v}}}")).collect();
    let lines: Vec<String> = self.lines.iter().map(|l| format!("\"{}\"", l.replace('"', "'"))).collect();
    format!("{{\"agent\":\"ara1579\",\"withdrawalDeadline\":\"{}\",\"defectDeadline\":\"{}\",\"daysLeft\":{},\"withdrawalOpen\":{},\"defectOpen\":{},\"refundEstimate\":{:.2},\"metrics\":[{}],\"lines\":[{}],\"disclaimer\":\"{}\"}}",
      self.withdrawal_deadline, self.defect_deadline, self.days_left, self.withdrawal_open, self.defect_open,
      self.refund_estimate, metrics.join(","), lines.join(","), DISCLAIMER_EN)
  }
}
pub fn chart_svg(result: &Result1579, input: &Input) -> String {
  let metrics = result.metrics(input);
  let max = metrics.iter().map(|(_, v)| *v).fold(1.0f64, f64::max);
  let mut bars = String::new();
  for (i, (label, value)) in metrics.iter().enumerate() {
    let y = 80 + i * 64; let w = value.max(0.0) / max * 430.0;
    bars += &format!("<text x=\"28\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#b9c4d6\">{label}</text><rect x=\"190\" y=\"{y}\" width=\"{w:.1}\" height=\"30\" rx=\"8\" fill=\"#34d399\"/><text x=\"{:.1}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#fff\">{value}</text>", y + 20, 200.0 + w, y + 20);
  }
  format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 360\"><rect width=\"720\" height=\"360\" fill=\"#0b0f17\"/><text x=\"28\" y=\"42\" font-family=\"sans-serif\" font-size=\"24\" fill=\"#fff\">ARA 1579 — E-commerce Rights Checker</text>{bars}</svg>\n")
}
