
//! ARA 1579 E-commerce Rights Checker — local, zero external crates.
//! General information and planning only, not legal advice.
pub mod nucleo;
pub mod web;
pub use nucleo::{analyze, chart_svg, demo_input, Input, Result1579, DISCLAIMER_EN, DISCLAIMER_ES, DISCLAIMER_PT};
