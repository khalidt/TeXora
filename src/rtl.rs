//! Right-to-left text: Arabic, Persian, Hebrew and their relatives. egui joins the letters of each word
//! and writes the word from right to left, but it places the words of a line from left to right, so a
//! sentence reads backwards. Here the words of each line are put in the order the Unicode
//! bidirectional algorithm gives them: a right-to-left sentence runs from right to left, and a
//! left-to-right line, such as LaTeX code, keeps its order around the right-to-left words in it.
//!
//! Only where things are drawn changes: the text itself, what is copied and what is saved stay as
//! they are. The LaTeX editor lays its text out with `order`, so its cursor follows the words; all
//! other painted text is put in order at the end of each frame. The notes editor has its own layout
//! for this (`rtl_edit`); both take the kind of each character from the same Unicode tables.
use egui::epaint::text::Glyph;
use egui::{Context, Galley, LayerId, Shape};
use std::sync::{Arc, Mutex};
use unicode_bidi::{bidi_class, BidiClass};

pub fn install(ctx: &Context) {
    ctx.on_end_pass("texora::rtl", Arc::new(|ui| order_painted(ui.ctx())));
}

/// Whether a text has right-to-left letters. Text without them, nearly all of it, is not looked at again.
pub fn has_rtl(text: &str) -> bool {
    !text.is_ascii() && text.chars().any(right_to_left)
}

/// Letters written from right to left: Arabic, Hebrew, Syriac, Thaana and the like.
fn right_to_left(c: char) -> bool {
    matches!(bidi_class(c), BidiClass::R | BidiClass::AL)
}

/// Letters written from left to right, such as Latin, Greek, Chinese or Korean.
fn left_to_right(c: char) -> bool {
    bidi_class(c) == BidiClass::L
}

/// Digits, which keep their own left-to-right order inside right-to-left text.
fn digit(c: char) -> bool {
    matches!(bidi_class(c), BidiClass::EN | BidiClass::AN)
}

/// The same text with its words in reading order. Galleys already put in order, and those without
/// right-to-left letters, are given back as they are.
pub fn order(galley: Arc<Galley>) -> Arc<Galley> {
    if !has_rtl(&galley.job.text) {
        return galley;
    }
    // Laid out text comes from egui's cache, so the same one comes back every frame: keep the answer.
    static DONE: Mutex<Vec<(Arc<Galley>, Arc<Galley>)>> = Mutex::new(Vec::new());
    let mut done = DONE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, out)) = done.iter().find(|(from, out)| Arc::ptr_eq(from, &galley) || Arc::ptr_eq(out, &galley)) {
        return out.clone();
    }
    let mut out = galley.clone();
    order_rows(Arc::make_mut(&mut out));
    if done.len() >= 64 {
        done.remove(0);
    }
    done.push((galley, out.clone()));
    out
}

fn order_painted(ctx: &Context) {
    let mut layers: Vec<LayerId> = ctx.memory(|m| m.layer_ids().collect());
    if !layers.contains(&LayerId::background()) {
        layers.push(LayerId::background());
    }
    for layer in layers {
        let found: Vec<(usize, Shape)> = ctx.graphics(|g| {
            let all = g.get(layer).into_iter().flat_map(|l| l.all_entries().enumerate());
            all.filter(|(_, s)| any_rtl(&s.shape)).map(|(i, s)| (i, s.shape.clone())).collect()
        });
        if found.is_empty() {
            continue;
        }
        ctx.graphics_mut(|g| {
            if let Some(list) = g.get_mut(layer) {
                for (i, mut shape) in found {
                    each_text(&mut shape, &mut |g| *g = order(g.clone()));
                    list.mutate_shape(egui::layers::ShapeIdx(i), |s| s.shape = shape);
                }
            }
        });
    }
}

fn any_rtl(shape: &Shape) -> bool {
    match shape {
        Shape::Text(t) => has_rtl(&t.galley.job.text),
        Shape::Vec(all) => all.iter().any(any_rtl),
        _ => false,
    }
}

fn each_text(shape: &mut Shape, f: &mut impl FnMut(&mut Arc<Galley>)) {
    match shape {
        Shape::Text(t) => f(&mut t.galley),
        Shape::Vec(all) => all.iter_mut().for_each(|s| each_text(s, f)),
        _ => {}
    }
}

/// How a piece of a line reads.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Right,
    Left,
    Number,
    Neutral,
}

