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
        println!("{:?}", path);

        match path.extension() {
            Some(ext) => {
                match ext.to_str() {
                    Some(ext_string)=>{
                        println!("{:?} -> {}", path.file_name(), ext_string);
                    }
                    None => {
                        println!("{:?} => invalid unicode extension", path.file_name())
                    }
                }
                
            }
            
            None => {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                println!("{} → no extension", name);
             }
           }

        }
    }

}
