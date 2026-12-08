//! Rust emitter entry point: read an apigen IR JSON file and render
//! `types.rs` / `methods.rs` into the core crate's src directory.
//!
//! Usage: cargo run -p codegen -- <ir.json> <output-dir>

mod emit;
mod map;
mod model;

use std::collections::BTreeSet;

use map::{CodegenContext, MANUAL_SUPPRESSED_TYPES};
use model::IrSchema;

fn main() {
    let mut args = std::env::args().skip(1);
    let ir_path = args.next().unwrap_or_else(|| usage());
    let out_dir = args.next().unwrap_or_else(|| usage());

    let raw = std::fs::read_to_string(&ir_path)
        .unwrap_or_else(|err| die(format!("read {ir_path}: {err}")));
    let ir: IrSchema =
        serde_json::from_str(&raw).unwrap_or_else(|err| die(format!("parse IR: {err}")));
    if ir.ir_version != map::SUPPORTED_IR_VERSION {
        die(format!(
            "unsupported IR version {} (want {})",
            ir.ir_version,
            map::SUPPORTED_IR_VERSION
        ));
    }
    if ir.types.is_empty() || ir.methods.is_empty() {
        die("IR contains no types or no methods");
    }

    // Docs pages that describe a union (or a hand-maintained helper such as
    // `InputFile`) but declare no wire fields of their own: suppress the empty
    // placeholder struct so the union enum or manual type owns the clean name.
    let union_roots: BTreeSet<&str> = ir.union_roots.iter().map(|u| u.root.as_str()).collect();
    let mut suppressed: BTreeSet<String> = ir
        .types
        .iter()
        .filter(|t| t.fields.is_empty() && union_roots.contains(t.name.as_str()))
        .map(|t| t.name.clone())
        .collect();
    for manual in MANUAL_SUPPRESSED_TYPES {
        suppressed.insert((*manual).to_owned());
    }

    let mut ctx = CodegenContext::new(ir.types.iter().map(|t| t.name.clone()));
    ctx.release_names(&suppressed);

    // Description-derived roots register first so expression-driven enums
    // deduplicate against them through the shared signature table.
    for union in &ir.union_roots {
        ctx.reserve_union_root(&union.root, &union.subtypes);
    }

    // Mapping prepass: enumerate every expression once up front so that all
    // lazily registered enums exist before either module renders.
    for spec in &ir.types {
        if suppressed.contains(&spec.name) {
            continue;
        }
        for field in &spec.fields {
            drop(ctx.map_expr(&field.type_expr));
        }
    }
    for method in &ir.methods {
        for param in &method.params {
            drop(ctx.map_expr(&param.type_expr));
        }
        ctx.map_expr(&method.returns);
    }
    ctx.compute_union_dispatches(&ir.types);
    ctx.compute_indirections(&ir.types);
    ctx.finalize_defaults(&ir.types);
    ctx.compute_variant_boxing();

    let types_rs = emit::render_types(&ir, &mut ctx, &suppressed);
    let methods_rs = emit::render_methods(&ir, &mut ctx);

    std::fs::create_dir_all(&out_dir).unwrap_or_else(|err| die(format!("create {out_dir}: {err}")));
    let types_path = format!("{out_dir}/types.rs");
    let methods_path = format!("{out_dir}/methods.rs");
    std::fs::write(&types_path, types_rs)
        .unwrap_or_else(|err| die(format!("write {types_path}: {err}")));
    std::fs::write(&methods_path, methods_rs)
        .unwrap_or_else(|err| die(format!("write {methods_path}: {err}")));
    // Canonicalize formatting with the same rustfmt that `cargo fmt --check`
    // (CI) runs, so regenerated output is always byte-stable and diff-clean.
    run_rustfmt(&[&types_path, &methods_path]);

    println!(
        "{} · IR v{} · {} types + {} enums -> {}; {} methods -> {}",
        ir.api_version,
        ir.ir_version,
        ir.types.len() - suppressed.len(),
        ctx.enums.len(),
        types_path,
        ir.methods.len(),
        methods_path
    );
    println!(
        "suppressed {} placeholder structs; boxed {} cycle-breaking fields",
        suppressed.len(),
        ctx.box_fields.len()
    );
    if ctx.warnings.is_empty() {
        println!("no mapping warnings");
    } else {
        eprintln!("mapping warnings ({}):", ctx.warnings.len());
        for warning in &ctx.warnings {
            eprintln!("  - {warning}");
        }
        std::process::exit(1);
    }
}

/// Format generated files in place with `rustfmt` from the active toolchain.
fn run_rustfmt(paths: &[&str]) {
    let status = std::process::Command::new("rustfmt")
        .arg("--edition")
        .arg("2024")
        .args(paths)
        .status()
        .unwrap_or_else(|err| {
            die(format!(
                "spawn rustfmt: {err} (is a Rust toolchain on PATH?)"
            ))
        });
    if !status.success() {
        die("rustfmt failed on the generated output");
    }
}

fn usage() -> ! {
    eprintln!("usage: cargo run -p codegen -- <ir.json> <output-dir>");
    std::process::exit(2);
}

fn die(message: impl std::fmt::Display) -> ! {
    eprintln!("codegen: {message}");
    std::process::exit(1);
}
