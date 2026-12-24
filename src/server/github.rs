//! Signing in with GitHub: the OAuth web application flow, with PKCE.
//!
//! No scope is requested, so the access token can only read the public profile.
//! It is used once for that and dropped.

use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig};

use super::config::Secret;
use super::store::Identity;
use super::token::Token;

/// For everything one sign-in asks of GitHub, connecting included.
const TIMEOUT: Duration = Duration::from_secs(12);

/// Largest answer worth reading. Both are well under 10 KB.
const MAX_ANSWER_BYTES: u64 = 64 * 1024;

/// Where GitHub is.
struct Endpoints {
    web: String,
    api: String,
}

impl Endpoints {
    fn github() -> Self {
        Self {
            web: "https://github.com".into(),
            api: "https://api.github.com".into(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum SignInError {
    /// The code was used, expired, or does not belong to this sign-in.
    BadCode,
    /// GitHub is down, slow or refusing. Holds the cause, for the log.
    Unavailable(String),
}

pub struct GitHub {
    client_id: String,
    client_secret: Secret,
    redirect_uri: String,
    endpoints: Endpoints,
    agent: Agent,
}

#[derive(Deserialize)]
struct TokenAnswer {
    access_token: Option<String>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct Profile {
    id: u64,
    login: String,
}

impl GitHub {
    pub fn new(client_id: String, client_secret: Secret, redirect_uri: String) -> Self {
        #[cfg(not(feature = "fake-github"))]
        let endpoints = Endpoints::github();
        #[cfg(feature = "fake-github")]
        let endpoints = match std::env::var("FAKE_GITHUB_URL") {
            Ok(url) => Endpoints {
                web: url.clone(),
                api: url,
            },
            Err(_) => Endpoints::github(),
        };
        Self::at(endpoints, client_id, client_secret, redirect_uri)
    }

    #[cfg(test)]
    pub fn fake(url: &str, redirect_uri: String) -> Self {
        let endpoints = Endpoints {
            web: url.into(),
            api: url.into(),
        };
        Self::at(
            endpoints,
            "client".into(),
            Secret::new("shh".into()),
            redirect_uri,
        )
    }

    fn at(
        endpoints: Endpoints,
        client_id: String,
        client_secret: Secret,
        redirect_uri: String,
    ) -> Self {
        #[expect(
            deprecated,
            reason = "it only lacks post-quantum key exchange, which protects traffic recorded \
                      today from being read years from now; the code and the token sent here are \
                      worthless minutes later"
        )]
        let crypto = rustls::crypto::ring::default_provider();
        let tls = TlsConfig::builder()
            .root_certs(RootCerts::WebPki)
            .unversioned_rustls_crypto_provider(Arc::new(crypto))
            .build();
        let agent = Agent::config_builder()
            .tls_config(tls)
            .https_only(endpoints.web.starts_with("https://"))
            .timeout_global(Some(TIMEOUT / 2))
            .http_status_as_error(false)
            .max_redirects(0)
            .user_agent("Itzamna")
            .build()
            .into();
        Self {
            client_id,
            client_secret,
            redirect_uri,
            endpoints,
            agent,
        }
    }

    /// Where to send somebody who wants to sign in.
    pub fn authorize_url(&self, state: &Token, verifier: &Token) -> String {
        let challenge = base64url(&Sha256::digest(verifier.as_str().as_bytes()));
        format!(
            "{}/login/oauth/authorize?client_id={}&redirect_uri={}&state={}\
             &code_challenge={challenge}&code_challenge_method=S256",
            self.endpoints.web,
            percent_encode(&self.client_id),
            percent_encode(&self.redirect_uri),
            state.as_str(),
        )
    }

    /// Trades the code GitHub sent back for the identity of the person.
    ///
    /// Blocks for up to [`TIMEOUT`].
    pub fn identify(&self, code: &str, verifier: &Token) -> Result<Identity, SignInError> {
        let answer: TokenAnswer = read(
            self.agent
                .post(format!("{}/login/oauth/access_token", self.endpoints.web))
                .header("accept", "application/json")
                .send_form([
                    ("client_id", self.client_id.as_str()),
                    ("client_secret", self.client_secret.expose()),
                    ("code", code),
                    ("redirect_uri", &self.redirect_uri),
                    ("code_verifier", verifier.as_str()),
                ]),
        )?;
        let access_token = match (answer.access_token, answer.error) {
            (Some(token), None) => token,
            (_, Some(error)) if error == "bad_verification_code" => {
                return Err(SignInError::BadCode);
            }
            // The code of the error, such as `incorrect_client_credentials`, is
            // what whoever runs the server needs to see in the log.
            (_, error) => {
                let error = error.unwrap_or_else(|| "no token".into());
                return Err(SignInError::Unavailable(format!("{error:.80?}")));
            }
        };

        let profile: Profile = read(
            self.agent
                .get(format!("{}/user", self.endpoints.api))
                .header("accept", "application/vnd.github+json")
                .header("authorization", format!("Bearer {access_token}"))
                .call(),
        )?;
        Ok(Identity {
            provider: "github",
            // The number never changes. The login can, and somebody else can then
            // take the old one.
            subject: profile.id.to_string(),
            login: profile.login,
        })
    }
}

fn read<T: DeserializeOwned>(
    answer: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<T, SignInError> {
    let failed = |cause: String| SignInError::Unavailable(cause);
    let mut answer = answer.map_err(|e| failed(e.to_string()))?;
    if !answer.status().is_success() {
        return Err(failed(format!("status {}", answer.status())));
    }
    let body = answer
        .body_mut()
        .with_config()
        .limit(MAX_ANSWER_BYTES)
        .read_to_vec()
        .map_err(|e| failed(e.to_string()))?;
    // The error of the parser can quote the body, which may hold the token.
    serde_json::from_slice(&body).map_err(|_| failed("unexpected answer".into()))
}

fn percent_encode(value: &str) -> String {
    value.bytes().fold(String::new(), |mut out, byte| {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte.into())
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
        out
    })
}

/// Base64 for URLs, without padding, as PKCE wants it.
pub(super) fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let group = chunk
            .iter()
            .chain([&0, &0])
            .take(3)
            .fold(0u32, |group, byte| group << 8 | u32::from(*byte));
        for i in 0..=chunk.len() {
            let index = group >> (18 - 6 * i) & 0x3f;
            out.push(ALPHABET[index as usize].into());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_matches_the_example_of_the_rfc() {
        // RFC 7636, appendix B.
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(
            base64url(&Sha256::digest(verifier.as_bytes())),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        assert_eq!(base64url(b"f"), "Zg");
        assert_eq!(base64url(b"fo"), "Zm8");
    }

    #[test]
    fn the_authorization_asks_for_no_scope() {
        let github = GitHub::new(
            "a&b".into(),
            Secret::new("hidden".into()),
            "https://pages.example.org/auth/github/callback".into(),
        );
        let (state, verifier) = (Token::random().unwrap(), Token::random().unwrap());
        let url = github.authorize_url(&state, &verifier);
        assert!(url.starts_with("https://github.com/login/oauth/authorize?client_id=a%26b&"));
        assert!(
            url.contains(
                "&redirect_uri=https%3A%2F%2Fpages.example.org%2Fauth%2Fgithub%2Fcallback&"
            )
        );
        assert!(url.contains(state.as_str()));
        for secret in ["scope", "hidden", verifier.as_str()] {
            assert!(!url.contains(secret), "{secret}");
        }
    }
}
