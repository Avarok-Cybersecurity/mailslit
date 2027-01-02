//! Pictures as objects of the file.

use crate::image::{packed, Allowance, Data, Picture, Refused};
use crate::object::{Objects, Ref};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

/// The number of a picture in a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PictureId(pub(crate) usize);

/// What became of the file of a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stored {
    /// It can be drawn.
    Picture {
        /// Its number.
        id: PictureId,
        /// Pixels from left to right.
        width: u32,
        /// Pixels from top to bottom.
        height: u32,
    },
    /// It claims more pixels than are allowed, or than its data can hold.
    TooLarge,
    /// It is damaged, or nothing that can be read: JPEG, PNG, GIF (its first frame) and BMP can.
    Unknown,
}

/// The pictures of a document.
pub(crate) struct Pictures {
    stored: Vec<Ref>,
    /// Every file that was given, so that the same one is unpacked and stored once.
    files: BTreeMap<Vec<u8>, Stored>,
    pub allowance: Allowance,
}

impl Pictures {
    pub fn new(allowance: Allowance) -> Self {
        Pictures { stored: Vec::new(), files: BTreeMap::new(), allowance }
    }

    pub fn add(&mut self, objects: &mut Objects, file: Vec<u8>) -> Stored {
        if let Some(stored) = self.files.get(&file) {
            return *stored;
        }
        let stored = match Picture::read(&file, &mut self.allowance) {
            Ok(picture) => {
                self.stored.push(write(objects, &picture));
                let id = PictureId(self.stored.len() - 1);
                Stored::Picture { id, width: picture.width, height: picture.height }
            }
            Err(Refused::TooLarge) => Stored::TooLarge,
            Err(Refused::Unknown) => Stored::Unknown,
        };
        self.files.insert(file, stored);
        stored
    }

    pub fn too_large(&self) -> usize {
        self.files.values().filter(|stored| **stored == Stored::TooLarge).count()
    }

    /// The names under which pages use them.
    pub fn names(&self) -> String {
        let mut list = String::new();
        for (at, picture) in self.stored.iter().enumerate() {
            let _ = write!(list, "/I{at} {picture}");
        }
        list
    }
}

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
