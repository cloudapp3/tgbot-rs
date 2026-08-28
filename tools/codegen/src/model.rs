//! IR data model — mirrors `cmd/apigen/ir.go` (`ir_version` 1).

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct IrSchema {
    #[serde(default)]
    pub ir_version: u32,
    pub api_version: String,
    #[serde(default)]
    pub api_version_date: String,
    #[serde(default)]
    pub types: Vec<IrType>,
    #[serde(default)]
    pub methods: Vec<IrMethod>,
    #[serde(default)]
    pub union_roots: Vec<IrUnion>,
}

#[derive(Debug, Deserialize)]
pub struct IrType {
    pub name: String,
    #[serde(default)]
    pub anchor: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub fields: Vec<IrField>,
}

#[derive(Debug, Deserialize)]
pub struct IrMethod {
    pub name: String,
    #[serde(default)]
    pub anchor: String,
    #[serde(default)]
    pub description: String,
    pub returns: String,
    #[serde(default)]
    pub params: Vec<IrField>,
}

#[derive(Debug, Deserialize)]
pub struct IrField {
    pub name: String,
    #[serde(rename = "type_expr")]
    pub type_expr: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct IrUnion {
    pub root: String,
    #[serde(default)]
    pub subtypes: Vec<String>,
}
