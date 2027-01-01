//! What is drawn around a box: its background and its borders.

use super::Flow;
use crate::css::{Length, Look};
use crate::strip::Item;
use pdf_pages::{Color, Rect, Shape};

/// A place with the corners that an element asks for.
pub(super) fn shape(look: &Look, area: Rect) -> Shape {
    let corners = look.corners.map(|radius| match radius {
        Length::Points(points) => [points.max(0.0); 2],
        Length::Part(part) => [part.max(0.0) * area.width, part.max(0.0) * area.height],
        Length::Auto => [0.0; 2],
    });
    Shape::new(area, corners)
}

impl Flow<'_> {
    /// Draws the background behind the items from `start` on, and the borders over them.
    pub(super) fn paint(&mut self, look: &Look, area: Rect, start: usize, shown: [bool; 4]) {
        if look.hidden {
            return;
        }
        let shape = shape(look, area);
        if look.clipped && shape.is_round() {
            let inner = shape.inner(look.border.map(|border| border.size()));
            self.items[start..].iter_mut().for_each(|item| clip(item, &inner));
        }
        if let Some(color) = look.background.filter(|_| area.height > 0.0) {
            self.items.insert(start, filled(shape, color));
        }
        let border = look.border[0];
        if shape.is_round() && shown == [true; 4] && look.border == [border; 4] {
            if border.size() > 0.0 {
                let line = Shape { line: Some(border.width), ..shape };
                self.items.push(Item::Shape(line, border.color.unwrap_or(look.color)));
            }
            return;
        }
        for (at, border) in
            look.border.iter().enumerate().filter(|(at, border)| shown[*at] && border.size() > 0.0)
        {
            let color: Color = border.color.unwrap_or(look.color);
            let size = border.width;
            let Rect { x, y, width, height } = area;
            self.items.push(Item::Rect(
                match at {
                    0 => Rect { x, y, width, height: size },
                    1 => Rect { x: x + width - size, y, width: size, height },
                    2 => Rect { x, y: y + height - size, width, height: size },
                    _ => Rect { x, y, width: size, height },
                },
                color,
            ));
        }
    }
}

fn filled(shape: Shape, color: Color) -> Item {
    if shape.is_round() {
        Item::Shape(shape, color)
    } else {
        Item::Rect(shape.rect, color)
    }
}

/// Gives a background or a picture that lies in a corner of the box around it the roundness of that corner.
fn clip(item: &mut Item, around: &Shape) {
    let (rect, own) = match item {
        Item::Rect(rect, _) => (*rect, Default::default()),
        Item::Picture(shape, _) => (shape.rect, shape.corners),
        Item::Shape(shape, _) if shape.line.is_none() => (shape.rect, shape.corners),
        _ => return,
    };
    let near = |a: f32, b: f32| (a - b).abs() < 0.5;
    let (out, mut corners) = (around.rect, own);
    let left = near(rect.x, out.x);
    let right = near(rect.x + rect.width, out.x + out.width);
    let top = near(rect.y, out.y);
    let bottom = near(rect.y + rect.height, out.y + out.height);
    for (at, lies) in
        [top && left, top && right, bottom && right, bottom && left].into_iter().enumerate()
    {
        if lies {
            corners[at] = [0, 1].map(|way| own[at][way].max(around.corners[at][way]));
        }
    }
    if corners != own {
        let shape = Shape::new(rect, corners);
        match item {
            Item::Rect(_, color) => *item = Item::Shape(shape, *color),
            Item::Picture(old, _) | Item::Shape(old, _) => *old = shape,
            _ => {}
        }
    }
}
