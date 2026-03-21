use std::fs;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: cargo run -- <path> [--dry-run]");
        return;
    }

    let path = &args[1]; 
    let dry_run = args.contains(&"--dry-run".to_string());

    read_directory(path, dry_run);
}

fn read_directory(path: &str, dry_run: bool) {
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(e) => {
            println!("Failed to read the directory {:?}", e);
            return;
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                println!("Error reading the entry {:?}", e);
                continue;
            }
        };

        let path = entry.path();

        if path.is_dir() {
            continue;
        }

        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => continue,
        };

        let ext = match path.extension().and_then(|e| e.to_str()) {
            Some(e) => e.to_lowercase(),
            None => {
                println!("{} -> no extension", name);
                continue;
            }
        };

        let category = get_categories(&ext);

        let parent = match path.parent() {
            Some(p) => p,
            None => continue,
        };

        let dest_dir = parent.join(category);
        let dest_path = dest_dir.join(name);

        if dry_run {
            println!("Would move {} -> {}", name, category);
            continue;
        }

        if let Err(e) = fs::create_dir_all(&dest_dir) {
            println!("Failed to create directory {:?}", e);
            continue;
        }

        if let Err(e) = fs::rename(&path, &dest_path) {
            println!("Failed to move file {:?}", e);
            continue;
        }

        println!("Moved {} -> {}", name, category);
    }
}

fn get_categories(ext: &str) -> &str {
    match ext {
        "jpg" | "jpeg" | "png" | "gif" | "webp" => "images",
        "mp4" | "mkv" | "avi" => "videos",
        "pdf" | "xlsx" | "doc" | "csv" => "documents",
        "mp3" | "wav" => "audio",
        _ => "others",
    }
}
