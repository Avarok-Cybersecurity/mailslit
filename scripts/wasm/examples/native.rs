//! The same text from the native library.

fn main() {
    match mailslit_wasm_check::summary() {
        Ok(text) => print!("{text}"),
        Err(error) => panic!("{error}"),
    }
}
