use url::Url;

pub mod schema;
pub mod variables;

pub const API_VERSION: &str = "v14";

pub trait Client {
    fn http(&self) -> &reqwest::Client;
    fn base_url(&self) -> &Url;
}
