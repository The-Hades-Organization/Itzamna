//! The version of the JSON a page is saved as, and how older pages are brought up
//! to date.
//!
//! Every page goes through here when it is read, whether it comes from the
//! database, from the storage of a browser or from the network. An old page is
//! upgraded in memory and written in the new format the next time it is saved, so
//! that opening a page changes nothing on disk.

use serde_json::{Map, Value};

/// The format this version writes, and the newest one it reads.
///
/// To change the format, raise this number, add a step to [`upgrade`], and add a
/// page of the previous format to the tests.
pub const FORMAT: u32 = 2;

/// Starts the message of [`ReadError::Newer`]. A page inside a request or an answer
/// is read by `serde`, which only passes text on.
const NEWER: &str = "page format newer than this version of Itzamna";

/// Why a saved page cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// A newer version of the program saved it. Reading it anyway could drop what
    /// this version does not know about, and the next save would make that final.
    Newer {
        found: u64,
    },
    Invalid(String),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Newer { found } => write!(f, "{NEWER}: {found}, and it reads up to {FORMAT}"),
            Self::Invalid(cause) => write!(f, "not a page: {cause}"),
        }
    }
}

impl std::error::Error for ReadError {}

/// Whether the text of an error comes from [`ReadError::Newer`].
pub fn is_newer_format(error: &str) -> bool {
    error.contains(NEWER)
}

/// Brings a saved page to [`FORMAT`], one version at a time.
pub(crate) fn upgrade(page: &mut Value) -> Result<(), ReadError> {
    let page = page
        .as_object_mut()
        .ok_or_else(|| ReadError::Invalid("not an object".into()))?;
    let found = match page.get("format") {
        // Release 0.1.0 and everything before it wrote no version.
        None => 1,
        Some(format) => format
            .as_u64()
            .filter(|format| *format > 0)
            .ok_or_else(|| ReadError::Invalid(format!("{format} is not a format")))?,
    };
    if found > u64::from(FORMAT) {
        return Err(ReadError::Newer { found });
    }
    if found < 2 {
        to_2(page);
    }
    page.insert("format".into(), FORMAT.into());
    Ok(())
}

/// Format 2 has the version and always has the language. Pages from before there was
/// a choice of language have none, and the builder only spoke Portuguese then.
fn to_2(page: &mut Map<String, Value>) {
    page.entry("lang").or_insert_with(|| "pt-BR".into());
}
