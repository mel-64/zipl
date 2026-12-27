use serde::Deserialize;
use std::fmt;
use ureq::{Body, http::Response};

#[derive(Deserialize, Debug, Clone)]
pub struct ZiplineError {
    pub error: String,
    pub code: usize,
}

pub fn handle_error(res: &mut Response<Body>) -> anyhow::Result<()> {
    if res.status().is_client_error() || res.status().is_server_error() {
        let res: ZiplineError = res.body_mut().read_json()?;
        return Err(res.into());
    };
    Ok(())
}

impl std::error::Error for ZiplineError {}
impl fmt::Display for ZiplineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.error)
    }
}
