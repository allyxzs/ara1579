
use ara1579::nucleo::{analyze, chart_svg, demo_input, fmt_date, parse_date};
use ara1579::web::{route, PAGE};
use std::collections::BTreeSet;
#[test] fn demo_deadlines() { let r = analyze(&demo_input()).unwrap();
  assert_eq!(r.withdrawal_deadline, "2026-12-21"); assert_eq!(r.defect_deadline, "2027-03-14");
  assert_eq!(r.days_left, 3); assert!(r.withdrawal_open); assert_eq!(r.refund_estimate, 369.8); }
#[test] fn date_roundtrip() { for s in ["2026-12-18", "2024-02-29", "2027-03-14"] {
  assert_eq!(fmt_date(parse_date(s).unwrap()), s); } }
#[test] fn closed_window_no_refund() { let mut i = demo_input(); i.reference_date = "2027-01-05".into();
  let r = analyze(&i).unwrap(); assert!(!r.withdrawal_open); assert_eq!(r.refund_estimate, 0.0); }
#[test] fn deadline_day_still_open() { let mut i = demo_input(); i.reference_date = "2026-12-21".into();
  let r = analyze(&i).unwrap(); assert!(r.withdrawal_open); assert_eq!(r.days_left, 0); }
#[test] fn invalid_inputs() { let mut i = demo_input(); i.price = -1.0; assert!(analyze(&i).is_err());
  let mut j = demo_input(); j.delivery_date = "14/12/2026".into(); assert!(analyze(&j).is_err()); }
#[test] fn configurable_window() { let mut i = demo_input(); i.withdrawal_days = 14;
  assert_eq!(analyze(&i).unwrap().withdrawal_deadline, "2026-12-28"); }
#[test] fn chart() { let i = demo_input(); assert!(chart_svg(&analyze(&i).unwrap(), &i).contains("#34d399")); }
#[test] fn health_and_post() { let (c, _, b) = route("GET", "/api/health", ""); assert_eq!(c, 200); assert!(b.contains("ara1579"));
  let body = r#"{"purchaseDate":"2026-12-10","deliveryDate":"2026-12-14","referenceDate":"2026-12-18","price":349.9,"shippingPaid":19.9}"#;
  assert_eq!(route("POST", "/api/check", body).0, 200); assert_eq!(route("POST", "/api/check", "{}").0, 400); }
fn keys(seg: &str) -> BTreeSet<String> {
  let mut out = BTreeSet::new(); let bytes: Vec<char> = seg.chars().collect(); let mut i = 0;
  while i < bytes.len() {
    if bytes[i] == '"' { let mut j = i + 1; let mut k = String::new();
      while j < bytes.len() && bytes[j] != '"' { k.push(bytes[j]); j += 1; }
      if j + 1 < bytes.len() && bytes[j + 1] == ':' && k.chars().all(|c| c.is_alphanumeric() || c == '_') { out.insert(k); }
      i = j + 1;
    } else { i += 1; }
  } out }
#[test] fn i18n_keys_equal() {
  let en = keys(&PAGE[PAGE.find("\"en\": {").unwrap()..PAGE.find("\"pt\": {").unwrap()]);
  let pt = keys(&PAGE[PAGE.find("\"pt\": {").unwrap()..PAGE.find("\"es\": {").unwrap()]);
  let es = keys(&PAGE[PAGE.find("\"es\": {").unwrap()..PAGE.find("};const DEMO").unwrap()]);
  let (mut en, mut pt, mut es) = (en, pt, es); for s in [&mut en, &mut pt, &mut es] { s.remove("en"); s.remove("pt"); s.remove("es"); } assert_eq!(en, pt); assert_eq!(en, es);
  for s in ["data-lang", "localStorage", "ara1579-lang", "not legal advice"] { assert!(PAGE.contains(s), "{s}"); } }
#[test] fn readmes_link_each_other() {
  for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
    let s = std::fs::read_to_string(f).unwrap();
    assert!(s.contains("README.pt-BR.md") && s.contains("README.es.md") && s.contains("demo.gif"), "{f}"); } }
