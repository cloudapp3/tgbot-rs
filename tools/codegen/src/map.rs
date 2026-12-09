//! Naming sanitation and docs-style type-expression mapping.
//!
//! Expressions such as `"Integer or String"` or `"Array of PhotoSize"` are
//! resolved against the IR type set; composite expressions become deduplicated
//! union enums (`EnumDef`) collected in [`CodegenContext::enums`].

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

/// Documented prose-only placeholder types hand-maintained in `crates/core`.
pub const MANUAL_SUPPRESSED_TYPES: [&str; 1] = ["InputFile"];

/// IR schema version this emitter understands.
pub const SUPPORTED_IR_VERSION: u32 = 1;

/// Deserialization strategy computed for a union enum from IR field metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnionDispatch {
    /// Shape-disjoint `#[serde(untagged)]` (variants ordered so required-field
    /// supersets precede subsets).
    Untagged,
    /// Common required string discriminator field (`"type"`, `"status"`,
    /// `"source"`) carrying documented constant literals on every member.
    StringTag {
        field: String,
        branches: Vec<TagBranch>,
    },
    /// Integer discriminator field where specific constant values route to
    /// specialized members and all other values fall through to `fallback_member`
    /// (e.g. `MaybeInaccessibleMessage` switching on `date == 0`).
    IntFieldFallback {
        field: String,
        cases: Vec<(i64, String)>,
        fallback_member: String,
    },
}

/// One string-literal match arm in [`UnionDispatch::StringTag`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagBranch {
    pub tag_value: String,
    /// Secondary `(distinguishing_required_field, member_type)` checks when
    /// multiple members share `tag_value` (such as cached vs URL `InlineQueryResult`).
    pub guards: Vec<(String, String)>,
    pub fallback_member: String,
}

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    /// Rust-side member references in emit order.
    pub members: Vec<String>,
    /// Human note about provenance for the emitted comment.
    pub origin: &'static str,
    /// Deserialization dispatch strategy computed after prepass.
    pub dispatch: UnionDispatch,
}

pub struct CodegenContext {
    pub known_types: BTreeSet<String>,
    pub enums: Vec<EnumDef>,
    signatures: HashMap<Vec<String>, String>,
    taken_names: BTreeSet<String>,
    /// (owner type, field name) pairs sitting on a type-reference cycle;
    /// rendered with `Box` indirection so the owning struct stays finite.
    pub box_fields: BTreeSet<(String, String)>,
    /// (enum name, member type) pairs whose payload estimate exceeds
    /// [`VARIANT_BOX_THRESHOLD`]; rendered as `Variant(Box<T>)` so unions of
    /// large structs (notably `Message`) do not blow up every embedder.
    pub box_variants: BTreeSet<(String, String)>,
    /// Fixpoint result: which structs can actually implement `Default`.
    struct_defaults: HashMap<String, bool>,
    /// Constant required string tag values per struct `(raw_field_name, literal)`,
    /// used to pre-populate valid wire tags in `Default` implementations.
    pub struct_tag_defaults: HashMap<String, Vec<(String, String)>>,
    /// Rendered field types per struct, reused by size estimation.
    mapped_fields: HashMap<String, Vec<(bool, String)>>,
    pub warnings: Vec<String>,
}

/// Union variants whose estimated payload reaches this many bytes are boxed.
/// Keeps the largest/smallest variant spread under clippy's 200-byte
/// `large_enum_variant` threshold and shrinks every stack embedder.
const VARIANT_BOX_THRESHOLD: u64 = 128;

