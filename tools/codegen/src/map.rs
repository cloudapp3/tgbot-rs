//! Naming sanitation and docs-style type-expression mapping.
//!
//! Expressions such as `"Integer or String"` or `"Array of PhotoSize"` are
//! resolved against the IR type set; composite expressions become deduplicated
//! untagged enums (`EnumDef`) collected in [`CodegenContext::enums`].

use std::collections::{BTreeSet, HashMap};

use crate::model::IrType;

/// Well-known alias overrides keyed by canonical member signature.
const CHAT_ID_MEMBERS: [&str; 2] = ["Integer", "String"];
const INPUT_FILE_MEMBERS: [&str; 2] = ["InputFile", "String"];
const MARKUP_MEMBERS: [&str; 4] = [
    "InlineKeyboardMarkup",
    "ReplyKeyboardMarkup",
    "ReplyKeyboardRemove",
    "ForceReply",
];

/// IR schema version this emitter understands.
pub const SUPPORTED_IR_VERSION: u32 = 1;

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    /// Rust-side member references in declaration order (IR/doc order).
    pub members: Vec<String>,
    /// Human note about provenance for the emitted comment.
    pub origin: &'static str,
}

pub struct CodegenContext {
    pub known_types: BTreeSet<String>,
    pub enums: Vec<EnumDef>,
    signatures: HashMap<Vec<String>, String>,
    taken_names: BTreeSet<String>,
    /// (owner type, field name) pairs sitting on a type-reference cycle;
    /// rendered with `Box` indirection so the owning struct stays finite.
    pub box_fields: BTreeSet<(String, String)>,
    /// Fixpoint result: which structs can actually derive `Default`.
    struct_defaults: HashMap<String, bool>,
    pub warnings: Vec<String>,
}

impl CodegenContext {
    pub fn new(known_types: impl IntoIterator<Item = String>) -> Self {
        let known_types: BTreeSet<String> = known_types.into_iter().collect();
        let mut ctx = Self {
            taken_names: known_types.clone(),
            known_types,
            enums: Vec::new(),
            signatures: HashMap::new(),
            box_fields: BTreeSet::new(),
            struct_defaults: HashMap::new(),
            warnings: Vec::new(),
        };
        // Semantic message-return composite appearing in several methods.
        {
            let signature: Vec<String> = ["Message", "True"].map(str::to_string).to_vec();
            let members = signature
                .iter()
                .map(|t| ctx.map_token(t))
                .collect::<Vec<_>>();
            ctx.signatures.insert(signature, "MessageOrBool".into());
            ctx.taken_names.insert("MessageOrBool".into());
            ctx.enums.push(EnumDef {
                name: "MessageOrBool".into(),
                members,
                origin: "return expression",
            });
        }
        ctx
    }

    /// Resolve one doc-style expression into its Rust type string.
    pub fn map_expr(&mut self, expr: &str) -> String {
        let expr = expr.trim();
        if let Some(rest) = expr.strip_prefix("Array of ") {
            return format!("Vec<{}>", self.map_expr(rest));
        }

        let parts = split_alternatives(expr);
        if parts.len() > 1 {
            return self.enum_for(&parts, "parameter expression");
        }
        self.map_token(&parts[0])
    }

    /// Resolve a single alternative token.
    pub fn map_token(&mut self, token: &str) -> String {
        match token {
            "Integer" => "i64".into(),
            "Float" => "f64".into(),
            "Boolean" | "True" => "bool".into(),
            "String" => "String".into(),
            // Registered eagerly in [`CodegenContext::new`].
            "MessageOrBool" => "MessageOrBool".into(),
            _ if self.known_types.contains(token) => token.into(),
            other => {
                let warning = format!("unresolved type token {other:?}; fell back to serde_json::Value");
                if !self.warnings.contains(&warning) {
                    self.warnings.push(warning);
                }
                "serde_json::Value".into()
            }
        }
    }

