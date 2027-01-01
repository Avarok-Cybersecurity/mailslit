//! Rectangles with round corners: ISO 32000-1, 8.5.2.

use crate::Rect;

/// How far each corner is rounded, to the side and downwards: upper left, upper right, lower right, lower left.
pub type Corners = [[f32; 2]; 4];

/// How far the handles of a curve are from its ends, as a part of the radius, so that it looks like a circle.
const HANDLE: f32 = 0.5523;

/// A rectangle with round corners.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Shape {
    /// Where it is.
    pub rect: Rect,
    /// How round it is.
    pub corners: Corners,
    /// Only a line of this width along the edge is drawn, on the inner side.
    pub line: Option<f32>,
}

impl Shape {
    /// A filled shape. Corners that do not fit are made smaller, all by the same factor.
    pub fn new(rect: Rect, corners: Corners) -> Self {
        let [[a, e], [b, f], [c, g], [d, h]] = corners;
        let (wide, high) = (rect.width.max(0.0), rect.height.max(0.0));
        let factor = [(wide, a + b), (wide, d + c), (high, e + h), (high, f + g)]
            .into_iter()
            .filter(|(side, sum)| sum > side)
            .fold(1.0f32, |factor, (side, sum)| factor.min(side / sum));
        Shape { rect, corners: corners.map(|corner| corner.map(|one| one * factor)), line: None }
    }

    /// What is left when this much is taken away on the upper, right, lower and left side.
    pub fn inner(&self, [top, right, bottom, left]: [f32; 4]) -> Self {
        let Rect { x, y, width, height } = self.rect;
        let rect = Rect {
            x: x + left,
            y: y + top,
            width: (width - left - right).max(0.0),
            height: (height - top - bottom).max(0.0),
        };
        let less = [[left, top], [right, top], [right, bottom], [left, bottom]];
        let mut corners = self.corners;
        for (corner, less) in corners.iter_mut().zip(less) {
            *corner = [(corner[0] - less[0]).max(0.0), (corner[1] - less[1]).max(0.0)];
        }
        Shape { rect, corners, line: None }
    }

    /// Whether any corner is round.
    pub fn is_round(&self) -> bool {
        self.corners.iter().any(|[across, down]| *across > 0.0 && *down > 0.0)
    }

    /// The operators of the path, with their numbers, on a page of this height.
    pub(crate) fn path(&self, page: f32, mut write: impl FnMut(&[f32], &str)) {
        let Rect { x, y, width, height } = self.rect;
        let (left, right, top, bottom) = (x, x + width, page - y, page - y - height);
        let [a, b, c, d] = self.corners;
        // For each corner: itself, its radii, and the directions to the curve's start and end.
        let corners = [
            ([right, top], b, [-1.0, 0.0], [0.0, -1.0]),
            ([right, bottom], c, [0.0, 1.0], [-1.0, 0.0]),
            ([left, bottom], d, [1.0, 0.0], [0.0, 1.0]),
            ([left, top], a, [0.0, -1.0], [1.0, 0.0]),
        ];
        write(&[left + a[0], top], "m");
        for (corner, radii, back, on) in corners {
            let at = |way: [f32; 2], part: f32| {
                [corner[0] + way[0] * radii[0] * part, corner[1] + way[1] * radii[1] * part]
            };
            write(&at(back, 1.0), "l");
            if radii[0] > 0.0 && radii[1] > 0.0 {
                let (p, q, r) = (at(back, 1.0 - HANDLE), at(on, 1.0 - HANDLE), at(on, 1.0));
                write(&[p[0], p[1], q[0], q[1], r[0], r[1]], "c");
            }
        }
        write(&[], "h");
    }
}
