use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeField {
    pub name: String,
    pub r#type: String,
    pub required: bool,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeDef {
    pub name: String,
    pub description: Option<String>,
    pub deps: Vec<String>,
    pub fields: Vec<TypeField>,
}

#[derive(Debug, Clone)]
pub struct TypeRegistry {
    types: HashMap<String, TypeDef>,
    core_names: HashSet<String>,
}

impl Default for TypeRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl TypeRegistry {
    pub fn new() -> Self {
        let mut core_names = HashSet::new();
        for n in [
            "core:blob",
            "core:text",
            "core:json",
            "core:bool",
            "core:int8",
            "core:int16",
            "core:int32",
            "core:int64",
            "core:uint8",
            "core:uint16",
            "core:uint32",
            "core:uint64",
            "core:float32",
            "core:float64",
            "core:array_dense",
            "core:image",
        ]
        .iter()
        {
            core_names.insert(n.to_string());
        }
        let mut types = HashMap::new();
        // minimal core type defs
        types.insert(
            "core:blob".to_string(),
            TypeDef {
                name: "core:blob".to_string(),
                description: Some("binary blob".to_string()),
                deps: vec![],
                fields: vec![
                    TypeField {
                        name: "length".to_string(),
                        r#type: "uint64".to_string(),
                        required: true,
                        description: None,
                    },
                    TypeField {
                        name: "sha256".to_string(),
                        r#type: "string".to_string(),
                        required: true,
                        description: None,
                    },
                ],
            },
        );
        types.insert(
            "core:image".to_string(),
            TypeDef {
                name: "core:image".to_string(),
                description: Some("image".to_string()),
                deps: vec!["core:blob".to_string()],
                fields: vec![
                    TypeField {
                        name: "mime_type".to_string(),
                        r#type: "string".to_string(),
                        required: true,
                        description: None,
                    },
                    TypeField {
                        name: "blob".to_string(),
                        r#type: "core:blob".to_string(),
                        required: true,
                        description: None,
                    },
                ],
            },
        );
        types.insert(
            "core:array_dense".to_string(),
            TypeDef {
                name: "core:array_dense".to_string(),
                description: Some("dense array".to_string()),
                deps: vec!["core:blob".to_string()],
                fields: vec![
                    TypeField {
                        name: "dtype".to_string(),
                        r#type: "string".to_string(),
                        required: true,
                        description: None,
                    },
                    TypeField {
                        name: "shape".to_string(),
                        r#type: "array".to_string(),
                        required: true,
                        description: None,
                    },
                    TypeField {
                        name: "blob".to_string(),
                        r#type: "core:blob".to_string(),
                        required: true,
                        description: None,
                    },
                ],
            },
        );
        Self { types, core_names }
    }

    pub fn register_plugin_type(&mut self, def: TypeDef) -> Result<(), String> {
        if !def.name.starts_with("plugin:") {
            return Err("plugin types must be namespaced plugin:<id>/<name>".to_string());
        }
        if self.types.contains_key(&def.name) {
            return Err("type already registered".to_string());
        }
        // validate deps exist
        for d in &def.deps {
            if !self.types.contains_key(d) {
                return Err(format!("unknown dep: {}", d));
            }
        }
        self.types.insert(def.name.clone(), def);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&TypeDef> {
        self.types.get(name)
    }

    pub fn is_core(&self, name: &str) -> bool {
        self.core_names.contains(name)
    }
}
