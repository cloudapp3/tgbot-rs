//! Source renderers producing `types.rs` and `methods.rs` from the IR.
//!
//! The caller performs a mapping *prepass* first so every lazily discovered
//! enum exists before rendering begins; see `main.rs`.

use std::collections::BTreeSet;

use crate::map::{
    CodegenContext, EnumDef, TagBranch, UnionDispatch, sanitize_ident, sanitize_type_name,
};
use crate::model::{IrField, IrMethod, IrSchema, IrType};

const DOCS_BASE: &str = "https://core.telegram.org/bots/api#";
const WRAP_WIDTH: usize = 98;

/// One mapped field with everything the renderer needs.
struct OutField {
    raw_name: String,
    ident: String,
    rust_ty: String,
    original: String,
    required: bool,
    docs: Option<String>,
    unresolved: bool,
    /// Required field whose type has no `Default`; blocks the struct `Default`.
    blocks_default: bool,
    /// Sits on a type-reference cycle; needs `Box` to keep types finite.
    boxed: bool,
}

impl OutField {
    fn new(field: &IrField, owner: &str, ctx: &mut CodegenContext) -> Self {
        let original = field.type_expr.clone();
        let rust_ty = ctx.map_field_expr(field);
        let unresolved = rust_ty == "serde_json::Value";
        Self {
            raw_name: field.name.clone(),
            ident: sanitize_ident(&field.name),
            blocks_default: field.required && !ctx.type_has_default(&rust_ty),
            required: field.required,
            docs: non_empty(&field.description),
            original,
            unresolved,
            rust_ty,
            boxed: ctx
                .box_fields
                .contains(&(owner.to_owned(), field.name.clone())),
        }
    }

    fn rendered_type(&self) -> String {
        let bare = if self.boxed {
            format!("Box<{}>", self.rust_ty)
        } else {
            self.rust_ty.clone()
        };
        if self.required {
            bare
        } else {
            format!("Option<{bare}>")
        }
    }
}

pub fn banner(ir: &IrSchema) -> String {
    format!(
        "// GENERATED FILE — do not edit by hand.\n\
         // Source: apigen IR v{} · {} ({})\n\
         // Regenerate: cargo run -p codegen -- tools/codegen/testdata/<ir.json> crates/core/src\n",
        ir.ir_version, ir.api_version, ir.api_version_date
    )
}

pub fn render_types(
    ir: &IrSchema,
    ctx: &mut CodegenContext,
    suppressed: &BTreeSet<String>,
) -> String {
    let mut out = banner(ir);
    out.push_str(
        "//\n// Object types decoded from Telegram responses. Unknown API keys are ignored,\n\
                  // mirroring the Go SDK's tolerant decoding posture.\n\n",
    );
    out.push_str("use serde::{Deserialize, Serialize};\n\n");

    let defs = ctx.enums.clone();
    for def in &defs {
        push_enum_def(&mut out, def, ctx);
    }
    // Union roots (and manual helpers such as `InputFile`) whose docs page
    // declares no wire fields of its own are suppressed here.
    for spec in &ir.types {
        if suppressed.contains(&spec.name) {
            continue;
        }
        push_struct(&mut out, spec, ctx);
    }
    out
}

