use std::fs;
use std::path::Path;

pub fn return_pretty_file(file: &str) -> String {
    let mut output = String::new();

    for line in file.lines() {
        if let Some(rest) = line.strip_prefix('@') {
            let parts: Vec<&str> = rest.split_whitespace().collect();

            match parts.as_slice() {
                ["include", filename] if filename.ends_with(".kiln") => {
                    match fs::read_to_string(Path::new(filename)) {
                        Ok(included_content) => {
                            let processed = return_pretty_file(&included_content);
                            output.push_str(&processed);
                        }
                        Err(e) => {
                            eprintln!("Failed to include '{}': {}", filename, e);
                        }
                    }
                }
                _ => {
                    output.push_str(line);
                    output.push('\n');
                }
            }
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }

    output
}
