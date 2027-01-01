//! The names that code pages have in mail headers.

use super::CodePage;

impl CodePage {
    /// The code page that a mail calls by this name.
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim().to_ascii_lowercase();
        let number = match name.as_str() {
            "us-ascii" | "ascii" => 20127,
            "utf-8" | "utf8" => 65001,
            "shift_jis" | "shift-jis" | "x-sjis" | "sjis" | "windows-31j" | "cp932" => 932,
            "gb2312" | "gbk" | "x-gbk" | "cp936" => 936,
            "euc-kr" | "ks_c_5601-1987" | "cp949" => 949,
            "big5" | "x-x-big5" | "cp950" => 950,
            "koi8-r" => 20866,
            "koi8-u" => 21866,
            "macintosh" => 10000,
            // "iso-8859-15" has the number 28605, "windows-1252" and "cp1252" the number 1252.
            _ => {
                let (base, digits) = ["iso-8859-", "iso8859-", "windows-", "cp", "ibm"]
                    .iter()
                    .find_map(|start| Some((*start, name.strip_prefix(start)?)))?;
                let number = digits.parse::<u32>().ok()?;
                if base.starts_with("iso") {
                    28590_u32.checked_add(number)?
                } else {
                    number
                }
            }
        };
        Self::from_number(number)
    }
}
