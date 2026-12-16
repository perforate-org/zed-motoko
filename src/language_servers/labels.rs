//! Syntax-highlighted labels for completions and symbols.
//!
//! Each label is built from a small Motoko snippet that is highlighted with the
//! Motoko grammar. Only part of the snippet is displayed.

use zed_extension_api::{
    CodeLabel, CodeLabelSpan,
    lsp::{Completion, CompletionKind, Symbol, SymbolKind},
};

pub fn label_for_completion(completion: &Completion) -> Option<CodeLabel> {
    let name = completion.label.as_str();
    let ty = completion
        .detail
        .as_deref()
        .map(normalize_whitespace)
        .filter(|detail| is_type(detail));

    match completion.kind? {
        CompletionKind::Function | CompletionKind::Method | CompletionKind::Variable => {
            match ty {
                // `let name : Type = 0;` displayed as `name : Type`
                Some(ty) => Some(label("let ", name, &format!(" : {ty}"), " = 0;", false)),
                None if matches!(completion.kind, Some(CompletionKind::Variable)) => {
                    Some(label("let ", name, "", " = 0;", false))
                }
                None => Some(label("func ", name, "", "() {};", false)),
            }
        }
        CompletionKind::Class => Some(label("class ", name, "", "() {};", false)),
        CompletionKind::Interface => Some(label("type ", name, "", " = ();", false)),
        CompletionKind::Module => Some(label("module ", name, "", " {};", false)),
        CompletionKind::Keyword => Some(label("", name, "", "", false)),
        _ => None,
    }
}

pub fn label_for_symbol(symbol: &Symbol) -> Option<CodeLabel> {
    let name = symbol.name.as_str();

    match symbol.kind {
        SymbolKind::Module => Some(label("module ", name, "", " {};", true)),
        SymbolKind::Class => Some(label("class ", name, "", "() {};", true)),
        SymbolKind::Interface => Some(label("type ", name, "", " = ();", true)),
        SymbolKind::Function | SymbolKind::Method => Some(label("func ", name, "", "() {};", true)),
        SymbolKind::Variable => Some(label("let ", name, "", " = 0;", false)),
        _ => None,
    }
}

/// Builds a label from the snippet `{prefix}{name}{suffix}{trailing}`.
///
/// `{name}{suffix}` is displayed, preceded by `{prefix}` if `show_prefix` is set.
/// Only `{name}` is used for filtering.
fn label(prefix: &str, name: &str, suffix: &str, trailing: &str, show_prefix: bool) -> CodeLabel {
    let code = format!("{prefix}{name}{suffix}{trailing}");
    let display_start = if show_prefix { 0 } else { prefix.len() };
    let display_end = prefix.len() + name.len() + suffix.len();
    let filter_start = prefix.len() - display_start;

    CodeLabel {
        code,
        spans: vec![CodeLabelSpan::code_range(display_start..display_end)],
        filter_range: (filter_start..filter_start + name.len()).into(),
    }
}

/// The server puts either a Motoko type or a module path (e.g. `mo:core/Array`)
/// into the completion detail. Only types are shown in the label.
fn is_type(detail: &str) -> bool {
    !detail.is_empty()
        && !detail.starts_with("mo:")
        && !detail.contains('/')
        && !std::path::Path::new(detail)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("mo"))
}

/// Types printed by the compiler may span multiple lines.
fn normalize_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn displayed(label: &CodeLabel) -> String {
        label
            .spans
            .iter()
            .map(|span| match span {
                CodeLabelSpan::CodeRange(range) => {
                    label.code[range.start as usize..range.end as usize].to_string()
                }
                CodeLabelSpan::Literal(literal) => literal.text.clone(),
            })
            .collect()
    }

    fn filtered(label: &CodeLabel) -> String {
        let text = displayed(label);
        text[label.filter_range.start as usize..label.filter_range.end as usize].to_string()
    }

    fn completion(label: &str, kind: CompletionKind, detail: Option<&str>) -> Completion {
        Completion {
            label: label.to_string(),
            label_details: None,
            detail: detail.map(str::to_string),
            kind: Some(kind),
            insert_text_format: None,
        }
    }

    #[test]
    fn function_with_type() {
        let label = label_for_completion(&completion(
            "add",
            CompletionKind::Function,
            Some("(Nat,\n  Nat) -> Nat"),
        ))
        .unwrap();
        assert_eq!(label.code, "let add : (Nat, Nat) -> Nat = 0;");
        assert_eq!(displayed(&label), "add : (Nat, Nat) -> Nat");
        assert_eq!(filtered(&label), "add");
    }

    #[test]
    fn module_path_detail_is_not_shown() {
        let label = label_for_completion(&completion(
            "map",
            CompletionKind::Function,
            Some("mo:core/Array"),
        ))
        .unwrap();
        assert_eq!(displayed(&label), "map");
        assert_eq!(filtered(&label), "map");
    }

    #[test]
    fn keyword() {
        let label =
            label_for_completion(&completion("actor", CompletionKind::Keyword, None)).unwrap();
        assert_eq!(displayed(&label), "actor");
    }

    #[test]
    fn symbol_shows_keyword_but_filters_by_name() {
        let label = label_for_symbol(&Symbol {
            kind: SymbolKind::Module,
            name: "Array".to_string(),
        })
        .unwrap();
        assert_eq!(displayed(&label), "module Array");
        assert_eq!(filtered(&label), "Array");
    }

    #[test]
    fn variable_symbol() {
        let label = label_for_symbol(&Symbol {
            kind: SymbolKind::Variable,
            name: "count".to_string(),
        })
        .unwrap();
        assert_eq!(displayed(&label), "count");
        assert_eq!(filtered(&label), "count");
    }
}
