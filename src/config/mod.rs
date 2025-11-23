use anyhow::Result;
use dirs::home_dir;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Config {
    pub recipe_sources: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            recipe_sources: vec![],
        }
    }
}

pub fn get_lpm_dir() -> Result<PathBuf> {
    let home = home_dir().ok_or_else(|| anyhow::anyhow!("Could not find home directory"))?;
    Ok(home.join(".lpm"))
}

pub fn ensure_lpm_dirs() -> Result<()> {
    let lpm_dir = get_lpm_dir()?;
    let dirs = ["bin", "packages", "recipes", "cache", "db", "logs"];

    for dir in dirs.iter() {
        let path = lpm_dir.join(dir);
        std::fs::create_dir_all(&path)?;
    }

    Ok(())
}

#[allow(dead_code)]
pub fn get_config_path() -> Result<PathBuf> {
    Ok(get_lpm_dir()?.join("config.toml"))
}

#[allow(dead_code)]
pub fn load_config() -> Result<Config> {
    let config_path = get_config_path()?;

    if !config_path.exists() {
        let config = Config::default();
        save_config(&config)?;
        return Ok(config);
    }

    let content = std::fs::read_to_string(&config_path)?;
    let config: Config = toml::from_str(&content)?;
    Ok(config)
}

#[allow(dead_code)]
pub fn save_config(config: &Config) -> Result<()> {
    let config_path = get_config_path()?;
    let content = toml::to_string_pretty(config)?;
    std::fs::write(&config_path, content)?;
    Ok(())
}

