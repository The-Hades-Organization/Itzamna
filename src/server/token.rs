//! Random secrets, and the cookies that hold them.

use std::fmt::Write;

use axum::http::{HeaderMap, HeaderValue, header};
use sha2::{Digest, Sha256};

const BYTES: usize = 32;

/// 256 random bits in hexadecimal.
///
/// Has no `Debug` on purpose: whoever holds the value is signed in, so it must
/// not reach a log by accident.
#[derive(Clone, PartialEq)]
pub struct Token(String);

impl Token {
    pub fn random() -> Result<Self, getrandom::Error> {
        let mut bytes = [0u8; BYTES];
        getrandom::fill(&mut bytes)?;
        Ok(Self(hex(&bytes)))
    }

    /// `None` when the value cannot have come from [`Token::random`].
    pub fn parse(value: &str) -> Option<Self> {
        let hexadecimal = |b| matches!(b, b'0'..=b'9' | b'a'..=b'f');
        (value.len() == BYTES * 2 && value.bytes().all(hexadecimal))
            .then(|| Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// What the database keeps. The token is random and long enough that a plain
    /// hash cannot be reversed by guessing.
    pub fn hash(&self) -> String {
        hex(&Sha256::digest(self.0.as_bytes()))
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

/// One of the cookies of this server. None is readable by scripts.
#[derive(Clone, Copy, PartialEq)]
pub enum Cookie {
    /// Who is signed in.
    Session,
    /// Ties a sign-in that is under way to the browser that started it.
    SignIn,
}

impl Cookie {
    /// The `__Host-` prefix makes the browser refuse a cookie of this name set by
    /// a sibling subdomain, which could otherwise sign somebody into an account
    /// that is not theirs. It requires `Secure`.
    fn name(self, secure: bool) -> &'static str {
        match (self, secure) {
            (Self::Session, true) => "__Host-itzamna_session",
            (Self::Session, false) => "itzamna_session",
            (Self::SignIn, true) => "__Host-itzamna_sign_in",
            (Self::SignIn, false) => "itzamna_sign_in",
        }
    }

    /// The token in a request, or `None` when it is missing or malformed.
    pub fn read(self, headers: &HeaderMap, secure: bool) -> Option<Token> {
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|line| line.to_str().ok())
            .flat_map(|line| line.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(name, _)| *name == self.name(secure))
            .and_then(|(_, value)| Token::parse(value))
    }

    pub fn set(self, token: &Token, max_age_secs: u32, secure: bool) -> HeaderValue {
        self.header(&token.0, max_age_secs, secure)
    }

    pub fn clear(self, secure: bool) -> HeaderValue {
        self.header("", 0, secure)
    }

    fn header(self, value: &str, max_age_secs: u32, secure: bool) -> HeaderValue {
        let name = self.name(secure);
        let flag = if secure { "; Secure" } else { "" };
        let mut header = HeaderValue::from_str(&format!(
            "{name}={value}; Path=/; Max-Age={max_age_secs}; HttpOnly; SameSite=Lax{flag}"
        ))
        .expect("hexadecimal and fixed attributes are a valid header");
        header.set_sensitive(true);
        header
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(cookie: &str, secure: bool) -> Option<String> {
        let mut headers = HeaderMap::new();
        headers.insert(header::COOKIE, HeaderValue::from_str(cookie).unwrap());
        Cookie::Session.read(&headers, secure).map(|token| token.0)
    }

    #[test]
    fn the_cookie_reads_back() {
        for secure in [true, false] {
            let token = Token::random().unwrap();
            let cookie = Cookie::Session.set(&token, 60, secure);
            let cookie = cookie.to_str().unwrap();
            assert!(cookie.contains("; Path=/; Max-Age=60; HttpOnly; SameSite=Lax"));
            assert_eq!(cookie.ends_with("; Secure"), secure);

            let pair = format!("a=b; {}; c", cookie.split(';').next().unwrap());
            assert_eq!(read(&pair, secure), Some(token.0));
            assert_eq!(read(&pair, !secure), None, "each scheme has its own name");
        }
    }

    #[test]
    fn tokens_are_random_and_only_their_hash_is_stored() {
        let (a, b) = (Token::random().unwrap(), Token::random().unwrap());
        assert_eq!(a.0.len(), 64);
        assert!(a != b);
        assert_eq!(a.hash().len(), 64);
        assert!(a.hash() != a.0 && a.hash() == a.clone().hash());
    }

    #[test]
    fn a_malformed_cookie_is_no_cookie() {
        assert!(read(&format!("itzamna_session={}", "a".repeat(64)), false).is_some());
        for bad in [
            String::new(),
            "a".repeat(63),
            "a".repeat(65),
            "A".repeat(64),
            "g".repeat(64),
            format!("\"{}\"", "a".repeat(62)),
        ] {
            assert!(
                read(&format!("itzamna_session={bad}"), false).is_none(),
                "{bad}"
            );
        }
    }
}
