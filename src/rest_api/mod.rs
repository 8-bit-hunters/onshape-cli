use url::Url;

pub mod schema;
pub mod variables;

pub const API_VERSION: &str = "v14";

pub trait HttpClient {
    fn http(&self) -> &reqwest::Client;
    fn base_url(&self) -> &Url;
}
