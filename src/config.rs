use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub templates: HashMap<String, String>,
}

impl Config {
    fn config_path() -> PathBuf {
        let home: String = env::var("HOME").expect("$HOME is not set");
        let mut path: PathBuf = PathBuf::from(home);
        path.push(".config");
        path.push("seedly");
        fs::create_dir_all(&path).expect("Seedly config directory could not be created");
        path.push("seedly.toml");
        path
    }

    fn default() -> Self {
        let mut templates: HashMap<String, String> = HashMap::new();
        templates.insert(
            "example".to_string(),
            "/home/user/templates/example".to_string(),
        );

        Self { templates }
    }

    pub fn new() -> Self {
        let path: PathBuf = Self::config_path();

        if path.exists() {
            let contents: String =
                fs::read_to_string(&path).expect("seedly.toml could not be read");
            toml::from_str(&contents).expect("seedly.toml could not be parsed")
        } else {
            let cfg: Config = Self::default();
            let toml_str: String =
                toml::to_string_pretty(&cfg).expect("seedly.toml could not be serialized");
            fs::write(&path, toml_str).expect("seedly.toml could not be written");
            cfg
        }
    }

    pub fn save(&self) {
        let path: PathBuf = Self::config_path();
    
        let toml_str: String =
            toml::to_string_pretty(self).expect("seedly.toml could not be serialized");
    
        fs::write(&path, toml_str).expect("seedly.toml could not be written");
    }    
}
