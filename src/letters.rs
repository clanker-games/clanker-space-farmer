//! Text in the game's own two letterings, drawn as shapes so it is as smooth as the art.
//! A button's mark, `{a}`, is drawn as a key cap with the engine's own small letters, since
//! only the window knows which device the player holds.

use crate::glyphs::{Glyph, LOUD, MORE, PLAIN};
use crate::pen::{grown, pal::*, rr};
use engine::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Face {
    /// Titles and numbers.
    Loud,
    /// Everything else.
    Plain,
}

fn glyph(face: Face, c: char) -> &'static Glyph {
    let code = c as usize;
    let index = match MORE.iter().position(|&m| m == c) {
        Some(more) => 95 + more,
        None if (32..127).contains(&code) => code - 32,
        None => 31, // a question mark
    };
    if face == Face::Loud {
        &LOUD[index]
    } else {
        &PLAIN[index]
    }
}

/// Whether there is a letter for it.
#[cfg(test)]
pub(crate) fn has(c: char) -> bool {
    MORE.contains(&c) || (32..127).contains(&(c as usize))
}

/// A piece of a line: words, or a button's mark.
fn pieces(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        if open > 0 {
            out.push(&rest[..open]);
        }
        out.push(&rest[open..=open + close]);
        rest = &rest[open + close + 1..];
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

/// The engine's letters are 8 pixels wide times this.
fn cap_scale(size: f32) -> u32 {
    if size >= 30.0 {
        3
    } else if size >= 17.0 {
        2
    } else {
        1
    }
}

fn cap_width(mark: &str, size: f32) -> f32 {
    let s = cap_scale(size) as f32;
    // an action of the game's own is as wide as the longer of its two names
    let own = <crate::World as Game>::ACTIONS
        .iter()
        .find(|action| action.mark() == mark)
        .map(buttons::field_of);
    own.unwrap_or_else(|| buttons::shown_len(mark)) as f32 * 8.0 * s + 6.0 * s
}

pub fn width(face: Face, text: &str, size: f32) -> f32 {
    pieces(text)
        .iter()
        .map(|piece| {
            if piece.starts_with('{') {
                cap_width(piece, size)
            } else {
                piece
                    .chars()
                    .map(|c| f32::from(glyph(face, c).0))
                    .sum::<f32>()
                    * size
                    / 1000.0
            }
        })
        .sum()
}

/// The outlines of a word whose middle is at `x` on the line `y`, for a pen to paint on a sign.
pub fn outlines(face: Face, x: f32, y: f32, size: f32, text: &str) -> Vec<Vec<Vec2>> {
    let k = size / 1000.0;
    let mut x = x - width(face, text, size) / 2.0;
    let mut out = Vec::new();
    for c in text.chars() {
        let (step, parts) = glyph(face, c);
        out.extend(parts.iter().map(|part| {
            let at = |&(px, py): &(i16, i16)| vec2(x + f32::from(px) * k, y + f32::from(py) * k);
            part.iter().map(at).collect::<Vec<Vec2>>()
        }));
        x += f32::from(*step) * k;
    }
    out
}

/// Draws `text` from `x` on the line `y` its letters stand on, and gives where it ends.
pub fn text(
    d: &mut DrawList,
    face: Face,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
    text: &str,
) -> f32 {
    put(d, face, x, y, size, color, None, text)
}

pub fn centered(d: &mut DrawList, face: Face, x: f32, y: f32, size: f32, color: Color, text: &str) {
    put(
        d,
        face,
        x - width(face, text, size) / 2.0,
        y,
        size,
        color,
        None,
        text,
    );
}

/// Centered, with ink round the letters `ink` wide.
#[allow(clippy::too_many_arguments)]
pub fn inked(
    d: &mut DrawList,
    face: Face,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
    ink: f32,
    text: &str,
) {
    let x = x - width(face, text, size) / 2.0;
    put(d, face, x, y, size, color, Some(ink), text);
}

#[allow(clippy::too_many_arguments)]
fn put(
    d: &mut DrawList,
    face: Face,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
    ink: Option<f32>,
    text: &str,
) -> f32 {
    let k = size / 1000.0;
    let passes: &[bool] = if ink.is_some() {
        &[true, false]
    } else {
        &[false]
    };
    let mut end = x;
    for &inking in passes {
        let mut x = x;
        for piece in pieces(text) {
            if piece.starts_with('{') {
                if !inking {
                    cap(d, piece, x, y, size);
                }
                x += cap_width(piece, size);
                continue;
            }
            for c in piece.chars() {
                let (step, parts) = glyph(face, c);
                for part in *parts {
                    let points: Vec<Vec2> = part
                        .iter()
                        .map(|&(px, py)| vec2(x + f32::from(px) * k, y + f32::from(py) * k))
                        .collect();
                    if inking {
                        d.polygon(&grown(&points, ink.unwrap_or(0.0)), INK)
                            .tag("text", 0);
                    } else {
                        d.polygon(&points, color).tag("text", 0);
                    }
                }
                x += f32::from(*step) * k;
            }
        }
        end = x;
    }
    end
}

fn cap(d: &mut DrawList, mark: &str, x: f32, y: f32, size: f32) {
    let s = cap_scale(size) as f32;
    let w = cap_width(mark, size) - 2.0 * s;
    let (h, top) = (12.0 * s, y - size * 0.36 - 6.0 * s);
    d.polygon(&rr(x, top, w, h + 1.5 * s, 3.0 * s), INK)
        .tag("text", 0);
    d.polygon(
        &rr(x + s, top + s, w - 2.0 * s, h - 2.0 * s, 2.2 * s),
        GLOVE,
    )
    .tag("text", 0);
    d.text_scaled(
        vec2((x + 2.6 * s).round(), (top + 2.0 * s).round()),
        mark,
        s as u32,
        INK,
    )
    .tag("text", 0);
}
