//! Tells what kind of image some bytes are, from the bytes alone.
//!
//! The name and the type a browser sends are whatever the sender wants. What is
//! stored is served with the type found here, and never with the one declared.
//! SVG is left out on purpose: it is a document that can carry scripts.

/// The largest side and area of an image. A few kilobytes can unpack into gigabytes in
/// the browser of whoever opens the page.
const MAX_SIDE: u32 = 16_384;
const MAX_PIXELS: u64 = MAX_MEGAPIXELS as u64 * 1_000_000;
pub const MAX_MEGAPIXELS: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageType {
    Png,
    Jpeg,
    Gif,
    Webp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Not one of the accepted types, or damaged at the start.
    Unknown,
    TooManyPixels,
}

impl ImageType {
    const ALL: [Self; 4] = [Self::Png, Self::Jpeg, Self::Gif, Self::Webp];

    /// Recognizes an image and checks its dimensions.
    pub fn of(bytes: &[u8]) -> Result<Self, Refused> {
        let (kind, width, height) = Self::ALL
            .into_iter()
            .find_map(|kind| {
                let (width, height) = match kind {
                    Self::Png => png(bytes),
                    Self::Jpeg => jpeg(bytes),
                    Self::Gif => gif(bytes),
                    Self::Webp => webp(bytes),
                }?;
                Some((kind, width, height))
            })
            .ok_or(Refused::Unknown)?;
        if width == 0 || height == 0 {
            return Err(Refused::Unknown);
        }
        if width.max(height) > MAX_SIDE || u64::from(width) * u64::from(height) > MAX_PIXELS {
            return Err(Refused::TooManyPixels);
        }
        Ok(kind)
    }

    /// Also what the database stores.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Gif => "gif",
            Self::Webp => "webp",
        }
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.extension() == extension)
    }

    pub fn content_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
        }
    }
}

/// `N` bytes from `at`, or `None` past the end.
fn take<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn png(bytes: &[u8]) -> Option<(u32, u32)> {
    // The signature, then a header chunk of 13 bytes, which has to come first.
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") {
        return None;
    }
    Some((
        u32::from_be_bytes(take(bytes, 16)?),
        u32::from_be_bytes(take(bytes, 20)?),
    ))
}

fn gif(bytes: &[u8]) -> Option<(u32, u32)> {
    if !bytes.starts_with(b"GIF87a") && !bytes.starts_with(b"GIF89a") {
        return None;
    }
    Some((
        u16::from_le_bytes(take(bytes, 6)?).into(),
        u16::from_le_bytes(take(bytes, 8)?).into(),
    ))
}

/// Walks the segments up to the one that has the dimensions.
fn jpeg(bytes: &[u8]) -> Option<(u32, u32)> {
    if !bytes.starts_with(b"\xff\xd8\xff") {
        return None;
    }
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xff {
            return None;
        }
        let marker = *bytes.get(at + 1)?;
        match marker {
            // Padding before a marker.
            0xff => {
                at += 1;
                continue;
            }
            0xc0..=0xcf if !matches!(marker, 0xc4 | 0xc8 | 0xcc) => {
                let height = u16::from_be_bytes(take(bytes, at + 5)?);
                let width = u16::from_be_bytes(take(bytes, at + 7)?);
                return Some((width.into(), height.into()));
            }
            // The pixels, or the end, before any dimensions.
            0x00..=0x01 | 0xd0..=0xda => return None,
            _ => {}
        }
        let length = u16::from_be_bytes(take(bytes, at + 2)?);
        if length < 2 {
            return None;
        }
        at += 2 + usize::from(length);
    }
}

fn webp(bytes: &[u8]) -> Option<(u32, u32)> {
    if !bytes.starts_with(b"RIFF") || take(bytes, 8)? != *b"WEBP" {
        return None;
    }
    let u24 = |at| {
        let [a, b, c] = take(bytes, at)?;
        Some(u32::from_le_bytes([a, b, c, 0]))
    };
    match &take(bytes, 12)? {
        b"VP8 " if take(bytes, 23)? == [0x9d, 0x01, 0x2a] => {
            let side = |at| Some(u32::from(u16::from_le_bytes(take(bytes, at)?) & 0x3fff));
            Some((side(26)?, side(28)?))
        }
        b"VP8L" if *bytes.get(20)? == 0x2f => {
            let bits = u32::from_le_bytes(take(bytes, 21)?);
            Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
        }
        b"VP8X" => Some((u24(24)? + 1, u24(27)? + 1)),
        _ => None,
    }
}