fn push_struct(out: &mut String, spec: &IrType, ctx: &mut CodegenContext) {
    let mut fields: Vec<OutField> = Vec::with_capacity(spec.fields.len());
    let mut extra_docs = String::new();
    for field in &spec.fields {
        let mapped = OutField::new(field, &spec.name, ctx);
        if mapped.unresolved {
            extra_docs.push_str(&format!(
                "\nTODO(ir): `{}` could not be resolved; emitted as `serde_json::Value`.",
                mapped.original
            ));
        }
        fields.push(mapped);
    }

    let struct_name = sanitize_type_name(&spec.name);
    let can_default = !fields.iter().any(|f| f.blocks_default);
    let tag_defaults = ctx.struct_tag_defaults.get(&spec.name).cloned();
    let custom_tag_default = can_default && tag_defaults.is_some();

    out.push('\n');
    push_entity_header(out, &spec.name, &spec.anchor, &spec.description);
    if !extra_docs.is_empty() {
        for line in wrap_words(extra_docs.trim(), WRAP_WIDTH) {
            out.push_str("/// ");
            out.push_str(&line);
            out.push('\n');
        }
    }

    let derives = if !can_default || custom_tag_default {
        "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]"
    } else {
        "#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]"
    };
    out.push_str(derives);
    out.push_str("\npub struct ");
    out.push_str(&struct_name);
    if fields.is_empty() {
        // rustfmt's canonical shape for a braced struct without fields.
        out.push_str(" {}\n");
        return;
    }
    out.push_str(" {\n");
    for field in &fields {
        if let Some(docs) = &field.docs {
            push_docs(out, docs, "    ");
        }
        if !field.required {
            out.push_str("    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n");
        }
        out.push_str("    pub ");
        out.push_str(&field.ident);
        out.push_str(": ");
        out.push_str(&field.rendered_type());
        out.push_str(",\n");
    }
    out.push_str("}\n");

    if let Some(tags) = tag_defaults.filter(|_| custom_tag_default) {
        out.push_str(&format!("\nimpl Default for {struct_name} {{\n"));
        out.push_str("    fn default() -> Self {\n        Self {\n");
        for field in &fields {
            if let Some((_, lit)) = tags.iter().find(|(name, _)| *name == field.raw_name) {
                out.push_str(&format!(
                    "            {}: {:?}.to_owned(),\n",
                    field.ident, lit
                ));
            } else if !field.required {
                out.push_str(&format!("            {}: None,\n", field.ident));
            } else {
                out.push_str(&format!(
                    "            {}: Default::default(),\n",
                    field.ident
                ));
            }
        }
        out.push_str("        }\n    }\n}\n");
    }
}

pub fn render_methods(ir: &IrSchema, ctx: &mut CodegenContext) -> String {
    let mut out = banner(ir);
    out.push_str("\nuse serde::Serialize;\n\nuse crate::Bot;\nuse crate::types::*;\n");

    let mut wrappers = String::new();
    for method in &ir.methods {
        push_method_entry(&mut out, &mut wrappers, method, ctx);
    }

    out.push('\n');
    out.push_str("impl Bot {\n");
    out.push_str(&wrappers);
    out.push_str("}\n");
    out
}

