//! Authentication and authorization utilities for the
//! [Onshape API](https://onshape-public.github.io/docs/api-intro/).
//!
//! This module provides the primitives required to authenticate HTTP
//! requests against the Onshape REST API using **API Keys**.
//!
//! The implementation follows the official Onshape authentication
//! specification described in the
//! [Onshape API authentication documentation](https://onshape-public.github.io/docs/auth/).
//!
//! # Overview
//!
//! The authentication system is composed of three main building blocks:
//!
//! - [`Key`] - secure wrapper for sensitive key material
//! - [`Authenticated`] - trait describing a type that holds credentials
//! - [`HmacAuthentication`] - trait that generates signed HTTP headers
//!
//! In most cases, users will:
//!
//! 1. Create a struct storing their API credentials
//! 2. Implement [`Authenticated`] for that struct
//! 3. Implement [`HmacAuthentication`] (usually empty, using the default implementation)
//!
//! # Example
//! ```
//! use reqwest::Method;
//! use url::Url;
//! use onshape_api::auth::{Authenticated, HmacAuthentication, Key};
//!
//! struct Client {
//!     access: Key,
//!     secret: Key,
//! }
//!
//! impl Authenticated for Client {
//!     fn get_access_key(&self) -> &Key {
//!        &self.access
//!    }
//!
//!    fn get_secret_key(&self) -> &Key {
//!        &self.secret
//!    }
//! }
//!
//! impl HmacAuthentication for Client {}
//!
//! let client = Client {
//!     access: Key::from("access-key"),
//!     secret: Key::from("secret-key"),
//! };
//!
//! let url = Url::parse("https://cad.onshape.com/api/documents").unwrap();
//! let headers = client.signed_headers(Method::GET,&url).unwrap();
//! ```
//!
//! The returned headers can then be attached to a [`reqwest`] request.
//!
//! # 🔒️ Security considerations
//!
//! - Secret keys are wrapped in [`zeroize::Zeroizing`] to ensure they
//!   are cleared from memory when dropped.
//! - [`Key`] implementations of [`std::fmt::Display`] and [`std::fmt::Debug`]
//!   never reveal the underlying secret.
//! - Temporary HMAC buffers are zeroized after use.
//!
//! Consumers of this module should take care not to log or persist
//! sensitive key material.
use base64::Engine;
use base64::engine::general_purpose;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, DATE, HeaderMap, HeaderName, HeaderValue};
use ring::hmac;
use ring::rand::{SecureRandom, SystemRandom};
use std::fmt::{Debug, Display, Formatter};
use std::time::SystemTime;
use url::Url;
use zeroize::Zeroizing;

/// A wrapper around a secret byte buffer.
///
/// `Key` stores sensitive material and ensures it is zeroed from
/// memory when dropped by internally usint [`zeroize::Zeroizing`].
///
/// ## 🔒️ Security properties
///
/// - The inner buffer is automatically zeroized on [`Drop`].
/// - [`Display`] and [`Debug`] implementations never expose the secret.
/// - Cloning the value duplicates the underlying buffer.
///
/// ## Example
///
/// ```
/// use onshape_api::auth::Key;
///
/// let key = Key::new(vec![1, 2, 3,4]);
///
/// assert_eq!(key.as_bytes(),&[1, 2, 3,4]);
/// assert_eq!(format!("{}", key), "***");
/// assert_eq!(format!("{:?}", key), "***");
/// ```
///
/// # Notes
///
/// - Calling [`Key::as_vector_of_bytes`] creates a new owned copy of the
///   sensitive data. That copy is **not** zeroized automatically.
#[derive(Clone, PartialEq, Eq)]
pub struct Key(Zeroizing<Vec<u8>>);

impl Display for Key {
    /// Formats the key without revealing its contents.
    ///
    /// Always prints `"***"`.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "***")
    }
}

impl Debug for Key {
    /// Formats the key without revealing its contents.
    ///
    /// Always prints `"***"`.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "***")
    }
}

impl Key {
    /// Creates a new `Key` from the provided byte vector.
    ///
    /// The provided buffer will be wrapped in [`zeroize::Zeroizing`],
    /// ensuring it is wiped from memory when dropped.
    pub fn new(key: Vec<u8>) -> Self {
        Self(Zeroizing::new(key))
    }

    /// Returns a shared reference to the underlying bytes.
    ///
    /// This does **not** create a copy.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Returns an owned copy of the underlying bytes.
    ///
    /// # ⚠️ Warning
    ///
    /// The returned `Vec<u8>` is **not** zeroized automatically.
    /// Callers are responsible for handling it securely.
    pub fn as_vector_of_bytes(&self) -> Vec<u8> {
        self.0.to_vec()
    }
}

