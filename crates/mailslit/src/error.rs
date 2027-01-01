//! What can be wrong with a file.

use core::fmt;

/// Why a file, or a part of it, could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes do not start like a compound file.
    NotACompoundFile,
    /// It is a compound file, but it does not hold an Outlook item.
    NotAMessage,
    /// The file ends before something that it refers to.
    Truncated,
    /// A chain of sectors never ends, or visits more sectors than the file has.
    EndlessChain,
    /// A field of the container has a value the format does not allow.
    BadContainer(&'static str),
    /// The texts are in a code page that this library does not know.
    UnknownCodePage(u32),
    /// Compressed RTF that does not follow [MS-OXRTFCP].
    BadCompressedRtf(&'static str),
    /// RTF that cannot be read.
    BadRtf(&'static str),
    /// More of something than this library accepts; see [`crate::Limits`].
    LimitExceeded(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotACompoundFile => f.write_str("not a compound file (OLE2)"),
            Self::NotAMessage => f.write_str("a compound file, but not an Outlook message"),
            Self::Truncated => f.write_str("the file ends too early"),
            Self::EndlessChain => f.write_str("a chain of sectors does not end"),
            Self::BadContainer(what) => write!(f, "damaged compound file: {what}"),
            Self::UnknownCodePage(page) => write!(f, "texts in the unknown code page {page}"),
            Self::BadCompressedRtf(what) => write!(f, "damaged compressed RTF: {what}"),
            Self::BadRtf(what) => write!(f, "damaged RTF: {what}"),
            Self::LimitExceeded(what) => write!(f, "too much for this reader: {what}"),
        }
    }
}

impl core::error::Error for Error {}

/// The result of every function that reads a file.
pub type Result<T> = core::result::Result<T, Error>;
