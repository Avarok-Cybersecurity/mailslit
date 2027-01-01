//! How much of everything a file may hold.

/// Bounds on what one file may ask for. Every one has a fixed value in [`Limits::default`], far above
/// what Outlook writes; a file beyond a limit gives [`crate::Error::LimitExceeded`].
///
/// Memory also stays in proportion to the file without them: all streams together are at most
/// four times as long as the file, and no buffer is sized by a number that was not compared with the length of the file first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Entries in the directory of the container.
    pub entries: usize,
    /// Bytes of RTF after decompression.
    pub rtf_bytes: usize,
    /// Groups inside groups in RTF.
    pub rtf_depth: usize,
    /// Messages inside messages.
    pub embedded_depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self { entries: 1 << 20, rtf_bytes: 1 << 28, rtf_depth: 1 << 12, embedded_depth: 64 }
    }
}
