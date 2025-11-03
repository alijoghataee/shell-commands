use std::path::Path;
use std::fs;
use crate::errors::CrateResult;


pub struct Rm<'a> {
    target: &'a Path,
    flags: Vec<String>,
}

impl<'a> Rm<'a> {
    pub fn new(target: &'a Path, flags: Vec<String>) -> Rm<'a> {
        Rm{target, flags}
    }
    pub fn rm(&self) -> CrateResult<()> {
        if self.target.is_dir() {
            if self.flags.contains(&"-rf".to_string()) {
                fs::remove_dir_all(self.target)?;
            } else {
                if !self.flags.contains(&"-r".to_string()) {
                    println!("{} is a directory!", self.target.display())
                } else {
                    if self.target.read_dir()?.next().is_none() {
                        fs::remove_dir(self.target)?;
                    } else {
                        println!("{} directory is not empty", self.target.display())
                    }
                }
            }
        } else {
            fs::remove_file(self.target)?
        }
        Ok(())
    }

}