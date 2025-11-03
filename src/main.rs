use std::env::{current_dir, set_current_dir, var};
use std::fs;
use std::io::stdin;
use std::path::PathBuf;
use std::process::exit;

mod commands;
mod errors;
mod utils;

use commands::ls_command::Ls;
use commands::rm_command::Rm;

fn main() {
    loop {
        let mut user_entry: String = String::new();
        stdin().read_line(&mut user_entry).expect("ReadLine failed");
        let user_entry: Vec<String> = user_entry.split_whitespace().map(str::to_string).collect();
        match &user_entry[0] as &str {
            "cd" => {
                if &user_entry.len() < &2 {
                    set_current_dir(var("HOME").expect("Failed to find home")).expect("Cd Failed");
                    continue;
                }
                if set_current_dir(&user_entry[1]).is_err() {
                    println!("No such directory");
                    continue;
                }
            }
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
            "mkdir" => {
                if &user_entry.len() < &2 {
                    println!("Mkdir need a directory name or path");
                    continue;
                }
                match fs::create_dir_all(&user_entry[1]) {
                    Ok(_) => (),
                    Err(e) => println!("{}", e),
                }
            }
            "touch" => {
                if &user_entry.len() < &2 {
                    println!("Touch need a file name or path");
                    continue;
                }
                match fs::File::create_new(&user_entry[1]) {
                    Ok(_) => (),
                    Err(e) => println!("{}", e),
                }
            }
            "rm" => {
                let mut flags: Vec<String> = Vec::new();
                let mut target: Option<PathBuf> = None;

                if &user_entry.len() > &1 {
                    for arg in &user_entry[1..] {
                        if arg.starts_with('-') {
                            flags.push(arg.to_string())
                        } else {
                            target = Some(PathBuf::from(arg));
                        }
                    }
                }
                match target {
                    Some(target) => {
                        let rm = Rm::new(target.as_path(), flags);
                        rm.rm().expect("rm failed!");
                    }
                    None => {
                        println!("No such a file or directory");
                        continue;
                    }
                }
            },
            "pwd" => {
                if &user_entry.len() > &1 {
                    println!("to many arguments");
                    continue;
                }
                let current_directory = current_dir().expect("No such directory");
                let current_directory = current_directory.as_path();
                match current_directory.parent() {
                    Some(parent) => {
                        println!("{}", parent.display());
                    },
                    None => println!("/"),
                }
            },
            "exit" => exit(0),
            _ => (),
        }
    }
}
