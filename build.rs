// SPDX-License-Identifier: BSD-3-Clause
use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=po");
    println!("cargo:rerun-if-changed=ru.medusium.lawn.Calculator.desktop");
    let mut desktop = fs::read_to_string("ru.medusium.lawn.Calculator.desktop").unwrap();
    let mut out = String::from("pub static CATALOG: &[(&str, &[(&str,&str)])] = &[\n");
    let mut files = fs::read_dir("po")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s == "po"))
        .collect::<Vec<_>>();
    files.sort();
    for p in files {
        let locale = p.file_stem().unwrap().to_str().unwrap();
        out.push_str(&format!("({locale:?}, &[\n"));
        let file = fs::read_to_string(&p).unwrap();
        // Current catalogs have one quoted UTF-8 string per non-header entry.
        // Reject a future multiline/escaped translation rather than silently corrupting it.
        let mut id = "";
        for line in file.lines() {
            if let Some(s) = line
                .strip_prefix("msgid \"")
                .and_then(|s| s.strip_suffix('"'))
            {
                id = s;
            }
            if let Some(s) = line
                .strip_prefix("msgstr \"")
                .and_then(|s| s.strip_suffix('"'))
            {
                if !id.is_empty() && !s.is_empty() {
                    assert!(
                        !s.contains('\\') && !id.contains('\\'),
                        "escaped PO entry in {}",
                        p.display()
                    );
                    out.push_str(&format!("({id:?}, {s:?}),\n"));
                    let key = match id {
                        "Calculator" => Some("Name"),
                        "Perform calculations" => Some("Comment"),
                        "Math;Arithmetic;" => Some("Keywords"),
                        _ => None,
                    };
                    if let Some(key) = key {
                        desktop.push_str(&format!("{key}[{locale}]={s}\n"));
                    }
                }
            } else if !id.is_empty() && line.starts_with('"') {
                panic!("multiline PO entry in {}", p.display());
            }
        }
        out.push_str("]),\n");
    }
    out.push_str("];");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("ru.medusium.lawn.Calculator.desktop"),
        desktop,
    )
    .unwrap();
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalog.rs"),
        out,
    )
    .unwrap();
}
