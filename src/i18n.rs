// SPDX-License-Identifier: BSD-3-Clause
include!(concat!(env!("OUT_DIR"), "/catalog.rs"));
pub fn locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|k| std::env::var(k).ok().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "en".into())
}
pub fn translate<'a>(locale: &str, id: &'a str) -> &'a str {
    let locale = locale.split(['.', '@']).next().unwrap_or("en");
    let language = locale.split('_').next().unwrap_or(locale);
    CATALOG
        .iter()
        .find(|(k, _)| *k == locale)
        .or_else(|| CATALOG.iter().find(|(k, _)| *k == language))
        .and_then(|(_, entries)| entries.iter().find(|(key, _)| *key == id))
        .map_or(id, |(_, text)| *text)
}
