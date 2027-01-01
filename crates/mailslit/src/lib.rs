#![doc = include_str!("../README.md")]
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod bytes;
pub mod cfb;
mod codepage;
mod error;
mod limits;
pub mod mime;
pub mod msg;
pub mod rtf;

pub use codepage::CodePage;
pub use error::{Error, Result};
pub use limits::Limits;