fn push_method_entry(
    declarations: &mut String,
    wrappers: &mut String,
    method: &IrMethod,
    ctx: &mut CodegenContext,
) {
    let params_name = format!("{}Params", pascal_cased(&method.name));
    let fields: Vec<OutField> = method
        .params
        .iter()
        .map(|p| OutField::new(p, &params_name, ctx))
        .collect();
    let return_ty = ctx.map_expr(&method.returns);

    let required_idents: Vec<&OutField> = fields.iter().filter(|f| f.required).collect();

    declarations.push('\n');
    declarations.push_str("/// Parameters for Telegram [`");
    declarations.push_str(&method.name);
    declarations.push_str("`](");
    declarations.push_str(DOCS_BASE);
    declarations.push_str(&method.anchor);
    declarations.push_str(").");
    if let Some(docs) = non_empty(&method.description) {
        declarations.push('\n');
        declarations.push_str("///\n");
        push_docs(declarations, &docs, "");
    } else {
        // push_docs already ends with a newline; keep items glued to docs so
        // no blank line sneaks in between a doc comment and its item.
        declarations.push('\n');
    }

    // Zero-parameter methods still accept `{}` on the wire through a tiny
    // marker-free Params type; a dedicated new() keeps the call sites uniform.
    let derives = if fields.iter().any(|f| f.blocks_default) {
        "#[derive(Clone, Debug, PartialEq, Serialize)]"
    } else {
        "#[derive(Clone, Debug, Default, PartialEq, Serialize)]"
    };
    declarations.push_str(derives);
    declarations.push_str("\npub struct ");
    declarations.push_str(&params_name);
    if fields.is_empty() {
        // rustfmt's canonical shape for a braced struct without fields.
        declarations.push_str(" {}\n\n");
    } else {
        declarations.push_str(" {\n");
        for field in &fields {
            if let Some(docs) = &field.docs {
                push_docs(declarations, docs, "    ");
            }
            if !field.required {
                declarations.push_str("    #[serde(skip_serializing_if = \"Option::is_none\")]\n");
            }
            declarations.push_str("    pub ");
            declarations.push_str(&field.ident);
            declarations.push_str(": ");
            declarations.push_str(&field.rendered_type());
            declarations.push_str(",\n");
        }
        declarations.push_str("}\n\n");
    }

    // Constructor restricted to the required parameters.
    declarations.push_str("impl ");
    declarations.push_str(&params_name);
    declarations.push_str(" {\n    /// Construct with the required parameters");
    match required_idents.len() {
        0 => declarations.push_str(" (none): every option starts unset.\n"),
        1 => declarations.push_str(&format!(": `{}`.\n", required_idents[0].ident)),
        _ => {
            declarations.push_str(": ");
            let joined = required_idents
                .iter()
                .map(|f| format!("`{}`", f.ident))
                .collect::<Vec<_>>()
                .join(", ");
            declarations.push_str(&joined);
            declarations.push_str(".\n");
        }
    }
    declarations.push_str("    #[must_use]\n    pub fn new(");
    for (index, field) in required_idents.iter().enumerate() {
        if index > 0 {
            declarations.push_str(", ");
        }
        declarations.push_str(&field.ident);
        declarations.push_str(": ");
        declarations.push_str(&constructor_arg_type(field));
    }
    declarations.push_str(") -> Self {\n");
    if fields.is_empty() {
        declarations.push_str("        Self {}\n    }\n");
    } else {
        declarations.push_str("        Self {\n");
        for field in &fields {
            if field.required {
                if field.boxed {
                    declarations.push_str(&format!(
                        "            {}: Box::new({}),\n",
                        field.ident, field.ident
                    ));
                } else if takes_into_bounded_arg(&field.rust_ty) {
                    declarations.push_str(&format!(
                        "            {}: {}.into(),\n",
                        field.ident, field.ident
                    ));
                } else {
                    // Field-init shorthand keeps clippy's
                    // redundant_field_names quiet.
                    declarations.push_str(&format!("            {},\n", field.ident));
                }
            } else {
                declarations.push_str(&format!("            {}: None,\n", field.ident));
            }
        }
        declarations.push_str("        }\n    }\n");
    }

    // Chainable setters for the optional parameters.
    for field in fields.iter().filter(|f| !f.required) {
        let into_bounded = takes_into_bounded_arg(&field.rust_ty);
        let arg_bound = if into_bounded {
            format!("impl Into<{}>", field.rust_ty)
        } else {
            field.rust_ty.clone()
        };
        // Into-bounded targets are primitives/ChatId and never cycle, so the
        // two wrappers below are mutually exclusive in practice.
        let value_expr = if into_bounded {
            "value.into()"
        } else if field.boxed {
            "Box::new(value)"
        } else {
            "value"
        };
        declarations.push_str(&format!("\n    /// Sets `{}`.", field.original));
        declarations.push_str(&format!(
            "\n    #[must_use]\n    pub fn {setter}(mut self, value: {bound}) -> Self {{\n        self.{ident} = Some({value_expr});\n        self\n    }}\n",
            setter = setter_name(&field.ident),
            bound = arg_bound,
            ident = field.ident,
            value_expr = value_expr,
        ));
    }
    declarations.push_str("}\n");

    // Wrapper method on Bot: braced zero-field Params serialize directly to
    // `{}` via single-pass `serde_json::to_vec`, avoiding intermediate Values.
    let fn_name = sanitize_ident(&snake_case(&method.name));
    wrappers.push_str(&format!(
        "\n    /// See [{method}]({base}{anchor}). Returns `{ret}`.\n",
        method = method.name,
        base = DOCS_BASE,
        anchor = method.anchor,
        ret = return_ty
    ));
    if let Some(docs) = non_empty(&method.description) {
        push_docs(wrappers, &docs, "    ");
    }
    wrappers.push_str(&format!(
        "    pub async fn {fn_name}(\n        &self,\n        params: &{params},\n    ) -> Result<{ret}, crate::Error> {{\n        self.call(\"{api}\", params).await\n    }}\n",
        fn_name = fn_name,
        params = params_name,
        ret = return_ty,
        api = method.name,
    ));
}

