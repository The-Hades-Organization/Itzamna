//! Settings read from the environment.

use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use axum::http::Uri;
use axum::http::uri::Authority;

/// Who sees which pages.
#[derive(Debug, Default)]
pub enum AuthMode {
    /// Everybody who reaches the server works on the same pages.
    #[default]
    Shared,
    /// Pages belong to the account that created them.
    Accounts(AccountsConfig),
}

#[derive(Debug)]
pub struct AccountsConfig {
    pub public_url: PublicUrl,
    pub client_id: String,
    pub client_secret: Secret,
    pub limits: Limits,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Limits {
    pub max_pages: u32,
    pub max_page_kb: u32,
    /// Size of the whole database, without images, above which nothing may grow.
    pub max_db_mb: u32,
    pub requests_per_minute: u32,
    pub exports_per_minute: u32,
    pub new_pages_per_hour: u32,
    pub new_images_per_hour: u32,
}

/// What the server stores of the images people send.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageLimits {
    /// Size of one image.
    pub max_image_kb: u32,
    /// Images and space of one account. Shared images have no such limit.
    pub max_images: u32,
    pub max_images_mb: u32,
    /// Space of every image in the database.
    pub max_all_images_mb: u32,
}

impl Default for ImageLimits {
    fn default() -> Self {
        Self {
            max_image_kb: 2048,
            max_images: 200,
            max_images_mb: 20,
            max_all_images_mb: 256,
        }
    }
}

impl ImageLimits {
    /// `None` when the server takes no images. `known_people` is whether whoever sends one
    /// has an account or is on this machine: a server open to strangers would store files
    /// for anybody, so there it has to be asked for.
    pub fn from_vars(var: Vars, known_people: bool) -> Result<Option<Self>, String> {
        let defaults = Self::default();
        let limits = Self {
            max_image_kb: positive(var, "MAX_IMAGE_KB", defaults.max_image_kb)?,
            max_images: positive(var, "MAX_IMAGES_PER_ACCOUNT", defaults.max_images)?,
            max_images_mb: positive(var, "MAX_IMAGES_MB_PER_ACCOUNT", defaults.max_images_mb)?,
            max_all_images_mb: positive(var, "MAX_IMAGES_MB", defaults.max_all_images_mb)?,
        };
        match var("IMAGE_UPLOADS").as_deref() {
            None => Ok(known_people.then_some(limits)),
            Some("on") => Ok(Some(limits)),
            Some("off") => Ok(None),
            Some(other) => Err(format!("IMAGE_UPLOADS is neither on nor off: {other:?}")),
        }
    }

    pub fn max_image_bytes(&self) -> usize {
        self.max_image_kb as usize * 1024
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_pages: 100,
            max_page_kb: 512,
            max_db_mb: 256,
            requests_per_minute: 120,
            exports_per_minute: 10,
            new_pages_per_hour: 30,
            new_images_per_hour: 60,
        }
    }
}

impl Limits {
    pub fn max_page_bytes(&self) -> usize {
        self.max_page_kb as usize * 1024
    }

    pub fn max_db_bytes(&self) -> i64 {
        i64::from(self.max_db_mb) * 1024 * 1024
    }
}

/// A value that never shows up in a log or an error.
pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[secret]")
    }
}

/// The address people type, such as `https://pages.example.org`.
///
/// The sign-in sends people back here. Taking it from the `Host` header instead
/// would let whoever forges one choose where they land.
#[derive(Debug, Clone, PartialEq)]
pub struct PublicUrl(String);

impl PublicUrl {
    fn parse(value: &str) -> Option<Self> {
        let origin = value.strip_suffix('/').unwrap_or(value);
        let uri: Uri = origin.parse().ok()?;
        let authority = uri.authority()?.as_str();
        let loopback = matches!(uri.host()?, "localhost" | "127.0.0.1" | "[::1]");
        let allowed = match uri.scheme_str()? {
            "https" => true,
            "http" => loopback,
            _ => false,
        };
        // Rebuilding it leaves no room for a path, a query or a user name.
        let rebuilt = format!("{}://{authority}", uri.scheme_str()?);
        (allowed && !authority.contains('@') && rebuilt == origin).then_some(Self(rebuilt))
    }

