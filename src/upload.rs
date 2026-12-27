use crate::error;
use anyhow::{Result, anyhow};
use serde::Deserialize;
use std::path::PathBuf;
use ureq::{Agent, unversioned::multipart::Form};

pub fn handle_upload(
    agent: Agent,
    auth: &str,
    api_root: &str,
    path: &[PathBuf],
) -> Result<Vec<UploadResponseFile>> {
    if path.is_empty() {
        return Err(anyhow!("Must specify at least one file to upload"));
    }
    let mut form = Form::new();
    for f in path {
        form = form.file("file", f)?
    }

    let mut response = agent
        .post(format!("{api_root}/api/upload"))
        .header("Authorization", auth)
        .send(form)?;

    error::handle_error(&mut response)?;

    let response = response.body_mut().read_json::<UploadResponse>()?;

    Ok(response.files)
}

#[allow(dead_code)]
#[derive(Deserialize, Debug)]
struct UploadResponse {
    files: Vec<UploadResponseFile>,

    #[serde(rename = "deletesAt")]
    deletes_at: String,
}

#[derive(Deserialize, Debug)]
pub struct UploadResponseFile {
    pub url: String,
}