fn constructor_arg_type(field: &OutField) -> String {
    if takes_into_bounded_arg(&field.rust_ty) {
        format!("impl Into<{}>", field.rust_ty)
    } else {
        field.rust_ty.clone()
    }
}

/// Types with a convenient `From` conversion receive `impl Into<_>` bounds.
fn takes_into_bounded_arg(rust_ty: &str) -> bool {
    matches!(
        rust_ty,
        "String" | "i64" | "f64" | "crate::chat_id::ChatId" | "crate::input_file::InputFile"
    )
}

fn setter_name(field_ident: &str) -> String {
    match field_ident.strip_prefix("r#") {
        Some(keyword) => format!("{keyword}_"),
        None => field_ident.to_owned(),
    }
}

fn push_enum_def(out: &mut String, def: &EnumDef, ctx: &CodegenContext) {
    out.push('\n');
    out.push_str("/// Union of `");
    out.push_str(&def.members.join("`, `"));
    out.push_str("` as documented");
    out.push_str(match def.origin {
        "documented union root" => " under its own documentation page.\n",
        _ => " by a composite field or return expression.\n",
    });
    match &def.dispatch {
        UnionDispatch::Untagged => {
            out.push_str(
                "///\n/// Decoding relies on JSON-shape disjointness between members\n\
                 /// (`#[serde(untagged)]`); more-specific required-field supersets precede subsets.\n",
            );
            out.push_str("#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\n");
        }
        UnionDispatch::StringTag { field, .. } => {
            out.push_str(&format!(
                "///\n/// Dispatches deserialization by the `{field}` discriminator field.\n"
            ));
            out.push_str("#[derive(Clone, Debug, PartialEq, Serialize)]\n");
        }
        UnionDispatch::IntFieldFallback { field, .. } => {
            out.push_str(&format!(
                "///\n/// Dispatches deserialization by the `{field}` discriminator value.\n"
            ));
            out.push_str("#[derive(Clone, Debug, PartialEq, Serialize)]\n");
        }
    }
    out.push_str("#[serde(untagged)]\npub enum ");
    out.push_str(&def.name);
    out.push_str(" {\n");

    let mut variant_names: Vec<(String, String, bool)> = Vec::with_capacity(def.members.len());
    let mut seen_variants = BTreeSet::new();
    for member in &def.members {
        let mut variant = variant_name(member.as_str());
        while !seen_variants.insert(variant.clone()) {
            variant.push('0');
        }
        // Large payloads are boxed so unions of big structs stay cheap to
        // hold on the stack (see `CodegenContext::compute_variant_boxing`).
        let boxed = ctx
            .box_variants
            .contains(&(def.name.clone(), member.clone()));
        out.push_str("    ");
        out.push_str(&variant);
        out.push('(');
        if boxed {
            out.push_str("Box<");
            out.push_str(member.as_str());
            out.push('>');
        } else {
            out.push_str(member.as_str());
        }
        out.push_str("),\n");
        variant_names.push((member.clone(), variant, boxed));
    }
    out.push_str("}\n");

    match &def.dispatch {
        UnionDispatch::Untagged => {}
        UnionDispatch::StringTag { field, branches } => {
            push_string_tag_deserialize(out, &def.name, field, branches, &variant_names);
        }
        UnionDispatch::IntFieldFallback {
            field,
            cases,
            fallback_member,
        } => {
            push_int_fallback_deserialize(
                out,
                &def.name,
                field,
                cases,
                fallback_member,
                &variant_names,
            );
        }
    }
}

/// Render `serde_json::from_value(value)` wrapping into the target enum variant.
fn push_decode_member_expr(
    out: &mut String,
    enum_name: &str,
    member: &str,
    variants: &[(String, String, bool)],
    indent: &str,
) {
    let (_, variant, boxed) = variants
        .iter()
        .find(|(m, _, _)| m == member)
        .expect("dispatch member exists in enum");
    if *boxed {
        out.push_str(&format!(
            "{indent}serde_json::from_value::<{member}>(value)\n\
             {indent}    .map(|inner| {enum_name}::{variant}(Box::new(inner)))\n\
             {indent}    .map_err(serde::de::Error::custom)"
        ));
    } else {
        out.push_str(&format!(
            "{indent}serde_json::from_value(value)\n\
             {indent}    .map({enum_name}::{variant})\n\
             {indent}    .map_err(serde::de::Error::custom)"
        ));
    }
}