    /// Cookies are only sent over HTTPS, except on a developer's own machine.
    pub fn is_https(&self) -> bool {
        self.0.starts_with("https://")
    }

    pub fn join(&self, path: &str) -> String {
        format!("{}{path}", self.0)
    }
}

/// The names this server answers to. It has no use for a request to any other.
#[derive(Debug, PartialEq)]
pub enum Hosts {
    /// Names in lower case, besides those of this machine.
    Known(Vec<String>),
    Any,
}

impl Default for Hosts {
    fn default() -> Self {
        Self::Known(Vec::new())
    }
}

impl Hosts {
    /// `ALLOWED_HOSTS` has names separated by commas, or `*` for any. The one in
    /// `PUBLIC_URL` is always known, also in the mode that does not need it.
    pub fn from_vars(var: Vars) -> Result<Self, String> {
        let mut known = Vec::new();
        if let Some(url) = var("PUBLIC_URL").and_then(|url| url.parse::<Uri>().ok())
            && let Some(host) = url.authority().and_then(host_name)
        {
            known.push(host);
        }
        let allowed = var("ALLOWED_HOSTS").unwrap_or_default();
        if allowed.trim() == "*" {
            return Ok(Self::Any);
        }
        for name in allowed.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            let host = parse_host(name).filter(|host| !host.contains('*'));
            known.push(host.ok_or(format!(
                "ALLOWED_HOSTS has names separated by commas, such as pages.example.org, \
                 or only a *: {name:?}"
            ))?);
        }
        Ok(Self::Known(known))
    }

    /// Whether `host`, from a request, is one of them. Its port does not matter: a tunnel or
    /// a container can show the server on another.
    pub fn know(&self, host: &str) -> bool {
        let Self::Known(known) = self else {
            return true;
        };
        parse_host(host).is_some_and(|host| {
            matches!(host.as_str(), "localhost" | "127.0.0.1" | "[::1]") || known.contains(&host)
        })
    }
}

fn parse_host(host: &str) -> Option<String> {
    host_name(&host.parse().ok()?)
}

/// The name in `authority`, without the port and in the form names are compared in.
fn host_name(authority: &Authority) -> Option<String> {
    let host = authority.host().to_ascii_lowercase();
    let host = host.strip_suffix('.').unwrap_or(&host);
    (!host.is_empty() && !authority.as_str().contains('@')).then(|| host.into())
}

/// Periodic copies of the database.
#[derive(Debug, Clone, PartialEq)]
pub struct BackupConfig {
    pub dir: PathBuf,
    pub keep: u32,
    pub every: Duration,
}

type Vars<'a> = &'a dyn Fn(&str) -> Option<String>;

fn positive(var: Vars, name: &str, default: u32) -> Result<u32, String> {
    match var(name) {
        None => Ok(default),
        Some(value) => match value.parse::<u32>() {
            Ok(n) if n > 0 => Ok(n),
            _ => Err(format!("{name} is not a positive integer: {value:?}")),
        },
    }
}