fn kind_of(chars: impl Iterator<Item = char>) -> Kind {
    let (mut number, mut left) = (false, false);
    for c in chars {
        if right_to_left(c) {
            return Kind::Right;
        }
        left |= left_to_right(c);
        number |= digit(c);
    }
    if left {
        Kind::Left
    } else if number {
        Kind::Number
    } else {
        Kind::Neutral
    }
}

/// Glyphs drawn from one font, side by side. egui shapes such a piece as one run, so a right-to-left
/// word in it already stands from right to left; it moves as a whole.
fn same_font(a: &Glyph, b: &Glyph) -> bool {
    a.font_face_ascent == b.font_face_ascent && a.font_face_height == b.font_face_height
}

fn order_rows(galley: &mut Galley) {
    let pixel = 1.0 / galley.pixels_per_point.max(0.1);
    let mut base_right: Option<bool> = None;
    for at in 0..galley.rows.len() {
        // A paragraph runs to the next new line, and reads the way its first letter does.
        if base_right.is_none() {
            let rest = galley.rows[at..].iter();
            let mut first = None;
            for row in rest {
                first = row.glyphs.iter().map(|g| g.chr).find(|&c| right_to_left(c) || left_to_right(c));
                if first.is_some() || row.ends_with_newline {
                    break;
                }
            }
            base_right = Some(first.is_some_and(right_to_left));
        }
        let ends_paragraph = galley.rows[at].ends_with_newline;
        if galley.rows[at].glyphs.iter().any(|g| right_to_left(g.chr)) {
            let row = Arc::make_mut(&mut galley.rows[at].row);
            order_row(&mut row.glyphs, &mut row.visuals, base_right == Some(true), pixel);
        }
        if ends_paragraph {
            base_right = None;
        }
    }
}

fn order_row(glyphs: &mut [Glyph], visuals: &mut egui::epaint::text::RowVisuals, base_right: bool, pixel: f32) {
    if glyphs.is_empty() {
        return;
    }
    // The pieces of the line: (first glyph, one past the last, kind). A right-to-left word stays whole,
    // as the shaper wrote it; other text is split where letters, numbers and spaces or punctuation
    // meet, so that a full stop after a number goes where the algorithm puts it.
    let mut pieces: Vec<(usize, usize, Kind)> = vec![];
    let mut start = 0;
    for i in 1..=glyphs.len() {
        if i == glyphs.len() || !same_font(&glyphs[i - 1], &glyphs[i]) {
            match kind_of(glyphs[start..i].iter().map(|g| g.chr)) {
                Kind::Right => pieces.push((start, i, Kind::Right)),
                _ => {
                    let mut from = start;
                    for k in start + 1..=i {
                        let kind = |g: &Glyph| kind_of(std::iter::once(g.chr));
                        // A glyph of no width belongs to the letter before it.
                        if k == i || (glyphs[k].advance_width > 0.0 && kind(&glyphs[k]) != kind(&glyphs[k - 1])) {
                            pieces.push((from, k, kind_of(glyphs[from..k].iter().map(|g| g.chr))));
                            from = k;
                        }
                    }
                }
            }
            start = i;
        }
    }
    let levels = levels(&pieces.iter().map(|p| p.2).collect::<Vec<_>>(), base_right);

    // Rule L2 of the algorithm: from the highest level down, turn round every stretch at that level or above.
    let mut order: Vec<usize> = (0..pieces.len()).collect();
    let top = levels.iter().copied().max().unwrap_or(0);
    for level in (1..=top).rev() {
        let mut i = 0;
        while i < order.len() {
            if levels[order[i]] >= level {
                let mut j = i;
                while j < order.len() && levels[order[j]] >= level {
                    j += 1;
                }
                order[i..j].reverse();
                i = j;
            } else {
                i += 1;
            }
        }
    }

    let vertex_start = |g: usize| if g < glyphs.len() { glyphs[g].first_vertex as usize } else { visuals.glyph_vertex_range.end };
    let ranges: Vec<std::ops::Range<usize>> = pieces.iter().map(|p| vertex_start(p.0)..vertex_start(p.1)).collect();
    let left_of = |p: usize| glyphs[pieces[p].0].pos.x;
    // The room a piece takes is the step to the next one as egui placed them, so the line keeps its width.
    let room_of = |p: usize| if p + 1 < pieces.len() { left_of(p + 1) - left_of(p) } else { glyphs[pieces[p].1 - 1].max_x() - left_of(p) };
    let mut x = glyphs[0].pos.x;
    let mut moves = vec![0.0f32; pieces.len()];
    for &p in &order {
        moves[p] = ((x - left_of(p)) / pixel).round() * pixel;
        x += room_of(p);
    }
    for (p, &(a, b, kind)) in pieces.iter().enumerate() {
        let dx = moves[p];
        if dx != 0.0 {
            for g in &mut glyphs[a..b] {
                g.pos.x += dx;
            }
            if let Some(vertices) = visuals.mesh.vertices.get_mut(ranges[p].clone()) {
                for v in vertices {
                    v.pos.x += dx;
                }
            }
        }
        // The shaper writes a right-to-left word backwards, numbers in it too: put the digits back.
        if kind == Kind::Right {
            digits_forward(&mut glyphs[a..b], &mut visuals.mesh.vertices, &ranges[p]);
        }
    }
    let glyph_vertices = visuals.mesh.vertices.get(visuals.glyph_vertex_range.clone()).unwrap_or_default();
    if let Some(first) = glyph_vertices.first() {
        let mut bounds = egui::Rect::from_min_max(first.pos, first.pos);
        for v in glyph_vertices {
            bounds.extend_with(v.pos);
        }
        visuals.mesh_bounds = bounds;
    }
}

