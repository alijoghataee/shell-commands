use std::env::{current_dir};
use std::io::stdin;
use std::path::PathBuf;

mod errors;
mod commands;
mod utils;

use commands::ls_command::Ls;

fn main() {
    loop {
        let mut user_entry: String = String::new();
        stdin()
            .read_line(&mut user_entry)
            .expect("ReadLine failed");
        let user_entry: Vec<String> = user_entry.split_whitespace().map(str::to_string).collect();
        match &user_entry[0] as &str {
            "ls" => {
                let mut flags: Vec<String> = Vec::new();
                let mut dir: Option<PathBuf> = None;

                if &user_entry.len() > &1 {
                    for arg in &user_entry[1..] {
                        if arg.starts_with('-') {
                            flags.push(arg.to_string())
                        } else {
                            dir = Some(PathBuf::from(arg));
                        }
                    }
                }

                if let None = dir {
                    dir = Some(current_dir().expect("No current directory!"));
                }
                let current_directory = dir.expect("no such a file or directory");
                let ls = Ls::new(current_directory.as_path(), flags);
                ls.ls().expect("Ls failed!")
            }
            _ => (),
        }
    }
}