impl AuthMode {
    /// Reads the settings through `var`, which returns `None` for an unset one.
    ///
    /// Invalid values are errors, even those of a mode that is off. A typo in
    /// `AUTH_MODE` that fell back to the default would show everybody's pages.
    pub fn from_vars(var: Vars) -> Result<Self, String> {
        let defaults = Limits::default();
        let limits = Limits {
            max_pages: positive(var, "MAX_PAGES_PER_ACCOUNT", defaults.max_pages)?,
            max_page_kb: positive(var, "MAX_PAGE_KB", defaults.max_page_kb)?,
            max_db_mb: positive(var, "MAX_DB_MB", defaults.max_db_mb)?,
            requests_per_minute: positive(
                var,
                "REQUESTS_PER_MINUTE",
                defaults.requests_per_minute,
            )?,
            exports_per_minute: positive(var, "EXPORTS_PER_MINUTE", defaults.exports_per_minute)?,
            new_pages_per_hour: positive(var, "NEW_PAGES_PER_HOUR", defaults.new_pages_per_hour)?,
            new_images_per_hour: positive(
                var,
                "NEW_IMAGES_PER_HOUR",
                defaults.new_images_per_hour,
            )?,
        };
        match var("AUTH_MODE").as_deref() {
            None | Some("shared") => return Ok(Self::Shared),
            Some("accounts") => {}
            Some(other) => {
                return Err(format!(
                    "AUTH_MODE is neither shared nor accounts: {other:?}"
                ));
            }
        }
        // The value stays out of these messages: it could be a secret pasted into
        // the wrong variable.
        let required =
            |name: &str| var(name).ok_or(format!("AUTH_MODE=accounts needs {name} to be set"));
        Ok(Self::Accounts(AccountsConfig {
            public_url: PublicUrl::parse(&required("PUBLIC_URL")?).ok_or(
                "PUBLIC_URL must be an https origin without a path, such as https://pages.example.org",
            )?,
            client_id: required("GITHUB_CLIENT_ID")?,
            client_secret: Secret::new(required("GITHUB_CLIENT_SECRET")?),
            limits,
        }))
    }
}