fn push_string_tag_deserialize(
    out: &mut String,
    enum_name: &str,
    field: &str,
    branches: &[TagBranch],
    variants: &[(String, String, bool)],
) {
    let index_of = |member: &str| -> usize {
        variants
            .iter()
            .position(|(m, _, _)| m == member)
            .expect("dispatch member index")
    };

    out.push_str(&format!(
        "\nimpl<'de> serde::Deserialize<'de> for {enum_name} {{\n\
         \x20   fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {{\n\
         \x20       let value = serde_json::Value::deserialize(deserializer)?;\n\
         \x20       let target = match value.get({field:?}).and_then(serde_json::Value::as_str) {{\n"
    ));

    for branch in branches {
        if branch.guards.is_empty() {
            let idx = index_of(&branch.fallback_member);
            out.push_str(&format!(
                "            Some({:?}) => {idx}usize,\n",
                branch.tag_value
            ));
        } else {
            out.push_str(&format!("            Some({:?}) => ", branch.tag_value));
            for (guard_idx, (guard_key, guard_member)) in branch.guards.iter().enumerate() {
                if guard_idx > 0 {
                    out.push_str(" else ");
                }
                let idx = index_of(guard_member);
                out.push_str(&format!(
                    "if value.get({guard_key:?}).is_some() {{ {idx}usize }}"
                ));
            }
            let fallback_idx = index_of(&branch.fallback_member);
            out.push_str(&format!(" else {{ {fallback_idx}usize }},\n"));
        }
    }

    out.push_str(&format!(
        "            Some(other) => {{\n\
         \x20               return Err(serde::de::Error::custom(format!(\n\
         \x20                   \"unknown `{enum_name}` variant tag `{{other}}` in field `{field}`\"\n\
         \x20               )));\n\
         \x20           }}\n\
         \x20           None => {{\n\
         \x20               return Err(serde::de::Error::custom(\n\
         \x20                   \"missing or non-string discriminator field `{field}` for `{enum_name}`\",\n\
         \x20               ));\n\
         \x20           }}\n\
         \x20       }};\n\
         \x20       match target {{\n"
    ));

    for (idx, (member, _, _)) in variants.iter().enumerate() {
        out.push_str(&format!("            {idx} => {{\n"));
        push_decode_member_expr(out, enum_name, member, variants, "                ");
        out.push_str("\n            }\n");
    }
    out.push_str(
        "            _ => unreachable!(),\n\
         \x20       }\n\
         \x20   }\n}\n",
    );
}

fn push_int_fallback_deserialize(
    out: &mut String,
    enum_name: &str,
    field: &str,
    cases: &[(i64, String)],
    fallback_member: &str,
    variants: &[(String, String, bool)],
) {
    out.push_str(&format!(
        "\nimpl<'de> serde::Deserialize<'de> for {enum_name} {{\n\
         \x20   fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {{\n\
         \x20       let value = serde_json::Value::deserialize(deserializer)?;\n\
         \x20       let disc = value.get({field:?}).and_then(serde_json::Value::as_i64);\n"
    ));
    for (case_val, member) in cases {
        out.push_str(&format!(
            "        if disc == Some({case_val}) {{\n            return "
        ));
        push_decode_member_expr(out, enum_name, member, variants, "");
        out.push_str(";\n        }\n");
    }
    out.push_str("        ");
    push_decode_member_expr(out, enum_name, fallback_member, variants, "");
    out.push_str("\n    }\n}\n");
}

fn variant_name(rust_member: &str) -> String {
    match rust_member {
        "i64" => "Integer".into(),
        "f64" => "Float".into(),
        "bool" => "Boolean".into(),
        "String" => "Text".into(),
        "serde_json::Value" => "Other".into(),
        other => crate::map::sanitize_type_name(other),
    }
}

