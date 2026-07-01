use serde::Serialize;
use serde_json::json;
use std::collections::HashMap;
use std::fs::{self, File};
use std::path::Path;

#[derive(Serialize)]
struct FileInfo {
    filename: String,
    path: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Local data directory (where the script reads files on the system)
    let local_data_dir = "Data_PTI"; 
    
    // 2. Web URL prefix (kept 'src/' as requested to ensure website routing works)
    let web_url_prefix = "Data_PTI"; 
    let output_file = "file_list.json";
    
    // Data structure: Test Name -> Vehicle Name -> List of Files
    let mut tests_map: HashMap<String, HashMap<String, Vec<FileInfo>>> = HashMap::new();

    if !Path::new(local_data_dir).exists() {
        println!("Error: The directory '{}' was not found. Please check the path.", local_data_dir);
        return Ok(());
    }

    // Loop 1: Find all test folders dynamically (e.g., Test_04, Test_05)
    for test_entry in fs::read_dir(local_data_dir)? {
        let test_entry = test_entry?;
        let test_path = test_entry.path();

        if test_path.is_dir() {
            let test_folder = test_entry.file_name().into_string().unwrap_or_default();
            let mut vehicles_map = HashMap::new();

            // Loop 2: Find all vehicle folders inside each test folder
            for veh_entry in fs::read_dir(&test_path)? {
                let veh_entry = veh_entry?;
                let veh_path = veh_entry.path();

                if veh_path.is_dir() {
                    let vehicle_folder = veh_entry.file_name().into_string().unwrap_or_default();
                    let mut vehicle_files = Vec::new();

                    // Loop 3: Find Excel files inside the vehicle folder
                    for file_entry in fs::read_dir(&veh_path)? {
                        let file_entry = file_entry?;
                        let file_path = file_entry.path();

                        if file_path.extension().and_then(|s| s.to_str()) == Some("xlsx") {
                            let filename = file_entry.file_name().into_string().unwrap_or_default();
                            
                            // Create the correct web path: src/Data_PTI/Test_04/Fzg001...
                            let web_path = format!("{}/{}/{}/{}", web_url_prefix, test_folder, vehicle_folder, filename);

                            vehicle_files.push(FileInfo {
                                filename,
                                path: web_path,
                            });
                        }
                    }
                    
                    // Sort files alphabetically if any exist
                    if !vehicle_files.is_empty() {
                        vehicle_files.sort_by(|a, b| a.filename.cmp(&b.filename));
                        vehicles_map.insert(vehicle_folder, vehicle_files);
                    }
                }
            }
            
            // If the test folder contains any valid vehicle data, add it to the main map
            if !vehicles_map.is_empty() {
                tests_map.insert(test_folder, vehicles_map);
            }
        }
    }

    // HERE THE MAGIC HAPPENS:
    // The entire dynamic structure is automatically nested under 'pti_portal'
    let final_json = json!({
        "pti_portal": tests_map
    });

    // Write the output to file_list.json
    let file = File::create(output_file)?;
    serde_json::to_writer_pretty(file, &final_json)?;

    println!("Successfully generated! JSON saved in {}", output_file);

    Ok(())
}