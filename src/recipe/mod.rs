use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::config::get_lpm_dir;

#[derive(Debug, Serialize, Deserialize)]
pub struct Recipe {
    #[serde(rename = "package")]
    pub package_info: PackageInfo,
    #[serde(default)]
    pub dependencies: HashMap<String, String>,
    #[serde(default)]
    pub binary: BinaryConfig,
    #[serde(default)]
    pub symlinks: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct BinaryConfig {
    #[serde(rename = "macos-arm64", default)]
    pub macos_arm64: Option<BinarySource>,
    #[serde(rename = "macos-x86_64", default)]
    pub macos_x86_64: Option<BinarySource>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PackageInfo {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BinarySource {
    pub url: String,
    pub sha256: String,
}

pub fn load_recipe(name: &str) -> Result<Recipe> {
    let recipes_dir = get_lpm_dir()?.join("recipes");
    let recipe_path = recipes_dir.join(format!("{}.toml", name));

    if !recipe_path.exists() {
        anyhow::bail!("Recipe not found: {} (looked in {})", name, recipe_path.display());
    }

    let content = std::fs::read_to_string(&recipe_path)?;
    let recipe: Recipe = toml::from_str(&content)
        .map_err(|e| anyhow::anyhow!("Failed to parse recipe {}: {}", name, e))?;
    validate_recipe(&recipe)?;
    
    #[cfg(target_arch = "aarch64")]
    if recipe.binary.macos_arm64.is_none() {
        eprintln!("Warning: Recipe {} has no ARM64 binary defined", name);
    }
    #[cfg(target_arch = "x86_64")]
    if recipe.binary.macos_x86_64.is_none() {
        eprintln!("Warning: Recipe {} has no x86_64 binary defined", name);
    }
    
    Ok(recipe)
}

fn validate_recipe(recipe: &Recipe) -> Result<()> {
    if recipe.package_info.name.is_empty() {
        anyhow::bail!("Recipe package name cannot be empty");
    }
    if recipe.package_info.version.is_empty() {
        anyhow::bail!("Recipe version cannot be empty");
    }
    Ok(())
}

pub fn list_recipes() -> Result<Vec<String>> {
    let recipes_dir = get_lpm_dir()?.join("recipes");
    if !recipes_dir.exists() {
        return Ok(vec![]);
    }

    let mut recipes = Vec::new();
    for entry in std::fs::read_dir(&recipes_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                recipes.push(name.to_string());
            }
        }
    }
    Ok(recipes)
}