/// Small images for the tests, as complete as the checks need.
#[cfg(test)]
pub mod samples {
    pub fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes.extend(b"\x08\x06\0\0\0....");
        bytes
    }

    pub fn jpeg(width: u16, height: u16) -> Vec<u8> {
        // An application segment, padding and a table come before the dimensions.
        let mut bytes = b"\xff\xd8\xff\xe0\0\x04JF\xff\xff\xdb\0\x03x\xff\xc2\0\x0b\x08".to_vec();
        bytes.extend(height.to_be_bytes());
        bytes.extend(width.to_be_bytes());
        bytes.extend(b"\x01\0\0\0\xff\xd9");
        bytes
    }

    pub fn gif(width: u16, height: u16) -> Vec<u8> {
        let mut bytes = b"GIF89a".to_vec();
        bytes.extend(width.to_le_bytes());
        bytes.extend(height.to_le_bytes());
        bytes
    }

    pub fn webp(chunk: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut bytes = b"RIFF\0\0\0\0WEBP".to_vec();
        bytes.extend(chunk);
        bytes.extend([0; 4]);
        bytes.extend(data);
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_type_and_the_dimensions_come_from_the_bytes() {
        assert_eq!(png(&samples::png(3, 5)), Some((3, 5)));
        assert_eq!(jpeg(&samples::jpeg(300, 5)), Some((300, 5)));
        assert_eq!(gif(&samples::gif(300, 5)), Some((300, 5)));
        let lossy = samples::webp(b"VP8 ", b"\0\0\0\x9d\x01\x2a\x2c\x01\x05\0");
        assert_eq!(webp(&lossy), Some((300, 5)));
        let lossless = samples::webp(b"VP8L", &[0x2f, 0x2b, 0x01, 0x01, 0]);
        assert_eq!(webp(&lossless), Some((300, 5)));
        let extended = samples::webp(b"VP8X", &[0, 0, 0, 0, 0x2b, 0x01, 0, 4, 0, 0]);
        assert_eq!(webp(&extended), Some((300, 5)));

        for (bytes, kind) in [
            (samples::png(3, 5), ImageType::Png),
            (samples::jpeg(3, 5), ImageType::Jpeg),
            (samples::gif(3, 5), ImageType::Gif),
            (lossy, ImageType::Webp),
        ] {
            assert_eq!(ImageType::of(&bytes), Ok(kind));
            assert_eq!(ImageType::from_extension(kind.extension()), Some(kind));
        }
    }

    #[test]
    fn anything_else_is_refused() {
        for bytes in [
            &b""[..],
            b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>",
            b"<?xml version=\"1.0\"?><svg/>",
            b"<!DOCTYPE html><script>alert(1)</script>",
            b"PK\x03\x04",
            b"%PDF-1.7",
            b"BM",
            b"\xff\xd8\xff\xda\0\x02",
            b"\xff\xd8\xff\xe0\0\0\0\0",
            b"RIFF\0\0\0\0WAVEfmt ",
            // Pieces of the real thing in the wrong place.
            b" \x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01",
            b"\x89PNG\r\n\x1a\n\0\0\0\rIDAT\0\0\0\x01\0\0\0\x01",
        ] {
            assert_eq!(ImageType::of(bytes), Err(Refused::Unknown), "{bytes:?}");
        }
        assert_eq!(ImageType::of(&samples::gif(0, 5)), Err(Refused::Unknown));
    }

    #[test]
    fn a_header_cut_short_is_refused_without_a_panic() {
        for whole in [
            samples::png(1, 1),
            samples::jpeg(1, 1),
            samples::gif(1, 1),
            samples::webp(b"VP8X", &[0; 10]),
            samples::webp(b"VP8L", &[0x2f, 0, 0, 0, 0]),
            samples::webp(b"VP8 ", b"\0\0\0\x9d\x01\x2a\x01\0\x01\0"),
        ] {
            for length in 0..whole.len() {
                let _ = ImageType::of(&whole[..length]);
            }
            assert!(ImageType::of(&whole[..9]).is_err());
        }
    }

    #[test]
    fn an_image_that_unpacks_into_gigabytes_is_refused() {
        let huge = ImageType::of(&samples::png(u32::MAX, u32::MAX));
        assert_eq!(huge, Err(Refused::TooManyPixels));
        let long = ImageType::of(&samples::png(20_000, 1));
        assert_eq!(long, Err(Refused::TooManyPixels));
        let large = ImageType::of(&samples::png(10_000, 5_001));
        assert_eq!(large, Err(Refused::TooManyPixels));
        assert!(ImageType::of(&samples::png(10_000, 5_000)).is_ok());
    }
}
