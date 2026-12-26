// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Dumps the whole menu tree as JS for the README.IO page.
use cptn_trainer_menu::model::Kind;
use cptn_trainer_menu::tree;

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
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
    out
}

fn main() {
    let pages = tree::pages_with_mods();
    println!("const PAGES = [");
    for page in &pages {
        println!("  {{\"title\":\"{}\",\"items\":[", esc(page.title));
        for (i, item) in page.items.iter().enumerate() {
            let comma = if i + 1 == page.items.len() { "" } else { "," };
            let kind = match &item.kind {
                Kind::Submenu(to) => format!("{{\"t\":\"sub\",\"to\":{to}}}"),
                Kind::Toggle => "{\"t\":\"toggle\"}".to_string(),
                Kind::Number {
                    min,
                    max,
                    step,
                    decimals,
                    suffix,
                } => format!(
                    "{{\"t\":\"num\",\"min\":{min},\"max\":{max},\"step\":{step},\"dec\":{decimals},\"suf\":\"{}\"}}",
                    esc(suffix)
                ),
                Kind::Choice(opts) => {
                    let opts: Vec<String> =
                        opts.iter().map(|o| format!("\"{}\"", esc(o))).collect();
                    format!("{{\"t\":\"choice\",\"opts\":[{}]}}", opts.join(","))
                }
                Kind::Action => "{\"t\":\"action\"}".to_string(),
            };
            println!(
                "    {{\"id\":\"{}\",\"label\":\"{}\",\"help\":\"{}\",\"kind\":{}}}{}",
                esc(item.id),
                esc(item.label),
                esc(item.help),
                kind,
                comma
            );
        }
        println!("  ]}},");
    }
    println!(
        "];\nconsole.log('pages:', PAGES.length, 'items:', PAGES.reduce((a,p)=>a+p.items.length,0));"
    );
}
