use crate::auth::{Authenticated, HmacAuthentication, Key};
use crate::schema::WorkspaceInfo;
use reqwest::{Client, Method};
use url::Url;

pub struct OnshapeClient {
    access_key: Key,
    secret_key: Key,
    base_url: Url,
    http: Client,
}

impl OnshapeClient {
    pub fn builder() -> OnshapeClientBuilder {
        OnshapeClientBuilder::default()
    }

    pub async fn get_document_workspaces(
        &self,
        did: &str,
    ) -> Result<Vec<WorkspaceInfo>, reqwest::Error> {
        let path = format!("/api/documents/d/{did}/workspaces");
        let url = self.base_url.join(&path).unwrap();

        let headers = self.signed_headers(Method::GET, &url).unwrap();

        let response = self
            .http
            .get(url)
            .headers(headers)
            .send()
            .await?
            .error_for_status()?;

        response.json::<Vec<WorkspaceInfo>>().await
    }
}

impl Authenticated for OnshapeClient {
    fn get_access_key(&self) -> &Key {
        &self.access_key
    }

    fn get_secret_key(&self) -> &Key {
        &self.secret_key
    }
}

impl HmacAuthentication for OnshapeClient {}

#[derive(Default)]
pub struct OnshapeClientBuilder {
    access_key: Option<Key>,
    secret_key: Option<Key>,
    base_url: Option<Url>,
}

impl OnshapeClientBuilder {
    pub fn access_key(mut self, key: Key) -> Self {
        self.access_key = Some(key);
        self
    }

    pub fn secret_key(mut self, key: Key) -> Self {
        self.secret_key = Some(key);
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
