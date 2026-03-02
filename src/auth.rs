use base64::Engine;
use base64::engine::general_purpose;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, DATE, HeaderMap, HeaderName, HeaderValue};
use ring::hmac;
use ring::rand::{SecureRandom, SystemRandom};
use std::fmt::{Debug, Display, Formatter};
use std::time::SystemTime;
use url::Url;
use zeroize::Zeroizing;

#[derive(Clone, PartialEq, Eq)]
pub struct Key(Zeroizing<Vec<u8>>);

impl Display for Key {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "***")
    }
}

impl Debug for Key {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "***")
    }
}

impl Key {
    pub fn new(key: Vec<u8>) -> Self {
        Self(Zeroizing::new(key))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn as_vector_of_bytes(&self) -> Vec<u8> {
        self.0.to_vec()
    }
}

impl From<&str> for Key {
    fn from(value: &str) -> Self {
        Self(Zeroizing::new(value.to_string().into_bytes()))
    }
}

pub trait Authenticated {
    fn get_access_key(&self) -> &Key;
    fn get_secret_key(&self) -> &Key;
}

pub trait HmacAuthentication: Authenticated {
    fn signed_headers(
        &self,
        method: reqwest::Method,
        url: &Url,
    ) -> Result<HeaderMap, Box<dyn std::error::Error>> {
        let url_path = url.path();
        let url_query = url.query().unwrap_or("");
        let method = method.as_str();

        let content_type = "application/json";
        let auth_date = httpdate::fmt_http_date(SystemTime::now());
        let nonce = generate_nonce();

        let signing_string =
            format!("{method}\n{nonce}\n{auth_date}\n{content_type}\n{url_path}\n{url_query}\n")
                .to_lowercase();

        let key = hmac::Key::new(hmac::HMAC_SHA256, self.get_secret_key().as_bytes());
        let tag_bytes = Zeroizing::new(
            hmac::sign(&key, signing_string.as_bytes())
                .as_ref()
                .to_vec(),
        );
        let hmac_base64 = general_purpose::STANDARD.encode(&*tag_bytes);

        let signature = format!(
            "On {}:HmacSHA256:{}",
            String::from_utf8(self.get_access_key().as_vector_of_bytes())?,
            hmac_base64
        );

        let mut headers = HeaderMap::new();

        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_bytes(signature.as_bytes())?,
        );
        headers.insert(
            HeaderName::from_static("on-nonce"),
            HeaderValue::from_bytes(nonce.as_bytes())?,
        );
        headers.insert(DATE, HeaderValue::from_bytes(auth_date.as_bytes())?);
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_bytes(content_type.as_bytes())?,
        );

        Ok(headers)
    }
}

fn generate_nonce() -> String {
    let rng = SystemRandom::new();
    let mut bytes = [0u8; 16];
    rng.fill(&mut bytes).unwrap();
    general_purpose::STANDARD.encode(bytes)
}
