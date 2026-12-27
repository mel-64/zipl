use crate::error;
use anyhow::Result;
use serde::Deserialize;
use serde_json::json;
use ureq::Agent;

pub fn handle_shorten(
    agent: Agent,
    auth: &str,
    api_root: &str,
    url: &str,
) -> Result<ShortenResponse> {
    let json = json!({"destination": url});
    let mut response = agent
        .post(format!("{api_root}/api/user/urls"))
        .header("Content-Type", "application/json")
        .header("Authorization", auth)
        .send_json(json)?;

    error::handle_error(&mut response)?;

    let response = response.body_mut().read_json::<ShortenResponse>()?;
    Ok(ShortenResponse { url: response.url })
}

#[derive(Deserialize, Debug)]
pub struct ShortenResponse {
    pub url: String,
}
