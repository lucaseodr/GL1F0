//! Translate the three catalogs at build time. No hashing, file I/O or
//! runtime interpolation for ordinary labels in the Windows message loop.
use std::{collections::BTreeMap, fmt::Write, fs, path::PathBuf};

fn read(locale: &str) -> BTreeMap<String, String> {
    let path = format!("locales/{locale}.txt");
    println!("cargo:rerun-if-changed={path}");
    let mut messages = BTreeMap::new();
    for line in fs::read_to_string(&path).unwrap().lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once(" = ").expect("Expected key = translation");
        assert!(!value.trim().is_empty(), "{path}: empty {key}");
        let previous = messages.insert(key.to_owned(), value.replace("\\0", "\0"));
        assert!(previous.is_none(), "{path}: duplicate {key}");
    }
    messages
}

pub fn generate() {
    let pt = read("pt-BR");
    let en = read("en");
    let es = read("es");
    for catalog in [&en, &es] {
        assert_eq!(
            pt.keys().collect::<Vec<_>>(),
            catalog.keys().collect::<Vec<_>>(),
            "Missing or unknown translations"
        );
    }
    let mut out = String::new();
    for (key, original) in &pt {
        let strings = [original, &en[key], &es[key]];
        let count = original.matches("{}").count();
        for s in strings {
            assert_eq!(
                s.matches("{}").count(),
                count,
                "{key}: inconsistent placeholders"
            );
            assert_eq!(
                s.split_once('\0').map(|x| x.1),
                original.split_once('\0').map(|x| x.1),
                "{key}: file filter changed"
            );
        }
        if count == 0 {
            writeln!(
                out,
                "#[inline] pub fn {key}() -> &'static str {{ {strings:?}[super::index()] }}"
            )
            .unwrap();
        } else {
            let args = (0..count).map(|i| format!("a{i}")).collect::<Vec<_>>();
            let params = args
                .iter()
                .map(|a| format!("{a}:impl std::fmt::Display"))
                .collect::<Vec<_>>()
                .join(",");
            writeln!(
                out,
                "pub fn {key}({params}) -> String {{ match super::index() {{"
            )
            .unwrap();
            for (i, s) in strings.iter().enumerate() {
                writeln!(out, "{i} => format!({s:?}, {}),", args.join(",")).unwrap();
            }
            out.push_str("_ => unreachable!(), } }\n");
        }
    }
    fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("messages.rs"),
        out,
    )
    .unwrap();
}