fn push_entity_header(out: &mut String, name: &str, anchor: &str, description: &str) {
    out.push_str("/// `");
    out.push_str(name);
    out.push_str("` — see the [official definition](");
    out.push_str(DOCS_BASE);
    out.push_str(anchor);
    out.push_str(").\n");
    if let Some(docs) = non_empty(description) {
        push_docs(out, &docs, "");
    }
}

fn non_empty(text: &str) -> Option<String> {
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut current));
        }
        if current.is_empty() && looks_like_list_marker(word) {
            // A wrapped line opening with `1)` / `-` would make rustdoc parse
            // the whole paragraph as a list and flag every continuation line;
            // escape the marker so prose stays prose.
            current.push_str(&escape_list_marker(word));
        } else {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

/// Markdown list markers that rustdoc would recognize at line start.
fn looks_like_list_marker(word: &str) -> bool {
    matches!(word, "-" | "*" | "+")
        || (word.len() >= 2
            && matches!(word.as_bytes()[word.len() - 1], b')' | b'.')
            && word.as_bytes()[..word.len() - 1]
                .iter()
                .all(u8::is_ascii_digit))
}

fn escape_list_marker(word: &str) -> String {
    if matches!(word, "-" | "*" | "+") {
        format!("\\{word}")
    } else {
        let (head, tail) = word.split_at(word.len() - 1);
        format!("{head}\\{tail}")
    }
}

fn push_docs(out: &mut String, text: &str, indent: &str) {
    for line in wrap_words(text, WRAP_WIDTH) {
        out.push_str(indent);
        out.push_str("/// ");
        out.push_str(&line);
        out.push('\n');
    }
}

fn pascal_cased(snake_or_camel: &str) -> String {
    let mut out = String::with_capacity(snake_or_camel.len() + 4);
    let mut upper_next = true;
    for ch in snake_or_camel.chars() {
        if ch == '_' {
            upper_next = true;
        } else if upper_next {
            out.extend(ch.to_uppercase());
            upper_next = false;
        } else {
            out.push(ch);
        }
    }
    out
}

fn snake_case(camel: &str) -> String {
    let mut out = String::with_capacity(camel.len() + 6);
    for (index, ch) in camel.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if index > 0 {
                out.push('_');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_conversions_round_trip_idioms() {
        assert_eq!(snake_case("sendMessage"), "send_message");
        assert_eq!(snake_case("getChatMenuButton"), "get_chat_menu_button");
        assert_eq!(pascal_cased("log_out"), "LogOut");
        assert_eq!(pascal_cased("sendMessage"), "SendMessage");
    }

    #[test]
    fn wrap_breaks_long_paragraphs_but_keeps_shorts() {
        assert_eq!(wrap_words("short", 98), vec!["short".to_string()]);
        let long = wrap_words(&"word ".repeat(60), 40);
        assert!(long.len() > 1);
        assert!(long.iter().all(|l| l.chars().count() <= 40));
    }

    #[test]
    fn wrap_escapes_list_markers_at_line_starts() {
        // A line opening with `1)` would make rustdoc treat the paragraph as
        // an ordered list; both doc-start and wrap-point markers get escaped.
        let lines = wrap_words("1) item one 2) item two", 12);
        assert_eq!(lines, vec!["1\\) item one", "2\\) item two"]);
    }

    #[test]
    fn list_marker_detection_covers_docs_shapes() {
        assert!(looks_like_list_marker("1)"));
        assert!(looks_like_list_marker("12."));
        assert!(looks_like_list_marker("-"));
        assert!(looks_like_list_marker("*"));
        assert!(!looks_like_list_marker("10")); // no terminator
        assert!(!looks_like_list_marker("v1)")); // not pure digits
        assert!(!looks_like_list_marker("users"));
    }

    #[test]
    fn escape_keeps_primitives_and_names() {
        assert_eq!(escape_list_marker("2)"), "2\\)");
        assert_eq!(escape_list_marker("-"), "\\-");
        assert_eq!(escape_list_marker("3."), "3\\.");
    }
}
