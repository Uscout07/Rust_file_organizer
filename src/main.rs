use std::fs;
fn main() {
    let path = "/mnt/c/Users/pantu/OneDrive/Desktop/Udit/Projects/SIH_2025";
    let enteries = match fs::read_dir(path) {
        Ok(enteries) => enteries,
        Err(e) => {
            println!("Failed to read directory: {:?}", e);
            return;
        }
    };
    for entry in enteries {
        let entry = match entry{
                Ok(e)=>e,
                Err(e)=>{
                    println!("Error reading the entery {:?}", e);
                    continue;
                }
     };
    
        let path = entry.path();
        
        let name = match path.file_name().and_then(|n| n.to_str()){
            Some(n)=> n,
            None => {
                println!("Invalid file name");
                continue;
            } 
        };

        let ext = match path.extension().and_then(|e| e.to_str()){
            Some(e) => e.to_lowercase(),
            None => {
                println!("{} -> no extension", name);
                continue;
            }
        };

        let category = get_categories(&ext);
        
        println!("{} name, {} category", name, category);
    }

    fn get_categories(ext : &str) -> &str{
        match ext{
            "jpg" | "jpeg" | "png" | "gif" | "webp" => "images",
            "mp4" | "mkv" | "avi" => "videos",
            "pdf" | "xlsx" | "doc" | "csv" => "documents",
            "mp3" | "wav" => "audio",
             _ => "others"
        }
    }

}
