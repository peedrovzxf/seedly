mod ansi;
mod config;

use std::env;
use std::path::PathBuf;
use std::fs;
use std::io;
use std::path::Path;

fn print_help() {
    let name: String = ansi::ANSI::gradient("seedly", (255, 255, 255), (0, 255, 0));

    println!("{} - A simple CLI tool for bootstrapping projects", name);
    println!();
    println!("Usage:");
    println!("  {} new <template> <project_path>", name);
    println!("  {} list", name);
    println!("  {} add <name> <path>", name);
    println!("  {} remove <name>", name);
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
        return;
    }

    let command: &str = args[1].as_str();
    let mut cfg: config::Config = config::Config::new();

    match command {
        "list" => {
            for (name, path) in &cfg.templates {
                println!("{}: {}", name, path);
            }
        }

        "new" => {
            if args.len() < 4 {
                println!("Usage: seedly new <template> <project_path>");
                return;
            }

            let template_name: &String = &args[2];
            let project_path: PathBuf = PathBuf::from(&args[3]);

            let template_path_str: &String = match cfg.templates.get(template_name) {
                Some(path) => path,
                None => {
                    println!("Template '{}' not found", template_name);
                    return;
                }
            };

            let template_path: PathBuf = PathBuf::from(template_path_str);

            if !template_path.exists() {
                println!("Template path does not exist: {}", template_path.display());
                return;
            }

            if project_path.exists() {
                println!("Project '{}' already exists", project_path.display());
                return;
            }

            println!(
                "Creating project '{}' from template '{}'",
                project_path.display(),
                template_name
            );

            std::fs::create_dir_all(&project_path)
                .expect("Failed to create project directory");

            copy_dir_all(&template_path, &project_path)
                .expect("Failed to copy template directory");

            println!("Project created successfully");
        }

        "add" => {
            if args.len() < 4 {
                println!("Usage: seedly add <name> <path>");
                return;
            }

            let name: &String = &args[2];
            let path: &String = &args[3];

            if cfg.templates.contains_key(name) {
                println!("Template '{}' already exists", name);
                return;
            }

            cfg.templates.insert(name.clone(), path.clone());
            cfg.save();

            println!("Template '{}' added successfully", name);
        }

        "remove" => {
            if args.len() < 3 {
                println!("Usage: seedly remove <name>");
                return;
            }

            let name: &String = &args[2];

            if cfg.templates.remove(name).is_none() {
                println!("Template '{}' not found", name);
                return;
            }

            cfg.save();
            println!("Template '{}' removed successfully", name);
        }

        _ => {
            println!("Unknown command '{}'\n", command);
            print_help();
        }
    }
}

fn copy_dir_all(src: &Path, dst: &Path) -> io::Result<()> {
    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;

        let new_src = entry.path();
        let new_dst = dst.join(entry.file_name());

        if file_type.is_dir() {
            copy_dir_all(&new_src, &new_dst)?;
        } else {
            fs::copy(&new_src, &new_dst)?;
        }
    }

    Ok(())
}
