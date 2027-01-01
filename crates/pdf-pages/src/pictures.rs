//! Pictures as objects of the file.

use crate::image::{packed, Data, Picture};
use crate::object::{Objects, Ref};
use alloc::string::String;
use core::fmt::Write;

pub(crate) fn write(objects: &mut Objects, picture: &Picture) -> Ref {
    let (width, height) = (picture.width, picture.height);
    let size = alloc::format!(
        "/Type/XObject/Subtype/Image/Width {width}/Height {height}/BitsPerComponent 8"
    );
    let space = |colors: u8| match colors {
        1 => "/ColorSpace/DeviceGray",
        3 => "/ColorSpace/DeviceRGB",
        _ => "/ColorSpace/DeviceCMYK",
    };
    let pack = |objects: &mut Objects, colors: u8, more: &str, pixels: &[u8]| {
        let step = usize::from(colors);
        let parameters =
            alloc::format!("/DecodeParms<</Predictor 15/Colors {colors}/Columns {width}>>");
        let entries =
            alloc::format!("{size}{}/Filter/FlateDecode{parameters}{more}", space(colors));
        objects.packed_stream(&entries, &packed(pixels, width as usize * step, step))
    };
    match &picture.data {
        Data::Jpeg { file, colors, inverted } => {
            let decode = if *inverted { "/Decode[1 0 1 0 1 0 1 0]" } else { "" };
            objects.packed_stream(
                &alloc::format!("{size}{}/Filter/DCTDecode{decode}", space(*colors)),
                file,
            )
        }
        Data::Pixels { colors, pixels, alpha } => {
            let mut more = String::new();
            if !alpha.is_empty() {
                let _ = write!(more, "/SMask {}", pack(objects, 1, "", alpha));
            }
            pack(objects, *colors, &more, pixels)
        }
    }
}
