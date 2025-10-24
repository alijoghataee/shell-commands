use crate::errors::CrateResult;
use std::path::PathBuf;

#[derive(Debug)]
pub struct FileProperty {
    path: PathBuf,
    file_name: String,
    permissions: Option<String>,
    owner: Option<String>,
    group: Option<String>,
    created_at: Option<String>,
}

impl FileProperty {
    pub fn new(path: PathBuf, file_name: String) -> FileProperty {
        FileProperty {
            path,
            file_name,
            permissions: None,
            owner: None,
            group: None,
            created_at: None,
        }
    }
    pub fn update_options(
        &mut self,
        permissions: Option<String>,
        owner: Option<String>,
        group: Option<String>,
        created_at: Option<String>,
    ) {
        self.permissions = permissions;
        self.owner = owner;
        self.group = group;
        self.created_at = created_at;
    }
    pub fn get_path(&self) -> &PathBuf {
        &self.path
    }
    pub fn get_file_name(&self) -> &str {
        &self.file_name
    }
    pub fn get_permissions(&self) -> &Option<String> {
        &self.permissions
    }
    pub fn get_owner(&self) -> &Option<String> {
        &self.owner
    }
    pub fn get_group(&self) -> &Option<String> {
        &self.group
    }
    pub fn get_created_at(&self) -> &Option<String> {
        &self.created_at
    }
}
