//! The types a property can have ([MS-OXCDATA] 2.11.1).

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// 100-nanosecond steps since 1 January 1601, UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileTime(pub u64);

impl FileTime {
    /// Seconds between 1601 and 1970.
    const TO_UNIX: i64 = 11_644_473_600;
    const PER_SECOND: u64 = 10_000_000;

    /// Seconds since 1 January 1970, UTC, and the nanoseconds that follow them.
    pub fn to_unix(self) -> (i64, u32) {
        let seconds = (self.0 / Self::PER_SECOND) as i64 - Self::TO_UNIX;
        (seconds, (self.0 % Self::PER_SECOND) as u32 * 100)
    }
}

/// A GUID in the order in which Windows stores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Guid(pub [u8; 16]);

impl Guid {
    /// The GUID that is written `{aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee}`.
    pub const fn new(a: u32, b: u16, c: u16, d: [u8; 8]) -> Self {
        let (a, b, c) = (a.to_le_bytes(), b.to_le_bytes(), c.to_le_bytes());
        Self([
            a[0], a[1], a[2], a[3], b[0], b[1], c[0], c[1], d[0], d[1], d[2], d[3], d[4], d[5],
            d[6], d[7],
        ])
    }
}

/// `{00020329-0000-0000-C000-000000000046}`.
impl fmt::Display for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("{")?;
        for (i, at) in
            [3, 2, 1, 0, 5, 4, 7, 6, 8, 9, 10, 11, 12, 13, 14, 15].into_iter().enumerate()
        {
            if matches!(i, 4 | 6 | 8 | 10) {
                f.write_str("-")?;
            }
            write!(f, "{:02X}", self.0[at])?;
        }
        f.write_str("}")
    }
}

/// The value of a property.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// `PtypInteger16`
    I16(i16),
    /// `PtypInteger32`
    I32(i32),
    /// `PtypFloating32`
    F32(f32),
    /// `PtypFloating64`
    F64(f64),
    /// `PtypCurrency`: ten-thousandths.
    Currency(i64),
    /// `PtypFloatingTime`: days since 30 December 1899.
    FloatingTime(f64),
    /// `PtypErrorCode`
    ErrorCode(u32),
    /// `PtypBoolean`
    Bool(bool),
    /// `PtypInteger64`
    I64(i64),
    /// `PtypTime`
    Time(FileTime),
    /// `PtypGuid`
    Guid(Guid),
    /// `PtypString` and `PtypString8`
    Text(String),
    /// `PtypBinary`
    Binary(Vec<u8>),
    /// Any `PtypMultiple…`
    Multiple(Vec<Value>),
}

/// The type number of a property tag.
pub(super) mod ptyp {
    pub const I16: u16 = 0x0002;
    pub const I32: u16 = 0x0003;
    pub const F32: u16 = 0x0004;
    pub const F64: u16 = 0x0005;
    pub const CURRENCY: u16 = 0x0006;
    pub const FLOATING_TIME: u16 = 0x0007;
    pub const ERROR: u16 = 0x000A;
    pub const BOOL: u16 = 0x000B;
    pub const OBJECT: u16 = 0x000D;
    pub const I64: u16 = 0x0014;
    pub const STRING8: u16 = 0x001E;
    pub const STRING: u16 = 0x001F;
    pub const TIME: u16 = 0x0040;
    pub const GUID: u16 = 0x0048;
    pub const BINARY: u16 = 0x0102;
    /// Added to a type: many values of it.
    pub const MULTIPLE: u16 = 0x1000;
}

/// Reads a value of fixed length from the start of `raw`.
pub(super) fn fixed(kind: u16, raw: &[u8]) -> Option<Value> {
    use crate::bytes::{array_at, u16_at, u32_at, u64_at};
    Some(match kind {
        ptyp::I16 => Value::I16(u16_at(raw, 0)? as i16),
        ptyp::I32 => Value::I32(u32_at(raw, 0)? as i32),
        ptyp::F32 => Value::F32(f32::from_bits(u32_at(raw, 0)?)),
        ptyp::F64 => Value::F64(f64::from_bits(u64_at(raw, 0)?)),
        ptyp::CURRENCY => Value::Currency(u64_at(raw, 0)? as i64),
        ptyp::FLOATING_TIME => Value::FloatingTime(f64::from_bits(u64_at(raw, 0)?)),
        ptyp::ERROR => Value::ErrorCode(u32_at(raw, 0)?),
        ptyp::BOOL => Value::Bool(u16_at(raw, 0)? != 0),
        ptyp::I64 => Value::I64(u64_at(raw, 0)? as i64),
        ptyp::TIME => Value::Time(FileTime(u64_at(raw, 0)?)),
        ptyp::GUID => Value::Guid(Guid(array_at(raw, 0)?)),
        _ => return None,
    })
}

/// How many bytes one value of a fixed length takes in an array of them.
pub(super) fn width(kind: u16) -> Option<usize> {
    Some(match kind {
        ptyp::I16 => 2,
        ptyp::I32 | ptyp::F32 => 4,
        ptyp::F64 | ptyp::CURRENCY | ptyp::FLOATING_TIME | ptyp::I64 | ptyp::TIME => 8,
        ptyp::GUID => 16,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_guid_in_both_forms() {
        let it = Guid::new(0x0002_0329, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
        assert_eq!(it.to_string(), "{00020329-0000-0000-C000-000000000046}");
        assert_eq!(it.0[..4], [0x29, 0x03, 0x02, 0x00]);
    }

    #[test]
    fn the_unix_epoch() {
        assert_eq!(FileTime(116_444_736_000_000_000).to_unix(), (0, 0));
        assert_eq!(FileTime(116_444_736_000_000_001).to_unix(), (0, 100));
        assert_eq!(FileTime(0).to_unix(), (-11_644_473_600, 0));
        assert_eq!(FileTime(u64::MAX).to_unix().1, 955_161_500);
    }
}
