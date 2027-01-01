//! The small pictures of tests/data were written by ImageMagick, which also gave their pixels.

use super::*;

const SIZE: usize = 13 * 11 * 4;
const EXPECTED: &[u8] = include_bytes!("../../tests/data/expected.bin");

macro_rules! file {
    ($name:literal) => {
        ($name, include_bytes!(concat!("../../tests/data/", $name)) as &[u8])
    };
}

const FILES: [(&str, &[u8]); 9] = [
    file!("clear.gif"),
    file!("deep.png"),
    file!("gray2.png"),
    file!("inter.gif"),
    file!("interlaced.png"),
    file!("palette.bmp"),
    file!("palette.png"),
    file!("plain.bmp"),
    file!("rgba.png"),
];

fn rgba(picture: &Picture) -> Vec<u8> {
    let Data::Pixels { colors, pixels, alpha } = &picture.data else { panic!("not decoded") };
    let step = usize::from(*colors);
    let alpha = alpha.iter().copied().chain(core::iter::repeat(255));
    pixels
        .chunks_exact(step)
        .zip(alpha)
        .flat_map(|(p, a)| [p[0], p[step / 2], p[step - 1], a])
        .collect()
}

#[test]
fn every_format_has_the_pixels_that_another_program_sees() {
    for ((name, file), expected) in FILES.iter().zip(EXPECTED.chunks_exact(SIZE)) {
        let picture = Picture::read(file).unwrap_or_else(|| panic!("{name}"));
        assert_eq!((picture.width, picture.height), (13, 11), "{name}");
        for (at, (ours, theirs)) in rgba(&picture).chunks(4).zip(expected.chunks(4)).enumerate() {
            // What is not visible has no colour.
            assert!(
                ours == theirs || (ours[3] == 0 && theirs[3] == 0),
                "{name} {at} {ours:?} {theirs:?}"
            );
        }
    }
}

#[test]
fn jpeg_is_passed_on() {
    for (file, count) in [(file!("photo.jpg").1, 3), (file!("cmyk.jpg").1, 4)] {
        let picture = Picture::read(file).unwrap();
        assert_eq!((picture.width, picture.height), (13, 11));
        assert!(matches!(picture.data, Data::Jpeg { colors, .. } if colors == count));
    }
}

#[test]
fn damaged_files_end() {
    for (_, file) in FILES.into_iter().chain([file!("photo.jpg")]) {
        for at in 0..file.len() {
            let mut broken = file.to_vec();
            for bits in [0x01, 0x80, 0xff] {
                broken[at] ^= bits;
                let _ = Picture::read(&broken);
            }
            let _ = Picture::read(&file[..at]);
        }
    }
}

#[test]
fn a_huge_claim_is_refused() {
    let mut file = file!("rgba.png").1.to_vec();
    file[16..24].copy_from_slice(&[0, 0, 0xff, 0xff, 0, 0, 0xff, 0xff]);
    assert_eq!(Picture::read(&file), None);
}

#[test]
fn a_palette_that_ends_within_a_colour_is_refused() {
    let mut file = file!("palette.bmp").1.to_vec();
    let start = u32_le(&file, 10).unwrap() as usize;
    file[start..].fill(0);
    for left in 0..8 {
        let header = (file.len() - 14 - left) as u32;
        file[14..18].copy_from_slice(&header.to_le_bytes());
        assert_eq!(Picture::read(&file).is_some(), left >= 3, "{left}");
    }
}
