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

fn read(file: &[u8]) -> Result<Picture, Refused> {
    Picture::read(file, &mut Allowance::for_a_mail())
}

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
        let picture = read(file).unwrap_or_else(|_| panic!("{name}"));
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
        let picture = read(file).unwrap();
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
                let _ = read(&broken);
            }
            let _ = read(&file[..at]);
        }
    }
}

#[test]
fn a_huge_claim_is_refused() {
    let mut file = file!("rgba.png").1.to_vec();
    file[16..24].copy_from_slice(&[0, 0, 0xff, 0xff, 0, 0, 0xff, 0xff]);
    assert_eq!(read(&file), Err(Refused::TooLarge));
}

#[test]
fn a_palette_that_ends_within_a_colour_is_refused() {
    let mut file = file!("palette.bmp").1.to_vec();
    let start = u32_le(&file, 10).unwrap() as usize;
    file[start..].fill(0);
    for left in 0..8 {
        let header = (file.len() - 14 - left) as u32;
        file[14..18].copy_from_slice(&header.to_le_bytes());
        assert_eq!(read(&file).is_ok(), left >= 3, "{left}");
    }
}

#[test]
fn pictures_share_their_allowance() {
    let file = file!("rgba.png").1;
    let count = 13 * 11;
    let mut left = Allowance { pixels: 2 * count + 1, beyond: 0 };
    assert!(Picture::read(file, &mut left).is_ok() && Picture::read(file, &mut left).is_ok());
    assert_eq!(left.pixels, 1);
    assert_eq!(Picture::read(file, &mut left), Err(Refused::TooLarge));
    assert_eq!(left, Allowance { pixels: 1, beyond: 0 }, "what is refused costs nothing");
    // Files that are passed on are not unpacked.
    assert!(Picture::read(file!("photo.jpg").1, &mut left).is_ok());
}

#[test]
fn only_pixels_beyond_the_size_of_the_file_need_more() {
    let mut left = Allowance { pixels: 1000, beyond: 10 };
    assert_eq!(left.take(100, 1, 1), None);
    assert_eq!(left.take(74, 1, 1), Some(74));
    assert_eq!(left, Allowance { pixels: 926, beyond: 0 });
    assert_eq!(left.take(64, 1, 1), Some(64));
    assert_eq!(left.take(65, 1, 1), None);
}

#[test]
fn a_picture_that_claims_more_than_its_data_can_hold_is_refused() {
    let file = file!("few-bytes.png").1;
    let mut left = Allowance::for_a_mail();
    assert_eq!(Picture::read(file, &mut left), Err(Refused::TooLarge));
    assert_eq!(left, Allowance::for_a_mail());
}

#[test]
fn a_picture_that_was_cut_off_keeps_what_it_has() {
    let file = file!("rgba.png").1;
    let at = file.windows(4).position(|part| part == b"IDAT").unwrap();
    let length = u32::from_be_bytes(file[at - 4..at].try_into().unwrap()) as usize;
    let cut = read(&file[..at + 4 + length / 2]).unwrap();
    assert_eq!((cut.width, cut.height), (13, 11));
}
