//! English interface strings and case/fold helpers. Unknown external
//! strings pass straight through unchanged.
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
enum WireLanguage {
    English,
    Turkish,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "WireLanguage")]
pub enum Language {
    #[default]
    English,
}

impl From<WireLanguage> for Language {
    fn from(wire: WireLanguage) -> Self {
        match wire {
            WireLanguage::English | WireLanguage::Turkish => Self::English,
        }
    }
}

/// Text folded for case-insensitive search.
pub fn fold(text: &str) -> String {
    text.to_lowercase()
}

impl Language {
    pub fn upper(self, text: &str) -> String {
        text.to_uppercase()
    }

    pub fn code(self) -> &'static str {
        "en"
    }

    pub fn parse(code: &str) -> Result<Self, String> {
        match code {
            "en" => Ok(Self::English),
            _ => Err("Unsupported language. Use en.".into()),
        }
    }

    pub fn text(self, source: impl AsRef<str>) -> String {
        source.as_ref().to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn english_catalogue_is_nonempty_and_consistent() {
        let en: BTreeMap<String, String> =
            serde_json::from_str(include_str!("../locales/en.json")).unwrap();
        assert!(en.len() > 150);
        for (key, value) in &en {
            assert_eq!(key, value);
            assert!(!value.trim().is_empty());
        }
    }

    #[test]
    fn every_catalogue_message_is_still_used() {
        fn collect(dir: &std::path::Path, text: &mut String) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    collect(&path, text);
                } else if path.extension().is_some_and(|e| e == "rs" || e == "json") {
                    text.push_str(&std::fs::read_to_string(&path).unwrap());
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut sources = String::new();
        collect(&root.join("src"), &mut sources);
        collect(&root.join("templates"), &mut sources);
        let en: BTreeMap<String, String> =
            serde_json::from_str(include_str!("../locales/en.json")).unwrap();
        let unused: Vec<_> = en
            .keys()
            .filter(|key| {
                // Source literals escape backslashes, quotes and newlines.
                let escaped = key
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"")
                    .replace('\n', "\\n");
                !sources.contains(key.as_str()) && !sources.contains(&escaped)
            })
            .collect();
        assert!(unused.is_empty(), "unused catalogue messages: {unused:#?}");
    }

    #[test]
    fn every_interface_literal_has_a_catalogue_entry() {
        let calls = [".tr(", ".title("];
        let untranslatable = [
            "calculator-rs",
            "● M",
            "MIT License · © 2026 Original contributors",
            "English",
        ];
        let en: BTreeMap<String, String> =
            serde_json::from_str(include_str!("../locales/en.json")).unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut missing = Vec::new();
        for file in std::fs::read_dir(root.join("src/ui")).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "rs") {
                continue;
            }
            let source = std::fs::read_to_string(path).unwrap();
            for call in calls {
                for (at, _) in source.match_indices(call) {
                    let rest = source[at + call.len()..].trim_start();
                    let Some(body) = rest.strip_prefix('"') else {
                        continue;
                    };
                    let mut literal = String::new();
                    let mut chars = body.chars();
                    while let Some(c) = chars.next() {
                        match c {
                            '"' => break,
                            '\\' => match chars.next() {
                                Some('n') => literal.push('\n'),
                                Some(other) => literal.push(other),
                                None => break,
                            },
                            c => literal.push(c),
                        }
                    }
                    let words = literal.chars().any(|c| c.is_alphabetic());
                    if words
                        && !en.contains_key(&literal)
                        && !untranslatable.contains(&literal.as_str())
                        && !missing.contains(&literal)
                    {
                        missing.push(literal);
                    }
                }
            }
        }
        assert!(missing.is_empty(), "add to locales/en.json: {missing:#?}");
    }

    #[test]
    fn language_parsing_is_english_only() {
        assert_eq!(Language::parse("en"), Ok(Language::English));
        assert!(Language::parse("tr").is_err());
        assert_eq!(Language::English.code(), "en");
        assert_eq!(
            Language::English.text("Division by zero is undefined"),
            "Division by zero is undefined"
        );
    }
}