impl BackupConfig {
    /// `None` when no directory is set, which turns backups off.
    pub fn from_vars(var: Vars) -> Result<Option<Self>, String> {
        let keep = positive(var, "BACKUP_KEEP", 7)?;
        let hours = positive(var, "BACKUP_EVERY_HOURS", 24)?;
        Ok(var("BACKUP_DIR").map(|dir| Self {
            dir: dir.into(),
            keep,
            every: Duration::from_secs(u64::from(hours) * 60 * 60),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPLETE: [(&str, &str); 4] = [
        ("AUTH_MODE", "accounts"),
        ("PUBLIC_URL", "https://pages.example.org/"),
        ("GITHUB_CLIENT_ID", "id"),
        ("GITHUB_CLIENT_SECRET", "hunter2"),
    ];

    fn read(vars: &[(&str, &str)]) -> Result<AuthMode, String> {
        // Later pairs win, so a test can override one of a complete set.
        AuthMode::from_vars(&|name| {
            let found = vars.iter().rev().find(|(n, _)| *n == name);
            found.map(|(_, v)| v.to_string()).filter(|v| !v.is_empty())
        })
    }

    fn with(extra: (&'static str, &'static str)) -> Result<AuthMode, String> {
        read(&[&COMPLETE[..], &[extra]].concat())
    }

    #[test]
    fn pages_are_shared_unless_asked_otherwise() {
        assert!(matches!(read(&[]), Ok(AuthMode::Shared)));
        assert!(matches!(
            read(&[("AUTH_MODE", "shared")]),
            Ok(AuthMode::Shared)
        ));
        let Ok(AuthMode::Accounts(config)) = with(("MAX_PAGES_PER_ACCOUNT", "3")) else {
            panic!("expected accounts");
        };
        assert_eq!(config.limits.max_pages, 3);
        assert_eq!(config.limits.max_page_kb, 512);
        assert_eq!(
            config.public_url.join("/auth"),
            "https://pages.example.org/auth"
        );
    }

    #[test]
    fn a_typo_is_an_error() {
        for vars in [
            ("AUTH_MODE", "account"),
            ("AUTH_MODE", "Accounts"),
            ("MAX_PAGES_PER_ACCOUNT", "0"),
            ("MAX_PAGE_KB", "-1"),
            ("MAX_DB_MB", "1GB"),
        ] {
            assert!(read(&[vars]).is_err(), "{vars:?}");
        }
    }

    #[test]
    fn accounts_need_every_setting_and_the_error_shows_no_value() {
        for (name, _) in &COMPLETE[1..] {
            let error = with((name, "")).unwrap_err();
            assert!(
                error.contains(name) && !error.contains("hunter2"),
                "{error}"
            );
        }
        assert!(!format!("{:?}", read(&COMPLETE)).contains("hunter2"));
    }

    #[test]
    fn the_public_address_is_an_https_origin() {
        for bad in [
            "pages.example.org",
            "http://pages.example.org",
            "http://localhost.example.org",
            "https://pages.example.org/app",
            "https://pages.example.org?x",
            "https://user@pages.example.org",
            "ftp://pages.example.org",
            "https://",
        ] {
            assert!(with(("PUBLIC_URL", bad)).is_err(), "{bad}");
        }
        for good in [
            "http://localhost:3000",
            "http://127.0.0.1:3000",
            "http://[::1]:3000",
        ] {
            assert!(!PublicUrl::parse(good).unwrap().is_https(), "{good}");
        }
    }

    #[test]
    fn images_can_be_turned_off_but_not_by_a_typo() {
        let read = |name: &'static str, value: &'static str| {
            ImageLimits::from_vars(&|asked| (asked == name).then(|| value.to_string()), true)
        };
        let open = |value: Option<&str>| {
            ImageLimits::from_vars(
                &|asked| value.filter(|_| asked == "IMAGE_UPLOADS").map(Into::into),
                false,
            )
        };
        assert_eq!(open(None), Ok(None), "strangers can send");
        assert_eq!(open(Some("on")), Ok(Some(ImageLimits::default())));
        assert_eq!(read("", ""), Ok(Some(ImageLimits::default())));
        assert_eq!(read("IMAGE_UPLOADS", "off"), Ok(None));
        assert!(read("IMAGE_UPLOADS", "false").is_err());
        assert!(read("MAX_IMAGE_KB", "2MB").is_err());
        let limits = read("MAX_IMAGE_KB", "10").unwrap().unwrap();
        assert_eq!(limits.max_image_bytes(), 10 * 1024);
    }

    #[test]
    fn only_known_hosts_are_answered() {
        let hosts = |public: &'static str, allowed: &'static str| {
            Hosts::from_vars(&|name| match name {
                "PUBLIC_URL" => Some(public.into()),
                "ALLOWED_HOSTS" => Some(allowed.into()),
                _ => None,
            })
        };
        let none = Hosts::default();
        for local in [
            "localhost",
            "LOCALHOST:9030",
            "127.0.0.1:3000",
            "[::1]:3000",
        ] {
            assert!(none.know(local), "{local}");
        }
        for other in [
            "pages.example.org",
            "localhost.example.org",
            "127.0.0.1.example.org:3000",
            "localhost@evil.example",
            "evil.example@localhost",
            "192.168.0.2:3000",
            "",
            "a b",
        ] {
            assert!(!none.know(other), "{other}");
        }
        let some = hosts("https://pages.example.org", "Mine.lan, 192.168.0.2:3000").unwrap();
        for known in [
            "pages.example.org",
            "Pages.Example.org:443",
            "mine.lan.",
            "192.168.0.2:8080",
            "localhost",
        ] {
            assert!(some.know(known), "{known}");
        }
        assert!(!some.know("other.lan"));
        assert!(hosts("", "*").unwrap().know("anything.example"));
        for bad in ["https://pages.example.org", "*.lan", "a,*", "a b"] {
            assert!(hosts("", bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn backups_are_off_without_a_directory() {
        let read = |vars: &[(&str, &str)]| {
            BackupConfig::from_vars(&|name| {
                let found = vars.iter().find(|(n, _)| *n == name);
                found.map(|(_, v)| v.to_string())
            })
        };
        assert_eq!(read(&[]), Ok(None));
        assert_eq!(read(&[("BACKUP_DIR", "/b")]).unwrap().unwrap().keep, 7);
        assert!(read(&[("BACKUP_DIR", "/b"), ("BACKUP_KEEP", "0")]).is_err());
    }
}