    /// Get (or lazily register) an untagged enum covering these doc tokens.
    pub fn enum_for(&mut self, doc_tokens: &[String], origin: &'static str) -> String {
        if doc_tokens == &CHAT_ID_MEMBERS.map(str::to_string)[..] {
            return "crate::chat_id::ChatId".into();
        }
        if doc_tokens == &INPUT_FILE_MEMBERS.map(str::to_string)[..] {
            return "crate::input_file::InputFile".into();
        }
        // Cached signatures (documented union roots, earlier composites) win
        // before shape heuristics so reserved names are never shadowed.
        if let Some(existing) = self.signatures.get(doc_tokens) {
            return existing.clone();
        }
        if doc_tokens.len() == MARKUP_MEMBERS.len()
            && MARKUP_MEMBERS.iter().all(|m| doc_tokens.iter().any(|t| t == m))
        {
            let canonical = MARKUP_MEMBERS.map(str::to_string).to_vec();
            return self.ensure_named_enum("ReplyMarkup", &canonical, "documented union root");
        }
        if !doc_tokens.is_empty() && doc_tokens.iter().all(|t| t.starts_with("InputMedia")) {
            return self.ensure_named_enum("InputMedia", doc_tokens, "documented union root");
        }

        let signature: Vec<String> = doc_tokens.to_vec();
        let desired = match doc_tokens.len() {
            2 => format!("{}Or{}", doc_tokens[0], doc_tokens[1]),
            _ => format!("{}Union", doc_tokens[0]),
        };
        let members = doc_tokens
            .iter()
            .map(|t| self.map_token(t))
            .collect::<Vec<_>>();
        let name = self.free_enum_name(&desired);
        self.signatures.insert(signature, name.clone());
        self.enums.push(EnumDef {
            name: name.clone(),
            members,
            origin,
        });
        name
    }

    /// Register (or return the already-registered) enum under a fixed name.
    fn ensure_named_enum(
        &mut self,
        name: &str,
        doc_tokens: &[String],
        origin: &'static str,
    ) -> String {
        if self.enums.iter().any(|def| def.name == name) {
            return name.to_string();
        }
        let members = doc_tokens
            .iter()
            .map(|t| self.map_token(t))
            .collect::<Vec<_>>();
        let name = self.free_enum_name(name);
        self.signatures.insert(doc_tokens.to_vec(), name.clone());
        self.enums.push(EnumDef {
            name: name.clone(),
            members,
            origin,
        });
        name
    }


    /// Reserve `name` (or a close variant) for a description-derived root.
    pub fn reserve_union_root(&mut self, root: &str, subtypes: &[String]) -> String {
        if let Some(existing) = self
            .signatures
            .get(&subtypes.to_vec())
        {
            return existing.clone();
        }
        let name = self.free_enum_name(root);
        self.signatures.insert(subtypes.to_vec(), name.clone());
        let members = subtypes
            .iter()
            .map(|t| self.map_token(t))
            .collect::<Vec<_>>();
        self.enums.push(EnumDef {
            name: name.clone(),
            members,
            origin: "documented union root",
        });
        name
    }