impl CodegenContext {
    pub fn new(known_types: impl IntoIterator<Item = String>) -> Self {
        let mut known_types: BTreeSet<String> = known_types.into_iter().collect();
        for manual in MANUAL_SUPPRESSED_TYPES {
            known_types.remove(manual);
        }
        let mut ctx = Self {
            taken_names: known_types.clone(),
            known_types,
            enums: Vec::new(),
            signatures: HashMap::new(),
            box_fields: BTreeSet::new(),
            box_variants: BTreeSet::new(),
            struct_defaults: HashMap::new(),
            struct_tag_defaults: HashMap::new(),
            mapped_fields: HashMap::new(),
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
                dispatch: UnionDispatch::Untagged,
            });
        }
        ctx
    }

    /// Resolve one field's doc expression into its Rust type string, upgrading
    /// `"String"` fields whose prose explicitly documents `"attach://"` uploads
    /// (such as `InputMediaPhoto.media` or `InputSticker.sticker`) to `InputFile`.
    pub fn map_field_expr(&mut self, field: &crate::model::IrField) -> String {
        if field.type_expr.trim() == "String" && field.description.contains("attach://") {
            return "crate::input_file::InputFile".into();
        }
        self.map_expr(&field.type_expr)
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
            "InputFile" => "crate::input_file::InputFile".into(),
            // Registered eagerly in [`CodegenContext::new`].
            "MessageOrBool" => "MessageOrBool".into(),
            _ if self.known_types.contains(token)
                || self.enums.iter().any(|def| def.name == token) =>
            {
                token.into()
            }
            other => {
                let warning =
                    format!("unresolved type token {other:?}; fell back to serde_json::Value");
                if !self.warnings.contains(&warning) {
                    self.warnings.push(warning);
                }
                "serde_json::Value".into()
            }
        }
    }

    /// Get (or lazily register) a union enum covering these doc tokens.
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
            && MARKUP_MEMBERS
                .iter()
                .all(|m| doc_tokens.iter().any(|t| t == m))
        {
            let canonical = MARKUP_MEMBERS.map(str::to_string).to_vec();
            return self.ensure_named_enum("ReplyMarkup", &canonical, "documented union root");
        }
        // Reuse an already-registered union when the exact same set of members
        // appears in a different prose listing order, without conflating
        // distinct subsets (such as `sendMediaGroup` vs `InputRichMessageMedia`).
        let token_set: BTreeSet<&str> = doc_tokens.iter().map(String::as_str).collect();
        if token_set.len() == doc_tokens.len() {
            for (sig, existing_name) in &self.signatures {
                if sig.len() == doc_tokens.len()
                    && sig.iter().map(String::as_str).collect::<BTreeSet<_>>() == token_set
                {
                    return existing_name.clone();
                }
            }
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
            dispatch: UnionDispatch::Untagged,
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
        if let Some(existing) = self.signatures.get(doc_tokens) {
            return existing.clone();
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
            dispatch: UnionDispatch::Untagged,
        });
        name
    }

    /// Reserve `name` (or a close variant) for a description-derived root.
    pub fn reserve_union_root(&mut self, root: &str, subtypes: &[String]) -> String {
        if let Some(existing) = self.signatures.get(subtypes) {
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
            dispatch: UnionDispatch::Untagged,
        });
        name
    }

    /// Extract struct-level constant tag literals and compute a zero-shadowing
    /// [`UnionDispatch`] strategy for every registered enum.
    pub fn compute_union_dispatches(&mut self, types: &[IrType]) {
        let by_name: HashMap<&str, &IrType> = types.iter().map(|t| (t.name.as_str(), t)).collect();

        for spec in types {
            let mut tags = Vec::new();
            for field in &spec.fields {
                if field.required
                    && field.type_expr.trim() == "String"
                    && !field.description.contains("attach://")
                    && let Some(lit) = extract_tag_literal(&field.description)
                {
                    tags.push((field.name.clone(), lit));
                }
            }
            if !tags.is_empty() {
                self.struct_tag_defaults.insert(spec.name.clone(), tags);
            }
        }

        let mut warnings = Vec::new();
        for def in &mut self.enums {
            let member_specs: Option<Vec<&IrType>> = def
                .members
                .iter()
                .map(|m| by_name.get(m.as_str()).copied())
                .collect();

            let Some(specs) = member_specs else {
                // Primitive-containing composites (e.g. `MessageOrBool`) rely on
                // JSON value-kind disjointness and stay untagged.
                def.dispatch = UnionDispatch::Untagged;
                continue;
            };

            if let Some(dispatch) = detect_string_tag_dispatch(&def.name, &specs, &mut warnings) {
                def.dispatch = dispatch;
                continue;
            }

            if let Some(dispatch) = detect_int_fallback_dispatch(&specs) {
                def.dispatch = dispatch;
                continue;
            }

            order_untagged_members(&def.name, &mut def.members, &by_name, &mut warnings);
            def.dispatch = UnionDispatch::Untagged;
        }
        self.warnings.extend(warnings);
    }

    /// Fixpoint over the type graph: a struct implements `Default` only when
    /// every required field's type can also supply one (structs transitively,
    /// enums/ChatId/InputFile never). Called once after the mapping prepass.
    pub fn finalize_defaults(&mut self, types: &[IrType]) {
        // Map every field type once; the fixpoint loop below only reads strings.
        let mut mapped: Vec<(String, Vec<(bool, String)>)> = Vec::with_capacity(types.len());
        for spec in types {
            let fields = spec
                .fields
                .iter()
                .map(|f| (f.required, self.map_field_expr(f)))
                .collect();
            mapped.push((spec.name.clone(), fields));
        }
        self.mapped_fields = mapped
            .iter()
            .map(|(name, fields)| (name.clone(), fields.clone()))
            .collect();

        // Optimistically assume every struct implements `Default`, then
        // repeatedly demote structs with a blocking required field.
        let mut defaults: HashMap<String, bool> = mapped
            .iter()
            .map(|(name, _)| (name.clone(), true))
            .collect();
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

    /// Decide which union variants render as `Variant(Box<T>)`. Runs after
    /// [`Self::finalize_defaults`] (needs mapped fields) and
    /// [`Self::compute_indirections`] (needs cycle boxing, which shrinks
    /// recursive types to their boxed size).
    pub fn compute_variant_boxing(&mut self) {
        let defs = self.enums.clone();
        for def in &defs {
            for member in &def.members {
                if self.type_size(member, &mut BTreeSet::new()) >= VARIANT_BOX_THRESHOLD {
                    self.box_variants.insert((def.name.clone(), member.clone()));
                }
            }
        }
    }

    /// Rough stack-size estimate for a rendered Rust type. Only used to rank
    /// union variants, so precision beyond the threshold does not matter.
    fn type_size(&self, ty: &str, progress: &mut BTreeSet<String>) -> u64 {
        if let Some(inner) = ty.strip_prefix("Option<") {
            let inner = inner.strip_suffix('>').unwrap_or(inner);
            return 8 + self.type_size(inner, progress);
        }
        if let Some(inner) = ty.strip_prefix("Box<") {
            let inner = inner.strip_suffix('>').unwrap_or(inner);
            let _ = self.type_size(inner, progress); // still recurse to bound cycles
            return 8;
        }
        if ty.starts_with("Vec<") {
            return 24;
        }
        match ty {
            "i64" | "f64" => 8,
            "bool" => 1,
            "String" => 24,
            "serde_json::Value" => 32,
            "crate::chat_id::ChatId" => 32,
            "crate::input_file::InputFile" => 40,
            name => {
                if !progress.insert(name.to_owned()) {
                    return 8; // cycle: the box_fields pass will have boxed a link
                }
                if let Some(fields) = self.mapped_fields.get(name) {
                    return fields
                        .iter()
                        .map(|(required, rust_ty)| {
                            if *required {
                                self.type_size(rust_ty, progress)
                            } else {
                                8 + self.type_size(rust_ty, progress)
                            }
                        })
                        .sum();
                }
                if let Some(def) = self.enums.iter().find(|def| def.name == name) {
                    return 8 + def
                        .members
                        .iter()
                        .map(|member| {
                            if self
                                .box_variants
                                .contains(&(name.to_owned(), member.clone()))
                            {
                                8
                            } else {
                                self.type_size(member, progress)
                            }
                        })
                        .max()
                        .unwrap_or(0);
                }
                8 // unknown / external type
            }
        }
    }

    /// Whether a struct field of this rendered type has a `Default` impl.
    pub fn type_has_default(&self, rust_ty: &str) -> bool {
        self.defaultable(rust_ty, &self.struct_defaults)
    }

    fn defaultable(&self, rust_ty: &str, defaults: &HashMap<String, bool>) -> bool {
        if rust_ty.starts_with("Vec<") {
            return true; // Vec<T> supplies Default for any T
        }
        match rust_ty {
            "i64"
            | "f64"
            | "bool"
            | "String"
            | "serde_json::Value"
            | "crate::input_file::InputFile" => true,
            "crate::chat_id::ChatId" => false,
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
            if MANUAL_SUPPRESSED_TYPES.contains(&name.as_str()) {
                self.known_types.remove(name);
            }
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
                    succs
                        .entry(def.name.clone())
                        .or_default()
                        .push(member.clone());
                }
            }
        }

        for (owner, field, target) in struct_fields {
            if target == owner || reaches(&succs, &target, &owner) {
                self.box_fields.insert((owner, field));
            }
        }
        // Rebuild remaining inline edges after struct-side boxing; only cycles
        // surviving without a boxed struct link (pure enum-to-enum cycles) warn.
        let mut unboxed_succs: HashMap<String, Vec<String>> = HashMap::new();
        for spec in types {
            for field in &spec.fields {
                if self
                    .box_fields
                    .contains(&(spec.name.clone(), field.name.clone()))
                {
                    continue;
                }
                if let Some(target) = self.direct_type_ref(&field.type_expr) {
                    unboxed_succs
                        .entry(spec.name.clone())
                        .or_default()
                        .push(target);
                }
            }
        }
        for (enum_name, member) in &enum_edges {
            unboxed_succs
                .entry(enum_name.clone())
                .or_default()
                .push(member.clone());
        }
        for (enum_name, member) in enum_edges {
            if member == enum_name || reaches(&unboxed_succs, &member, &enum_name) {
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

/// Extract a documented constant wire literal (e.g. `always “solid”` or
/// `must be all_private_chats`) from a field description.
pub fn extract_tag_literal(desc: &str) -> Option<String> {
    let lower = desc.to_ascii_lowercase();
    for needle in ["always ", "must be "] {
        let mut search_from = 0;
        while let Some(rel) = lower[search_from..].find(needle) {
            let idx = search_from + rel + needle.len();
            search_from = idx;
            // `needle` is pure ASCII, and `to_ascii_lowercase` preserves UTF-8
            // byte offsets across every multi-byte sequence in `desc`.
            let rest = desc[idx..].trim_start();
            let mut chars = rest.chars();
            let Some(first) = chars.next() else {
                continue;
            };
            let (quoted, body) = if matches!(first, '"' | '\'' | '“' | '‘' | '`') {
                (true, chars.as_str())
            } else {
                (false, rest)
            };
            let token_len: usize = body
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
                .map(char::len_utf8)
                .sum();
            if token_len == 0 {
                continue;
            }
            let token = &body[..token_len];
            let after = &body[token_len..];
            if quoted {
                if after
                    .chars()
                    .next()
                    .is_some_and(|c| matches!(c, '"' | '\'' | '”' | '’' | '`'))
                {
                    return Some(token.to_owned());
                }
            } else if after.trim().is_empty() || after.starts_with(['.', ',', ';']) {
                return Some(token.to_owned());
            }
        }
    }
    None
}

/// Detect a common required `String` discriminator field across `specs`.
fn detect_string_tag_dispatch(
    enum_name: &str,
    specs: &[&IrType],
    warnings: &mut Vec<String>,
) -> Option<UnionDispatch> {
    let first = specs.first()?;
    for candidate in &first.fields {
        if !candidate.required || candidate.type_expr.trim() != "String" {
            continue;
        }
        let field_name = &candidate.name;
        let mut tagged_members: Vec<(String, &IrType)> = Vec::with_capacity(specs.len());
        let mut all_have_literal = true;
        for spec in specs {
            let Some(field) = spec
                .fields
                .iter()
                .find(|f| f.required && f.name == *field_name && f.type_expr.trim() == "String")
            else {
                all_have_literal = false;
                break;
            };
            let Some(lit) = extract_tag_literal(&field.description) else {
                all_have_literal = false;
                break;
            };
            tagged_members.push((lit, *spec));
        }
        if !all_have_literal {
            continue;
        }

        // Preserve declaration order of first appearance for each tag value.
        let mut groups: Vec<(String, Vec<&IrType>)> = Vec::new();
        for (lit, spec) in tagged_members {
            if let Some((_, bucket)) = groups.iter_mut().find(|(k, _)| *k == lit) {
                bucket.push(spec);
            } else {
                groups.push((lit, vec![spec]));
            }
        }

        let mut branches = Vec::with_capacity(groups.len());
        let mut disambiguated = true;
        for (tag_value, group) in groups {
            if group.len() == 1 {
                branches.push(TagBranch {
                    tag_value,
                    guards: Vec::new(),
                    fallback_member: group[0].name.clone(),
                });
                continue;
            }
            let mut guards = Vec::with_capacity(group.len() - 1);
            for (idx, current) in group[..group.len() - 1].iter().enumerate() {
                let later = &group[idx + 1..];
                let unique_key = current.fields.iter().find(|f| {
                    f.required
                        && f.name != *field_name
                        && later
                            .iter()
                            .all(|other| !other.fields.iter().any(|of| of.name == f.name))
                });
                match unique_key {
                    Some(key) => guards.push((key.name.clone(), current.name.clone())),
                    None => {
                        warnings.push(format!(
                            "union {enum_name} shares tag `{tag_value}` on `{field_name}` without a unique required field on {}",
                            current.name
                        ));
                        disambiguated = false;
                        break;
                    }
                }
            }
            if !disambiguated {
                break;
            }
            branches.push(TagBranch {
                tag_value,
                guards,
                fallback_member: group.last().unwrap().name.clone(),
            });
        }

        if disambiguated {
            return Some(UnionDispatch::StringTag {
                field: field_name.clone(),
                branches,
            });
        }
    }
    None
}

/// Detect an integer discriminator field where specialized members specify a
/// constant integer literal (e.g. `InaccessibleMessage.date` -> `Always 0`)
/// and exactly one general member acts as fallback (`Message`).
fn detect_int_fallback_dispatch(specs: &[&IrType]) -> Option<UnionDispatch> {
    if specs.len() < 2 {
        return None;
    }
    let first = specs[0];
    for candidate in &first.fields {
        if !candidate.required || candidate.type_expr.trim() != "Integer" {
            continue;
        }
        let field_name = &candidate.name;
        let mut cases = Vec::new();
        let mut fallbacks = Vec::new();
        let mut all_have_field = true;
        for spec in specs {
            let Some(field) = spec
                .fields
                .iter()
                .find(|f| f.required && f.name == *field_name && f.type_expr.trim() == "Integer")
            else {
                all_have_field = false;
                break;
            };
            match extract_tag_literal(&field.description).and_then(|s| s.parse::<i64>().ok()) {
                Some(val) => cases.push((val, spec.name.clone())),
                None => fallbacks.push(spec.name.clone()),
            }
        }
        if all_have_field && !cases.is_empty() && fallbacks.len() == 1 {
            return Some(UnionDispatch::IntFieldFallback {
                field: field_name.clone(),
                cases,
                fallback_member: fallbacks.pop().unwrap(),
            });
        }
    }
    None
}

/// True when `early`'s required fields are all accepted by `late` with matching
/// type expressions, causing `#[serde(untagged)]` to pick `early` for `late` payloads.
fn struct_shadows(early: &IrType, late: &IrType) -> bool {
    early.fields.iter().filter(|f| f.required).all(|req| {
        late.fields
            .iter()
            .any(|lf| lf.name == req.name && lf.type_expr.trim() == req.type_expr.trim())
    })
}

/// Reorder untagged struct unions so strictly more-specific required-field
/// supersets are attempted before their subsets (e.g. `Venue` before `Location`).
fn order_untagged_members(
    enum_name: &str,
    members: &mut Vec<String>,
    by_name: &HashMap<&str, &IrType>,
    warnings: &mut Vec<String>,
) {
    let cap = members.len().saturating_mul(members.len());
    for _ in 0..cap {
        let mut moved = false;
        'outer: for i in 0..members.len() {
            for j in (i + 1)..members.len() {
                let (Some(a), Some(b)) = (
                    by_name.get(members[i].as_str()),
                    by_name.get(members[j].as_str()),
                ) else {
                    continue;
                };
                if struct_shadows(a, b) && !struct_shadows(b, a) {
                    let specific = members.remove(j);
                    members.insert(i, specific);
                    moved = true;
                    break 'outer;
                }
            }
        }
        if !moved {
            break;
        }
    }

    for i in 0..members.len() {
        for j in (i + 1)..members.len() {
            if let (Some(a), Some(b)) = (
                by_name.get(members[i].as_str()),
                by_name.get(members[j].as_str()),
            ) && struct_shadows(a, b)
            {
                warnings.push(format!(
                    "untagged union {enum_name} still has {} shadowing {}",
                    a.name, b.name
                ));
            }
        }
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
        CodegenContext::new(["Message", "PhotoSize", "InputFile"].map(str::to_string))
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
    fn semantic_aliases_and_bare_input_file_win_over_placeholder_structs() {
        let mut ctx = ctx();
        assert_eq!(ctx.map_expr("Integer or String"), "crate::chat_id::ChatId");
        assert_eq!(
            ctx.map_expr("InputFile or String"),
            "crate::input_file::InputFile"
        );
        assert_eq!(ctx.map_expr("InputFile"), "crate::input_file::InputFile");
        assert!(!ctx.known_types.contains("InputFile"));
        // Only the eagerly registered MessageOrBool exists.
        assert_eq!(ctx.enums.len(), 1);
    }

    #[test]
    fn distinct_input_media_subsets_do_not_collapse_into_input_media() {
        let mut ctx = CodegenContext::new(
            [
                "InputMediaAnimation",
                "InputMediaAudio",
                "InputMediaDocument",
                "InputMediaLivePhoto",
                "InputMediaPhoto",
                "InputMediaVideo",
                "InputMediaVoiceNote",
            ]
            .map(str::to_string),
        );
        ctx.reserve_union_root(
            "InputMedia",
            &[
                "InputMediaAnimation",
                "InputMediaAudio",
                "InputMediaDocument",
                "InputMediaLivePhoto",
                "InputMediaPhoto",
                "InputMediaVideo",
            ]
            .map(str::to_string),
        );
        let rich = ctx.map_expr(
            "InputMediaAnimation or InputMediaAudio or InputMediaDocument or InputMediaPhoto or InputMediaVideo or InputMediaVoiceNote",
        );
        let group = ctx.map_expr(
            "InputMediaAudio , InputMediaDocument , InputMediaLivePhoto , InputMediaPhoto and InputMediaVideo",
        );
        assert_ne!(rich, "InputMedia");
        assert_ne!(group, "InputMedia");
        assert_ne!(rich, group);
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
    fn tag_literals_extract_cleanly_without_prose_false_positives() {
        assert_eq!(
            extract_tag_literal("Type of the background fill, always “solid”"),
            Some("solid".into())
        );
        assert_eq!(
            extract_tag_literal("Scope type, must be all_private_chats"),
            Some("all_private_chats".into())
        );
        assert_eq!(
            extract_tag_literal("Always 0. The field can be used to differentiate..."),
            Some("0".into())
        );
        assert_eq!(extract_tag_literal("Photo must be in JPEG format."), None);
        assert_eq!(
            extract_tag_literal("Format must be one of “static”, “animated”"),
            None
        );
    }

    #[test]
    fn union_dispatch_resolves_tags_and_reorders_untagged_supersets() {
        let mut ctx = CodegenContext::new(
            [
                "Message",
                "ScopeDefault",
                "ScopeChat",
                "LocContent",
                "VenueContent",
            ]
            .map(str::to_string),
        );
        ctx.reserve_union_root("Scope", &["ScopeDefault", "ScopeChat"].map(str::to_string));
        ctx.reserve_union_root(
            "Content",
            &["LocContent", "VenueContent"].map(str::to_string),
        );
        let types = vec![
            IrType {
                name: "ScopeDefault".into(),
                anchor: String::new(),
                description: String::new(),
                fields: vec![IrField {
                    name: "type".into(),
                    type_expr: "String".into(),
                    required: true,
                    description: "Scope type, must be default".into(),
                }],
            },
            IrType {
                name: "ScopeChat".into(),
                anchor: String::new(),
                description: String::new(),
                fields: vec![
                    IrField {
                        name: "type".into(),
                        type_expr: "String".into(),
                        required: true,
                        description: "Scope type, must be chat".into(),
                    },
                    IrField {
                        name: "chat_id".into(),
                        type_expr: "Integer".into(),
                        required: true,
                        description: String::new(),
                    },
                ],
            },
            IrType {
                name: "LocContent".into(),
                anchor: String::new(),
                description: String::new(),
                fields: vec![IrField {
                    name: "latitude".into(),
                    type_expr: "Float".into(),
                    required: true,
                    description: String::new(),
                }],
            },
            IrType {
                name: "VenueContent".into(),
                anchor: String::new(),
                description: String::new(),
                fields: vec![
                    IrField {
                        name: "latitude".into(),
                        type_expr: "Float".into(),
                        required: true,
                        description: String::new(),
                    },
                    IrField {
                        name: "title".into(),
                        type_expr: "String".into(),
                        required: true,
                        description: String::new(),
                    },
                ],
            },
        ];

        ctx.compute_union_dispatches(&types);
        assert!(ctx.warnings.is_empty());

        let scope = ctx.enums.iter().find(|e| e.name == "Scope").unwrap();
        assert!(matches!(
            &scope.dispatch,
            UnionDispatch::StringTag { field, branches }
                if field == "type" && branches.len() == 2
        ));

        let content = ctx.enums.iter().find(|e| e.name == "Content").unwrap();
        assert_eq!(content.dispatch, UnionDispatch::Untagged);
        assert_eq!(content.members, vec!["VenueContent", "LocContent"]);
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
        ctx.finalize_defaults(&types);
        assert!(
            ctx.box_fields
                .contains(&("Message".into(), "reply_to_message".into()))
        );
        assert!(
            !ctx.box_fields
                .contains(&("Message".into(), "attachments".into()))
        );
        assert!(!ctx.box_fields.contains(&("Message".into(), "text".into())));
    }

    #[test]
    fn large_union_members_are_boxed_small_ones_are_not() {
        let mut ctx = CodegenContext::new(["Message", "PhotoSize", "Tiny"].map(str::to_string));
        let types = vec![
            IrType {
                name: "Message".into(),
                anchor: "message".into(),
                description: String::new(),
                // ~8 * 20 bytes of optional scalars: well past the threshold.
                fields: (0..20)
                    .map(|i| IrField {
                        name: format!("field{i}"),
                        type_expr: "Integer".into(),
                        required: false,
                        description: String::new(),
                    })
                    .collect(),
            },
            IrType {
                name: "PhotoSize".into(),
                anchor: "photosize".into(),
                description: String::new(),
                fields: vec![
                    IrField {
                        name: "file_id".into(),
                        type_expr: "String".into(),
                        required: true,
                        description: String::new(),
                    },
                    IrField {
                        name: "width".into(),
                        type_expr: "Integer".into(),
                        required: true,
                        description: String::new(),
                    },
                ],
            },
            IrType {
                name: "Tiny".into(),
                anchor: "tiny".into(),
                description: String::new(),
                fields: vec![IrField {
                    name: "flag".into(),
                    type_expr: "Boolean".into(),
                    required: true,
                    description: String::new(),
                }],
            },
        ];
        ctx.finalize_defaults(&types);
        // Register a union covering all three members.
        ctx.enum_for(
            &["Message", "PhotoSize", "Tiny"].map(str::to_string),
            "parameter expression",
        );
        ctx.compute_variant_boxing();

        let union = ctx.enums.last().unwrap();
        assert_eq!(union.name, "MessageUnion");
        assert!(
            ctx.box_variants
                .contains(&("MessageUnion".into(), "Message".into()))
        );
        assert!(
            !ctx.box_variants
                .contains(&("MessageUnion".into(), "PhotoSize".into()))
        );
        assert!(
            !ctx.box_variants
                .contains(&("MessageUnion".into(), "Tiny".into()))
        );
    }

    #[test]
    fn attach_protocol_string_fields_upgrade_to_input_file() {
        let mut ctx = ctx();
        let attach_field = IrField {
            name: "media".into(),
            type_expr: "String".into(),
            required: true,
            description: "Pass file_id, URL, or “attach://<file_attach_name>” to upload.".into(),
        };
        let plain_field = IrField {
            name: "caption".into(),
            type_expr: "String".into(),
            required: false,
            description: "Media caption, 0-1024 characters.".into(),
        };
        assert_eq!(
            ctx.map_field_expr(&attach_field),
            "crate::input_file::InputFile"
        );
        assert_eq!(ctx.map_field_expr(&plain_field), "String");
    }

    #[test]
    fn idents_are_sanitized_with_keywords_last() {
        assert_eq!(sanitize_ident("message_thread_id"), "message_thread_id");
        assert_eq!(sanitize_ident("type"), "r#type");
        assert_eq!(sanitize_ident("1st_choice"), "_1st_choice");
    }
}
