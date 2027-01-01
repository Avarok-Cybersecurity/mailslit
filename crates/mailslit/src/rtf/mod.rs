//! RTF bodies: unpacking them, and getting back the HTML or the text that they wrap.

mod compressed;
mod fonts;
mod lexer;
mod output;
mod wrapped;

pub use compressed::decompress;
pub use wrapped::{unwrap, Wrapped};