/// Inside a right-to-left word, a number such as ٢٠٢٦ is still read from left to right.
fn digits_forward(glyphs: &mut [Glyph], vertices: &mut [egui::epaint::Vertex], range: &std::ops::Range<usize>) {
    let n = glyphs.len();
    let mut i = 0;
    while i < n {
        if !digit(glyphs[i].chr) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && digit(glyphs[j].chr) {
            j += 1;
        }
        if j - i > 1 {
            // Mirror each digit within the stretch it shares with the others.
            let (left, right) = (glyphs[i].pos.x, glyphs[j - 1].max_x());
            let ends: Vec<usize> = (i..=j).map(|k| if k < n { glyphs[k].first_vertex as usize } else { range.end }).collect();
            for k in i..j {
                let dx = (left + right - glyphs[k].advance_width - glyphs[k].pos.x) - glyphs[k].pos.x;
                glyphs[k].pos.x += dx;
                if let Some(vs) = vertices.get_mut(ends[k - i]..ends[k - i + 1]) {
                    for v in vs {
                        v.pos.x += dx;
                    }
                }
            }
        }
        i = j;
    }
}

/// The level of each piece of a line, from the bidirectional algorithm: even reads left to right, odd
/// right to left. Pieces without letters take the way of the letters on both sides of them, or of the
/// paragraph; numbers count as right-to-left for that, and are read from left to right themselves.
fn levels(kinds: &[Kind], base_right: bool) -> Vec<u8> {
    let base = if base_right { Kind::Right } else { Kind::Left };
    // Rule W7: a number after left-to-right text, or at the start of a left-to-right paragraph, is left-to-right.
    let mut last_strong = base;
    let kinds: Vec<Kind> = kinds
        .iter()
        .map(|&k| match k {
            Kind::Number if last_strong == Kind::Left => Kind::Left,
            Kind::Left | Kind::Right => {
                last_strong = k;
                k
            }
            other => other,
        })
        .collect();
    let strong = |k: Kind| match k {
        Kind::Number => Some(Kind::Right),
        Kind::Neutral => None,
        other => Some(other),
    };
    (0..kinds.len())
        .map(|i| {
            let way = match kinds[i] {
                Kind::Neutral => {
                    let before = kinds[..i].iter().rev().find_map(|&k| strong(k)).unwrap_or(base);
                    let after = kinds[i + 1..].iter().find_map(|&k| strong(k)).unwrap_or(base);
                    if before == after { before } else { base }
                }
                k => k,
            };
            match (base_right, way) {
                (false, Kind::Left) => 0,
                (false, Kind::Right) => 1,
                (false, _) => 2,
                (true, Kind::Right) => 1,
                (true, _) => 2,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Color32, FontFamily, FontId};

    #[test]
    fn levels_follow_the_algorithm() {
        use Kind::*;
        // A left-to-right line with two right-to-left words and the space between them.
        assert_eq!(levels(&[Left, Right, Neutral, Right, Neutral], false), vec![0, 1, 1, 1, 0]);
        // A right-to-left line quoting English with a number: rule W7 keeps "Hello 2026" together, left to right.
        assert_eq!(levels(&[Right, Neutral, Left, Neutral, Number, Neutral, Right, Neutral], true), vec![1, 1, 2, 2, 2, 1, 1, 1]);
        // A number in English stays with it.
        assert_eq!(levels(&[Left, Neutral, Number], false), vec![0, 0, 0]);
    }

    #[test]
    fn only_right_to_left_text_is_looked_at() {
        for t in ["Lecture 3", "Café — naïve", "数学", "한국어", "\\section{Intro}"] {
            assert!(!has_rtl(t), "{t}");
        }
        for t in ["مرحبا", "שלום", "\\section{مقدمة}", "سلام دنیا"] {
            assert!(has_rtl(t), "{t}");
        }
    }

    /// Where a letter that is only in one word of a line is drawn.
    fn x_of(row: &egui::epaint::text::Row, c: char) -> f32 {
        row.glyphs.iter().find(|g| g.chr == c).map(|g| g.pos.x).expect("letter drawn")
    }

    fn laid_out(text: &str) -> Option<Arc<Galley>> {
        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        // An Arabic font after the default ones, the way the system's fonts are added in the app.
        let arabic = ["/System/Library/Fonts/GeezaPro.ttc", "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf", "C:\\Windows\\Fonts\\arial.ttf"]
            .iter()
            .find_map(|p| std::fs::read(p).ok())?;
        fonts.font_data.insert("arabic".into(), Arc::new(egui::FontData::from_owned(arabic)));
        fonts.families.get_mut(&FontFamily::Monospace)?.push("arabic".into());
        ctx.set_fonts(fonts);
        let mut out = None;
        for _ in 0..2 {
            let mut frame = ctx.run_ui(Default::default(), |ui| {
                out = Some(ui.fonts_mut(|f| f.layout_no_wrap(text.to_string(), FontId::monospace(14.0), Color32::BLACK)));
            });
            frame.textures_delta.clear();
        }
        out.map(order)
    }

    #[test]
    fn a_right_to_left_sentence_reads_from_the_right() {
        let Some(g) = laid_out("مرحبا، هذا نص عربي.\n\\section{مقدمة البحث}\nقال Hello world اليوم\nPlain English, 2026.\nفي عام 2026.") else {
            return; // No Arabic font on this machine.
        };
        let row = |i: usize| &*g.rows[i].row;
        // An Arabic sentence: its last word is drawn at the left, its first at the right.
        let r = row(0);
        assert!(x_of(r, 'ع') < x_of(r, 'ص') && x_of(r, 'ص') < x_of(r, 'ذ') && x_of(r, 'ذ') < x_of(r, 'ح'));
        // LaTeX code keeps its order; the Arabic title inside it reads from the right.
        let r = row(1);
        assert!(x_of(r, '\\') < x_of(r, 'ث') && x_of(r, 'ث') < x_of(r, 'ق') && x_of(r, 'ق') < x_of(r, '}'));
        // English quoted in Arabic stays English, in its place.
        let r = row(2);
        assert!(x_of(r, 'ي') < x_of(r, 'H') && x_of(r, 'H') < x_of(r, 'e') && x_of(r, 'd') < x_of(r, 'ق'));
        // English alone does not move.
        let r = row(3);
        assert!(x_of(r, 'P') < x_of(r, 'E') && x_of(r, 'E') < x_of(r, '2') && x_of(r, '2') < x_of(r, '6'));
        // A number at the end of an Arabic sentence reads left to right, its full stop at the far left.
        let r = row(4);
        assert!(x_of(r, '.') < x_of(r, '2') && x_of(r, '2') < x_of(r, '6') && x_of(r, '6') < x_of(r, 'ع') && x_of(r, 'ع') < x_of(r, 'ف'));
        // Glyphs never overlap, beyond the pixel egui itself rounds to, or leave the line.
        for placed in &g.rows {
            let mut xs: Vec<(f32, f32)> = placed.glyphs.iter().filter(|g| g.advance_width > 0.0).map(|g| (g.pos.x, g.max_x())).collect();
            xs.sort_by(|a, b| a.0.total_cmp(&b.0));
            for w in xs.windows(2) {
                assert!(w[0].1 <= w[1].0 + 2.0, "{xs:?}");
            }
            assert!(xs.last().is_none_or(|l| l.1 <= placed.size.x + 2.0));
        }
        // Asking again gives the same text back without doing the work again.
        assert!(Arc::ptr_eq(&order(g.clone()), &g));
    }
}