    /// Fixpoint over the type graph: a struct derives `Default` only when
    /// every required field's type can also supply one (structs transitively,
    /// enums/ChatId/InputFile never). Called once after the mapping prepass.
    pub fn finalize_defaults(&mut self, types: &[IrType]) {
        // Map every field type once; the fixpoint loop below only reads strings.
        let mut mapped: Vec<(String, Vec<(bool, String)>)> = Vec::with_capacity(types.len());
        for spec in types {
            let fields = spec
                .fields
                .iter()
                .map(|f| (f.required, self.map_expr(&f.type_expr)))
                .collect();
            mapped.push((spec.name.clone(), fields));
        }

        // Optimistically assume every struct derives `Default`, then
        // repeatedly demote structs with a blocking required field.
        let mut defaults: HashMap<String, bool> =
            mapped.iter().map(|(name, _)| (name.clone(), true)).collect();
        loop {
            let mut changed = false;
            for (name, fields) in &mapped {
                if !defaults[name] {
                    continue;
                }
                let blocked = fields
                    .iter()
                    .any(|(required, rust_ty)| *required && !self.defaultable(rust_ty, &defaults));
                if blocked {
                    defaults.insert(name.clone(), false);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        self.struct_defaults = defaults;
    }

    /// Whether a struct field of this rendered type keeps a `Default` derive.
    pub fn type_has_default(&self, rust_ty: &str) -> bool {
        self.defaultable(rust_ty, &self.struct_defaults)
    }

    fn defaultable(&self, rust_ty: &str, defaults: &HashMap<String, bool>) -> bool {
        if rust_ty.starts_with("Vec<") {
            return true; // Vec<T> supplies Default for any T
        }
        match rust_ty {
            "i64" | "f64" | "bool" | "String" | "serde_json::Value" => true,
            "crate::chat_id::ChatId" | "crate::input_file::InputFile" => false,
            name => {
                if self.enums.iter().any(|def| def.name == name) {
                    return false;
                }
                defaults.get(name).copied().unwrap_or(false)
            }
        }
    }

    /// Free names held by placeholder structs (union roots with no fields of
    /// their own) so the corresponding union enum can claim the clean name.
    pub fn release_names(&mut self, names: &BTreeSet<String>) {
        for name in names {
            self.taken_names.remove(name);
        }
    }

    /// Record struct fields that sit on a type-reference cycle. Boxing one
    /// field per cycle keeps every struct finite; `Vec<_>` is already
    /// heap-indirect, so only fields naming a generated type directly (or a
    /// union of them) participate.
    pub fn compute_indirections(&mut self, types: &[IrType]) {
        // Adjacency over generated type names: struct fields and union
        // members that name another generated type inline.
        let mut succs: HashMap<String, Vec<String>> = HashMap::new();
        let mut struct_fields: Vec<(String, String, String)> = Vec::new();
        for spec in types {
            for field in &spec.fields {
                let Some(target) = self.direct_type_ref(&field.type_expr) else {
                    continue;
                };
                struct_fields.push((spec.name.clone(), field.name.clone(), target.clone()));
                succs.entry(spec.name.clone()).or_default().push(target);
            }
        }
        let mut enum_edges: Vec<(String, String)> = Vec::new();
        for def in &self.enums {
            for member in &def.members {
                if self.is_generated_type(member) {
                    enum_edges.push((def.name.clone(), member.clone()));
                    succs.entry(def.name.clone()).or_default().push(member.clone());
                }
            }
        }

        for (owner, field, target) in struct_fields {
            if target == owner || reaches(&succs, &target, &owner) {
                self.box_fields.insert((owner, field));
            }
        }
        // Struct-side boxing breaks every cycle that passes through a struct;
        // a cycle living purely among enums would still need manual attention.
        for (enum_name, member) in enum_edges {
            if member == enum_name || reaches(&succs, &member, &enum_name) {
                self.warnings.push(format!(
                    "enum {enum_name} sits on a type cycle via {member} that struct-side boxing may not break"
                ));
            }
        }
    }

    /// The single generated type a field references inline, if any: `Array`
    /// wrappers are excluded (heap-indirect), unions resolve to their enum.
    fn direct_type_ref(&mut self, expr: &str) -> Option<String> {
        let expr = expr.trim();
        if expr.starts_with("Array of") {
            return None;
        }
        let mapped = self.map_expr(expr);
        self.is_generated_type(&mapped).then_some(mapped)
    }

    fn is_generated_type(&self, name: &str) -> bool {
        self.known_types.contains(name) || self.enums.iter().any(|def| def.name == name)
    }

    fn free_enum_name(&mut self, desired: &str) -> String {
        let sanitized = sanitize_type_name(desired);
        let mut candidate = sanitized.clone();
        let mut counter = 2;
        while self.taken_names.contains(&candidate) {
            candidate = format!("{sanitized}{counter}");
            counter += 1;
        }
        self.taken_names.insert(candidate.clone());
        candidate
    }
}

/// Split `"A or B"` plus the docs' occasional `", "` / `" and "` chains.
fn split_alternatives(expr: &str) -> Vec<String> {
    let normalized = expr.replace(", ", " or ").replace(" and ", " or ");
    normalized
        .split(" or ")
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

/// Depth-first reachability over the type graph.
fn reaches(succs: &HashMap<String, Vec<String>>, start: &str, goal: &str) -> bool {
    let mut seen = BTreeSet::new();
    let mut stack: Vec<String> = vec![start.to_string()];
    while let Some(node) = stack.pop() {
        if node == goal {
            return true;
        }
        if !seen.insert(node.clone()) {
            continue;
        }
        if let Some(next) = succs.get(&node) {
            stack.extend(next.iter().cloned());
        }
    }
    false
}

const RUST_KEYWORDS: [&str; 43] = [
    "as", "async", "await", "become", "box", "break", "const", "continue", "crate", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "try", "type", "use",
];

/// Convert a Telegram identifier into a legal Rust identifier.
pub fn sanitize_ident(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        out.push(if ch.is_ascii_alphanumeric() { ch } else { '_' });
    }
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    if RUST_KEYWORDS.contains(&out.as_str()) {
        return format!("r#{out}");
    }
    out
}

pub fn sanitize_type_name(desired: &str) -> String {
    let mut out = String::with_capacity(desired.len());
    for ch in desired.chars() {
        out.push(match ch {
            c if c.is_ascii_alphanumeric() || c == '_' => c,
            _ => '_',
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::IrField;

    fn ctx() -> CodegenContext {
        CodegenContext::new(["Message", "PhotoSize"].map(str::to_string))
    }

    #[test]
    fn primitives_and_arrays_map_cleanly() {
        let mut ctx = ctx();
        assert_eq!(ctx.map_expr("Integer"), "i64");
        assert_eq!(ctx.map_expr("Array of Message"), "Vec<Message>");
        assert_eq!(
            ctx.map_expr("Array of Array of PhotoSize"),
            "Vec<Vec<PhotoSize>>"
        );
    }

    #[test]
    fn semantic_aliases_win_over_new_enums() {
        let mut ctx = ctx();
        assert_eq!(ctx.map_expr("Integer or String"), "crate::chat_id::ChatId");
        assert_eq!(
            ctx.map_expr("InputFile or String"),
            "crate::input_file::InputFile"
        );
        // Only the eagerly registered MessageOrBool exists.
        assert_eq!(ctx.enums.len(), 1);
    }

    #[test]
    fn unknown_composites_become_deduplicated_enums() {
        let mut ctx = ctx();
        let first = ctx.map_expr("Message or String");
        let second = ctx.map_expr("Message or String");
        assert_eq!(first, second);
        assert_eq!(first, "MessageOrString");
        // Pre-registered MessageOrBool plus this lazily added one.
        assert_eq!(ctx.enums.len(), 2);
        assert_eq!(ctx.enums[0].name, "MessageOrBool");
        assert_eq!(ctx.enums[1].name, "MessageOrString");
    }

    #[test]
    fn markup_union_registers_under_its_own_name() {
        let mut ctx = CodegenContext::new(
            [
                "InlineKeyboardMarkup",
                "ReplyKeyboardMarkup",
                "ReplyKeyboardRemove",
                "ForceReply",
            ]
            .map(str::to_string),
        );
        let a = ctx.map_expr(
            "InlineKeyboardMarkup or ReplyKeyboardMarkup or ReplyKeyboardRemove or ForceReply",
        );
        let b = ctx.map_expr(
            "ForceReply or ReplyKeyboardRemove or ReplyKeyboardMarkup or InlineKeyboardMarkup",
        );
        assert_eq!(a, "ReplyMarkup");
        assert_eq!(b, "ReplyMarkup");
        assert_eq!(
            ctx.enums.iter().filter(|d| d.name == "ReplyMarkup").count(),
            1
        );
    }

    #[test]
    fn cyclic_fields_are_boxed_but_vec_fields_are_not() {
        let mut ctx = CodegenContext::new(["Message"].map(str::to_string));
        let types = vec![IrType {
            name: "Message".into(),
            anchor: "message".into(),
            description: String::new(),
            fields: vec![
                IrField {
                    name: "text".into(),
                    type_expr: "String".into(),
                    required: true,
                    description: String::new(),
                },
                IrField {
                    name: "reply_to_message".into(),
                    type_expr: "Message".into(),
                    required: false,
                    description: String::new(),
                },
                IrField {
                    name: "attachments".into(),
                    type_expr: "Array of Message".into(),
                    required: false,
                    description: String::new(),
                },
            ],
        }];
        ctx.compute_indirections(&types);
        assert!(ctx.box_fields.contains(&("Message".into(), "reply_to_message".into())));
        assert!(!ctx.box_fields.contains(&("Message".into(), "attachments".into())));
        assert!(!ctx.box_fields.contains(&("Message".into(), "text".into())));
    }

    #[test]
    fn idents_are_sanitized_with_keywords_last() {
        assert_eq!(sanitize_ident("message_thread_id"), "message_thread_id");
        assert_eq!(sanitize_ident("type"), "r#type");
        assert_eq!(sanitize_ident("1st_choice"), "_1st_choice");
    }
}
