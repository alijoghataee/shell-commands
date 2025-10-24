use std::fmt::format;
use std::fs::{self};
use std::panic::resume_unwind;
use std::path::Path;

use chrono::{DateTime, Local};
use colored::{ColoredString, Colorize};
use file_owner::PathExt;
use unix_perms::display_permissions;

use crate::errors::CrateResult;
use crate::utils::FileProperty;

pub struct Ls<'a> {
    current_dir: &'a Path,
    flags: Vec<String>,
}

impl<'a> Ls<'a> {
    pub fn new(current_dir: &'a Path, flags: Vec<String>) -> Ls<'a> {
        Ls { current_dir, flags }
    }

    pub fn ls(&self) -> CrateResult<()> {
        let mut dir_list: Vec<FileProperty> = Vec::new();
        if self.current_dir.is_dir() {
            for entry in fs::read_dir(self.current_dir)? {
                let entry = entry?;
                dir_list.push(FileProperty::new(
                    entry.path(),
                    entry.file_name().into_string().unwrap(),
                ));
            }
        }

        if !dir_list.is_empty() {
            if !self.flags.contains(&"-a".to_string()) {
                dir_list.retain(|file| !file.get_file_name().starts_with("."))
            }
            if self.flags.contains(&"-l".to_string()) {
                l_flag(&mut dir_list)?
            }
        }
        for item in output(&dir_list)?.iter(){
            println!("{}", item);
        }
        Ok(())
    }
}


fn l_flag(dir_list: &mut Vec<FileProperty>) -> CrateResult<()> {
    for file_property in dir_list.iter_mut() {
        let permissions = display_permissions(&file_property.get_path().metadata()?);
        let owner = file_property.get_path().owner()?.to_string();
        let group = file_property.get_path().group()?.to_string();
        let created_at: DateTime<Local> = file_property.get_path().metadata()?.created()?.into();
        let created_at = format!("{}", created_at.format("%Y-%m-%d %H:%M:%S"));
        file_property.update_options(Some(permissions), Some(owner), Some(group), Some(created_at));
    }
    Ok(())
}

fn output(dir_list: &Vec<FileProperty>) -> CrateResult<Vec<String>> {
    let mut result = Vec::new();
    for file_property in dir_list.iter() {
        let permissions = match file_property.get_permissions() {
            Some(permissions) => format!("{} ", permissions),
            None => String::new(),
        };
        let owner = match file_property.get_owner() {
            Some(owner) => format!("{} ", owner),
            None => String::new(),
        };
        let group = match file_property.get_group() {
            Some(group) => format!("{} ", group),
            None => String::new(),
        };
        let created_at = match file_property.get_created_at() {
            Some(created_at) => format!("{} ", created_at),
            None => String::new(),
        };
        let file_name_out = if file_property.get_path().is_dir() {
            file_property.get_file_name().blue()
        } else {
            file_property.get_file_name().green()
        };

        result.push(format!(
            "{}{}{}{}{}",
            permissions,
            owner,
            group,
            created_at,
            file_name_out
        ))
    }
    Ok(result)
}
