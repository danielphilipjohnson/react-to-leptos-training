// Behaviour runner template (v1, native SSR).
//
// behaviour_v1.py generates src/main.rs from this template per pair,
// substituting the two placeholders below (render functions and their calls).
// src/pair.rs   = the lib.rs under test (golden or model output)
// src/spec.json = the pair's structured behaviour spec
//
// Step protocol (stdout, tab-separated):
//   RENDER <name> <html>
//   RESULT <render_idx> <step_idx> <pass|fail|deferred> <action> <value> <note>
//   DETAIL <render_idx> <step_idx> visible_text=<debug>
//   SUMMARY pass=<n> fail=<n> deferred=<n>
//
// exec=ssr steps run against the initial server-rendered HTML.
// exec=browser steps (click/type/...) are reported as deferred; they are
// executed by the v2 wasm suite in CI, not here.

use leptos::prelude::*;

mod pair {
    include!("pair.rs");
}

{{RENDER_FNS}}

fn visible_text(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn main() {
    let spec: serde_json::Value =
        serde_json::from_str(include_str!("spec.json")).expect("valid spec.json");
    let renders = spec["renders"].as_array().expect("renders array");
    let htmls: Vec<String> = vec![{{RENDER_CALLS}}];

    let mut n_pass = 0u32;
    let mut n_fail = 0u32;
    let mut n_deferred = 0u32;

    for (ri, render) in renders.iter().enumerate() {
        let name = render["name"].as_str().unwrap_or("default");
        let html = &htmls[ri];
        let text = visible_text(html);
        println!("RENDER\t{}\t{}", name, html);
        for (si, step) in render["steps"].as_array().expect("steps array").iter().enumerate() {
            let exec = step["exec"].as_str().unwrap_or("ssr");
            let action = step["action"].as_str().unwrap_or("");
            let value = step["value"].as_str().unwrap_or("");
            let note = step["note"].as_str().unwrap_or("");
            if exec != "ssr" {
                n_deferred += 1;
                println!("RESULT\t{}\t{}\tdeferred\t{}\t{}\t{}", ri, si, action, value, note);
                continue;
            }
            let outcome = match action {
                "text_contains" => Some(text.contains(value)),
                "text_not_contains" => Some(!text.contains(value)),
                "raw_contains" => Some(html.contains(value)),
                "raw_not_contains" => Some(!html.contains(value)),
                _ => None,
            };
            match outcome {
                Some(true) => {
                    n_pass += 1;
                    println!("RESULT\t{}\t{}\tpass\t{}\t{}\t{}", ri, si, action, value, note);
                }
                Some(false) => {
                    n_fail += 1;
                    println!("RESULT\t{}\t{}\tfail\t{}\t{}\t{}", ri, si, action, value, note);
                    println!("DETAIL\t{}\t{}\tvisible_text={:?}", ri, si, text);
                }
                None => {
                    n_deferred += 1;
                    println!("RESULT\t{}\t{}\tdeferred\t{}\t{}\t{}", ri, si, action, value, note);
                }
            }
        }
    }
    println!("SUMMARY\tpass={}\tfail={}\tdeferred={}", n_pass, n_fail, n_deferred);
}