impl From<&str> for Key {
    /// Creates a `Key` from a string slice.
    ///
    /// The string is converted to UTF-8 bytes and stored internally.
    ///
    /// # 🔒️ Security considerations
    ///
    /// - This performs an allocation.
    /// - The input `&str` is **not** zeroized.
    /// - A temporary `String` is created during conversion.
    ///
    /// If you already own a `Vec<u8>`, prefer [`Key::new`] to
    /// avoid unnecessary intermediate allocations.
    ///
    /// # Example
    /// ```
    /// use onshape_api::auth::Key;
    ///
    /// let key = Key::from("super-secret");
    /// assert_eq!(key.as_bytes(), b"super-secret");
    /// ```
    fn from(value: &str) -> Self {
        Self(Zeroizing::new(value.to_string().into_bytes()))
    }
}

/// Trait for types that provide authentication credentials.
///
/// Implementors expose an **access key** and a **secret key** used for
/// authenticating requests to external services or APIs.
///
/// The returned values are references to [`Key`] to avoid copying
/// sensitive material. Callers should take care not to leak these values
/// through logs or error messages.
///
/// # 🔒️ Security considerations
///
/// - The returned keys should be treated as **sensitive data**.
/// - Implementations should ensure the underlying [`Key`] values are
///   stored securely and zeroized when dropped.
/// - Consumers should avoid creating unnecessary copies of the keys.
///
/// # Example
/// ```
/// use onshape_api::auth::{Authenticated, Key};
///
/// struct Credentials {
///     access: Key,
///     secret: Key,
/// }
///
/// impl Authenticated for Credentials {
///     fn get_access_key(&self) -> &Key {
///        &self.access
///     }
///
///     fn get_secret_key(&self) -> &Key {
///         &self.secret
///     }
/// }
/// ```
pub trait Authenticated {
    /// Returns the access key used for authentication.
    fn get_access_key(&self) -> &Key;
    /// Returns the secret key used for authentication.
    fn get_secret_key(&self) -> &Key;
}

/// Trait for generating HMAC-based authentication headers.
///
/// This trait extends [`Authenticated`] and provides a default
/// implementation for generating request headers required for
/// HMAC authentication.
///
/// The authentication scheme signs selected request components
/// using `HMAC-SHA256` and the implementor's secret key.
///
/// # Generated headers
///
/// The [`HmacAuthentication::signed_headers`] method produces the
/// following HTTP headers:
///
/// - `Authorization`: HMAC signature containing the access key
/// - `On-Nonce`: random nonce used to prevent replay attacks
/// - `Date`: timestamp used during signature validation
/// - `Content-Type`: currently fixed to `application/json`
///
/// # Signature format
///
/// The signature is computed over the following lowercase string:
///
/// ```text
/// METHOD
/// NONCE
/// DATE
/// CONTENT_TYPE
/// URL_PATH
/// URL_QUERY
/// ```
///
/// The resulting digest is encoded using Base64 and placed in the
/// `Authorization` header.
/// See [Onshape API keys documentation](https://onshape-public.github.io/docs/auth/apikeys/)
/// for details.
///
/// # 🔒️ Security considerations
///
/// - A cryptographically secure random nonce is generated for each request.
/// - The secret key is never exposed in headers.
/// - Temporary HMAC buffers are wrapped in [`zeroize::Zeroizing`] to
///   ensure they are wiped from memory when dropped.
///
/// # Example
/// ```
/// # use reqwest::Method;
/// # use url::Url;
/// # use onshape_api::auth::{Authenticated, HmacAuthentication, Key};
/// #
/// # struct Client { access: Key, secret: Key }
/// # impl Authenticated for Client {
/// #     fn get_access_key(&self) -> &Key { &self.access }
/// #     fn get_secret_key(&self) -> &Key { &self.secret }
/// # }
/// # impl HmacAuthentication for Client {}
/// #
/// # let client = Client {
/// #     access: Key::from("access"),
/// #     secret: Key::from("secret"),
/// # };
/// let url = Url::parse("https://api.example.com/v1/data").unwrap();
/// let headers = client.signed_headers(Method::GET, &url).unwrap();
/// ```
pub trait HmacAuthentication: Authenticated {
    /// Generates HMAC authentication headers for an HTTP request.
    ///
    /// The signature is derived from the request method, URL path,
    /// query string, timestamp, and a random nonce.
    ///
    /// # Parameters
    ///
    /// - `method` - HTTP method of the request
    /// - `url` - full request URL
    ///
    /// # Returns
    ///
    /// A [`reqwest::header::HeaderMap`] containing the authentication
    /// headers requiered for the request.
    ///
    /// # Errors
    ///
    /// Returns an error if header construction or UTF-8 conversion fails.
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

/// Generates a cryptographically secure nonce.
///
/// The nonce consists of 16 random bytes generated using
/// [`ring::rand::SystemRandom`] and encoded using Base64.
///
/// Nonces are included in signed requests to prevent replay attacks.
fn generate_nonce() -> String {
    let rng = SystemRandom::new();
    let mut bytes = [0u8; 16];
    rng.fill(&mut bytes).unwrap();
    general_purpose::STANDARD.encode(bytes)
}
