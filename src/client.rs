use crate::models::WorkspaceInfo;
use base64::{Engine as _, engine::general_purpose};
use reqwest::Client;
use ring::hmac;
use ring::rand::{SecureRandom, SystemRandom};
use std::time::SystemTime;
use url::Url;

pub struct OnshapeClient {
    access_key: String,
    secret_key: String,
    base_url: Url,
    http: Client,
}

impl OnshapeClient {
    pub fn builder() -> OnshapeClientBuilder {
        OnshapeClientBuilder::default()
    }

    fn sign(
        &self,
        method: &str,
        url: &Url,
        nonce: &str,
        auth_date: &str,
        content_type: &str,
    ) -> String {
        println!("Signing path: {}", url.path());
        let url_path = url.path();
        let url_query = url.query().unwrap_or("");

        let signing_string =
            format!("{method}\n{nonce}\n{auth_date}\n{content_type}\n{url_path}\n{url_query}\n")
                .to_lowercase();

        let key = hmac::Key::new(hmac::HMAC_SHA256, self.secret_key.as_bytes());
        let tag = hmac::sign(&key, signing_string.as_bytes());
        let hmac_base64 = general_purpose::STANDARD.encode(tag.as_ref());

        format!("On {}:HmacSHA256:{}", self.access_key, hmac_base64)
    }

    pub async fn get_document_workspaces(
        &self,
        did: &str,
    ) -> Result<Vec<WorkspaceInfo>, reqwest::Error> {
        let path = format!("/api/documents/d/{did}/workspaces");
        let url = self.base_url.join(&path).unwrap();

        let nonce = generate_nonce();
        let auth_date = httpdate::fmt_http_date(SystemTime::now());
        let content_type = "application/json";

        let auth_header = self.sign("GET", &url, &nonce, &auth_date, content_type);

        let response = self
            .http
            .get(url)
            .header("Authorization", auth_header)
            .header("On-Nonce", nonce)
            .header("Date", auth_date)
            .header("Content-Type", content_type)
            .send()
            .await?
            .error_for_status()?;

        response.json::<Vec<WorkspaceInfo>>().await
    }
}

#[derive(Default)]
pub struct OnshapeClientBuilder {
    access_key: Option<String>,
    secret_key: Option<String>,
    base_url: Option<Url>,
}

impl OnshapeClientBuilder {
    pub fn access_key(mut self, key: impl Into<String>) -> Self {
        self.access_key = Some(key.into());
        self
    }

    pub fn secret_key(mut self, key: impl Into<String>) -> Self {
        self.secret_key = Some(key.into());
        self
    }

    pub fn base_url(mut self, url: &str) -> Result<Self, url::ParseError> {
        self.base_url = Some(Url::parse(url)?);
        Ok(self)
    }

    pub fn build(self) -> Result<OnshapeClient, &'static str> {
        let client = OnshapeClient {
            access_key: self.access_key.ok_or("missing access key")?,
            secret_key: self.secret_key.ok_or("missing secret key")?,
            base_url: self.base_url.ok_or("missing base url")?,
            http: Client::new(),
        };
        Ok(client)
    }
}

fn generate_nonce() -> String {
    let rng = SystemRandom::new();
    let mut bytes = [0u8; 16];
    rng.fill(&mut bytes).unwrap();
    general_purpose::STANDARD.encode(bytes)
}
