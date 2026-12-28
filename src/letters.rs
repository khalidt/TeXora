//! Chinese, Japanese and Korean letters, drawn by macOS itself. egui picks a font for each letter by
//! itself, so one line of Chinese can mix fonts and heights. The system gives each letter the right
//! font and weight, and all of them stand on one line with the rest of the text.
//!
//! Chinese and Japanese share many letters but write them in different shapes, and egui asks for a
//! letter without saying which text it is from. So at the end of each frame, every line of painted
//! text that is not in the usual language gets font families that name its own language.
use egui::epaint::text::{ByteIndex, FontPriority, GlyphBitmap, GlyphRasterizer, GlyphRasterizerRequest, LayoutJob, RasterizedGlyph};
use egui::epaint::ClippedShape;
use egui::{vec2, Color32, ColorImage, Context, FontDefinitions, FontFamily, Galley, LayerId, Shape};
use std::ffi::{c_char, c_long, c_void, CStr};
use std::ptr::null;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::{Arc, LazyLock};

pub fn install(ctx: &Context) {
    ctx.add_glyph_rasterizer(GlyphRasterizer::new("texora::letters", rasterize).with_priority(FontPriority::Highest));
    ctx.on_end_pass("texora::letters", Arc::new(|ui| part_languages(ui.ctx())));
}

/// Gives every font family a twin for each language. They have the same fonts.
pub fn add_families(fonts: &mut FontDefinitions) {
    for (family, list) in fonts.families.clone() {
        for l in Language::ALL {
            fonts.families.insert(l.family(&family), list.clone());
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Language {
    Simplified,
    Traditional,
    Japanese,
}

impl Language {
    const ALL: [Language; 3] = [Language::Simplified, Language::Traditional, Language::Japanese];

    fn prefix(self) -> &'static str {
        match self {
            Language::Simplified => "hans/",
            Language::Traditional => "hant/",
            Language::Japanese => "ja/",
        }
    }

    fn family(self, of: &FontFamily) -> FontFamily {
        FontFamily::Name(format!("{}{of}", self.prefix()).into())
    }

    /// The language a font family names, with the rest of its name.
    fn split(family: &str) -> (Option<Language>, &str) {
        for l in Language::ALL {
            if let Some(rest) = family.strip_prefix(l.prefix()) {
                return (Some(l), rest);
            }
        }
        (None, family)
    }
}

/// What a letter says about the language of its line.
#[derive(Clone, Copy, PartialEq)]
enum Letter {
    Only(Language),
    /// Both kinds of Chinese write with it, and Japanese does not.
    Chinese,
    /// Chinese and Japanese write with it.
    Shared,
    Other,
}

fn letter(c: char) -> Letter {
    match c {
        '\u{3041}'..='\u{309f}' | '\u{30a1}'..='\u{30fa}' | '\u{30fd}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9d}' => Letter::Only(Language::Japanese),
        '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}' => {
            // Asked for every letter in every frame, so the answers are kept: 0 for not asked yet.
            static KNOWN: [AtomicU8; 0x40000] = [const { AtomicU8::new(0) }; 0x40000];
            const KINDS: [Letter; 5] =
                [Letter::Only(Language::Simplified), Letter::Only(Language::Traditional), Letter::Only(Language::Japanese), Letter::Chinese, Letter::Shared];
            let known = &KNOWN[c as usize];
            if known.load(Relaxed) == 0 {
                let kind = match (in_set(c, GB_2312), in_set(c, BIG5), in_japanese(c)) {
                    (true, false, false) => 1,
                    // Japanese fonts also have the old forms that only Traditional Chinese still uses.
                    (false, true, japanese) if !japanese || !in_japanese_today(c) => 2,
                    (false, false, true) => 3,
                    (_, _, false) => 4,
                    _ => 5,
                };
                known.store(kind, Relaxed);
            }
            KINDS[known.load(Relaxed) as usize - 1]
        }
        _ => Letter::Other,
    }
}

/// The language of a line, or None when its letters do not tell. The flag says whether it has letters
/// that both languages share. A line that quotes the other language belongs to the one it has more of.
fn language(line: &str) -> (Option<Language>, bool) {
    let (mut simplified, mut traditional, mut chinese, mut japanese, mut shared) = (0, 0, 0, 0, false);
    for c in line.chars() {
        match letter(c) {
            Letter::Only(Language::Simplified) => simplified += 1,
            Letter::Only(Language::Traditional) => traditional += 1,
            Letter::Only(Language::Japanese) => japanese += 1,
            Letter::Chinese => chinese += 1,
            Letter::Shared => shared = true,
            Letter::Other => {}
        }
    }
    let l = match simplified + traditional + chinese {
        c if japanese > c => Some(Language::Japanese),
        0 => None,
        _ if simplified == traditional => Some(kind_of_chinese(&LANGUAGES.chinese)),
        _ if simplified > traditional => Some(Language::Simplified),
        _ => Some(Language::Traditional),
    };
    (l, shared)
}

fn kind_of_chinese(language: &str) -> Language {
    let traditional = ["Hant", "TW", "HK", "MO"].iter().any(|p| language.contains(p));
    if traditional { Language::Traditional } else { Language::Simplified }
}

/// The language letters are drawn in when nothing says otherwise.
fn usual() -> Option<Language> {
    match &LANGUAGES.first {
        l if l.starts_with("zh") => Some(kind_of_chinese(l)),
        l if l.starts_with("ja") => Some(Language::Japanese),
        _ => None,
    }
}

/// A line of painted text that has Chinese or Japanese letters.
struct Line {
    /// Which text it is in, counted in painting order.
    text: usize,
    end: usize,
    /// Lines painted in the same part of the window share this.
    place: [u32; 4],
    language: Option<Language>,
}

/// Goes through all text of a shape in painting order.
fn each_text(shape: &mut Shape, f: &mut impl FnMut(&mut Arc<Galley>)) {
    match shape {
        Shape::Text(t) => f(&mut t.galley),
        Shape::Vec(all) => all.iter_mut().for_each(|s| each_text(s, f)),
        _ => {}
    }
}

fn part_languages(ctx: &Context) {
    let mut layers: Vec<LayerId> = ctx.memory(|m| m.layer_ids().collect());
    if !layers.contains(&LayerId::background()) {
        layers.push(LayerId::background());
    }
    for layer in layers {
        // Only shapes whose text may have such letters are taken out.
        let (at, mut shapes): (Vec<usize>, Vec<ClippedShape>) = ctx.graphics(|g| {
            let all = g.get(layer).into_iter().flat_map(|l| l.all_entries().enumerate());
            all.filter(|(_, s)| beyond_ascii(&s.shape)).map(|(i, s)| (i, s.clone())).unzip()
        });
        if shapes.is_empty() {
            continue;
        }
        let changed = relayout(&mut shapes, usual(), |job| ctx.fonts_mut(|f| f.layout_job(job)));
        if changed.is_empty() {
            continue;
        }
        ctx.graphics_mut(|g| {
            if let Some(list) = g.get_mut(layer) {
                for i in changed {
                    let new = std::mem::replace(&mut shapes[i].shape, Shape::Noop);
                    list.mutate_shape(egui::layers::ShapeIdx(at[i]), |s| s.shape = new);
                }
            }
        });
    }
}

fn beyond_ascii(shape: &Shape) -> bool {
    match shape {
        Shape::Text(t) => has_han_or_kana(&t.galley.job.text),
        Shape::Vec(all) => all.iter().any(beyond_ascii),
        _ => false,
    }
}

/// Whether a text has letters that tell or share a language. Only these texts are looked at, so text
/// in Latin, Korean or any other writing costs nothing beyond this quick look.
fn has_han_or_kana(text: &str) -> bool {
    !text.is_ascii() && text.chars().any(|c| c >= '\u{3041}' && letter(c) != Letter::Other)
}

/// Lays out the text that is not in the usual language again. Returns which shapes changed.
fn relayout(shapes: &mut [ClippedShape], usual: Option<Language>, mut layout: impl FnMut(LayoutJob) -> Arc<Galley>) -> Vec<usize> {
    let mut lines: Vec<Line> = vec![];
    let mut n = 0;
    for s in shapes.iter_mut() {
        let r = s.clip_rect;
        let place = [r.min.x, r.min.y, r.max.x, r.max.y].map(f32::to_bits);
        each_text(&mut s.shape, &mut |g| {
            let text = &g.job.text;
            if has_han_or_kana(text) {
                let mut end = 0;
                for line in text.split_inclusive('\n') {
                    end += line.len();
                    let (language, shared) = language(line);
                    if language.is_some() || shared {
                        lines.push(Line { text: n, end, place, language });
                    }
                }
            }
            n += 1;
        });
    }
    // A line that does not tell, such as a short title, follows the nearest one in its place that does.
    let known: Vec<(usize, [u32; 4], Language)> = lines.iter().enumerate().filter_map(|(i, l)| Some((i, l.place, l.language?))).collect();
    for (i, l) in lines.iter_mut().enumerate() {
        if l.language.is_none() {
            l.language = known.iter().filter(|k| k.1 == l.place).min_by_key(|k| k.0.abs_diff(i)).map(|k| k.2).or(usual);
        }
    }
    lines.retain(|l| l.language != usual);
    let mut changed = vec![];
    let (mut n, mut lines) = (0, lines.as_slice());
    for (i, s) in shapes.iter_mut().enumerate() {
        each_text(&mut s.shape, &mut |g| {
            let own = lines.iter().take_while(|l| l.text == n).count();
            if own > 0 {
                let new = layout(in_languages(&g.job, &lines[..own]));
                put_letters(g, new);
                lines = &lines[own..];
                changed.push(i);
            }
            n += 1;
        });
    }
    changed.dedup();
    changed
}

/// The same text, with the font families of each line's language.
fn in_languages(job: &LayoutJob, lines: &[Line]) -> LayoutJob {
    let mut new = LayoutJob { sections: vec![], ..job.clone() };
    for s in &job.sections {
        let mut s = s.clone();
        let end = s.byte_range.end.0;
        while s.byte_range.start.0 < end {
            let at = s.byte_range.start.0;
            let stop = job.text[at..].find('\n').map_or(job.text.len(), |i| at + i + 1);
            let line = lines.iter().find(|l| l.end == stop);
            let mut part = s.clone();
            part.byte_range.end = ByteIndex(stop.min(end));
            if let Some(l) = line.and_then(|l| l.language) {
                part.format.font_id.family = l.family(&part.format.font_id.family);
            }
            s.byte_range.start = part.byte_range.end;
            s.leading_space = 0.0;
            new.sections.push(part);
        }
    }
    new
}

/// Puts the shapes of `new` into a text, which keeps what was painted on it, such as a selection.
fn put_letters(old: &mut Arc<Galley>, new: Arc<Galley>) {
    let alike = old.rows.len() == new.rows.len()
        && old.rows.iter().zip(&new.rows).all(|(a, b)| a.visuals.glyph_vertex_range.len() == b.visuals.glyph_vertex_range.len() && (a.size - b.size).abs().max_elem() < 1.0);
    if !alike {
        *old = new;
        return;
    }
    for (a, b) in Arc::make_mut(old).rows.iter_mut().zip(&new.rows) {
        let (from, a) = (&b.visuals, &mut Arc::make_mut(&mut a.row).visuals);
        for (x, y) in a.mesh.vertices[a.glyph_vertex_range.clone()].iter_mut().zip(&from.mesh.vertices[from.glyph_vertex_range.clone()]) {
            (x.pos, x.uv) = (y.pos, y.uv);
        }
        a.mesh_bounds = a.mesh_bounds.union(from.mesh_bounds);
    }
}

/// Letters of these languages, with their punctuation.
fn east_asian(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{11ff}' | '\u{2e80}'..='\u{9fff}' | '\u{a960}'..='\u{a97f}' | '\u{ac00}'..='\u{d7ff}' | '\u{f900}'..='\u{faff}' | '\u{fe30}'..='\u{fe4f}' | '\u{ff01}'..='\u{ffee}' | '\u{1b000}'..='\u{1b16f}' | '\u{20000}'..='\u{3ffff}')
}

fn rasterize(r: &GlyphRasterizerRequest<'_>) -> Option<RasterizedGlyph> {
    r.cluster.chars().next().filter(|c| east_asian(*c))?;
    let name = r.family.to_string();
    let (language, family) = Language::split(&name);
    let weight = match family {
        "medium" => 0.23,
        "strong" => 0.3,
        _ => 0.0,
    };
    let language = match language {
        // The preferred kind keeps its region: Hong Kong and Taiwan write some letters differently.
        Some(l) if l == kind_of_chinese(&LANGUAGES.chinese) => &LANGUAGES.chinese,
        Some(Language::Simplified) => "zh-Hans",
        Some(Language::Traditional) => "zh-Hant",
        Some(Language::Japanese) => "ja",
        None => &LANGUAGES.first,
    };
    let size = r.font_size_px as f64;
    let mut letter = draw(r.cluster, weight, size, language)?;
    // The fonts of the languages differ a little in width. A cursor is placed by the usual language's
    // letters, so the others take the same room.
    if language != LANGUAGES.first {
        if let Some(usual) = draw(r.cluster, weight, size, &LANGUAGES.first) {
            letter.bitmap.offset_px.x += (usual.advance_px - letter.advance_px) / 2.0;
            letter.advance_px = usual.advance_px;
        }
    }
    Some(letter)
}

struct Languages {
    /// The one of these languages the person prefers.
    first: String,
    /// The kind of Chinese they prefer.
    chinese: String,
}

static LANGUAGES: LazyLock<Languages> = LazyLock::new(|| {
    let mut all = vec![];
    // SAFETY: the list is held until the end of the block and each string in it is only read while it
    // lives. CFStringGetCString writes at most the buffer's size, ending with a 0, or reports failure.
    if let Some(list) = owned(unsafe { CFLocaleCopyPreferredLanguages() }) {
        for i in 0..unsafe { CFArrayGetCount(list.0) } {
            let item = unsafe { CFArrayGetValueAtIndex(list.0, i) };
            let mut b = [0 as c_char; 64];
            if !item.is_null() && unsafe { CFStringGetCString(item, b.as_mut_ptr(), b.len() as c_long, UTF8) } != 0 {
                all.push(unsafe { CStr::from_ptr(b.as_ptr()) }.to_string_lossy().into_owned());
            }
        }
    }
    all.retain(|l| ["zh", "ja", "ko"].iter().any(|p| l.starts_with(p)));
    let chinese = all.iter().find(|l| l.starts_with("zh")).cloned().unwrap_or_else(|| "zh-Hans".into());
    Languages { first: all.first().unwrap_or(&chinese).clone(), chinese }
});

// ---------- the system's own functions ----------
//
// SAFETY, for all of the unsafe code below: what a Create or Copy function returns is held in Owned,
// which is never null, and released once; what a Get function returns is used only while its owner
// lives. Every buffer handed over is as large as the count passed with it, and a failed call ends the
// drawing, so egui draws the letter itself. Only text is handed over: nothing here reads or writes a
// file, starts a program or goes online.

type Ref = *const c_void;
const UTF8: u32 = 0x0800_0100;

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Area {
    at: Point,
    size: Point,
}

#[repr(C)]
struct Range {
    at: c_long,
    len: c_long,
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {}
// Declared as Apple's headers have them, for macOS 11 and later (TeXora's oldest macOS): CFIndex is a
// c_long, Boolean and C's bool are read as u8, and CGRect, CGPoint and CGSize are the repr(C) structs above.
#[link(name = "CoreText", kind = "framework")]
unsafe extern "C" {
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
    static kCFBooleanTrue: Ref;
    static kCTFontAttributeName: Ref;
    static kCTLanguageAttributeName: Ref;
    static kCTForegroundColorFromContextAttributeName: Ref;
    static kCTFontTraitsAttribute: Ref;
    static kCTFontWeightTrait: Ref;
    fn CFRelease(o: Ref);
    fn CFLocaleCopyPreferredLanguages() -> Ref;
    fn CFArrayGetCount(a: Ref) -> c_long;
    fn CFArrayGetValueAtIndex(a: Ref, i: c_long) -> Ref;
    fn CFStringGetCString(s: Ref, buffer: *mut c_char, size: c_long, encoding: u32) -> u8;
    fn CFStringCreateWithBytes(alloc: Ref, bytes: *const u8, len: c_long, encoding: u32, external: u8) -> Ref;
    fn CFStringGetBytes(s: Ref, range: Range, encoding: u32, loss: u8, external: u8, buffer: *mut u8, size: c_long, used: *mut c_long) -> c_long;
    fn CFStringGetLength(s: Ref) -> c_long;
    fn CFNumberCreate(alloc: Ref, kind: c_long, value: *const c_void) -> Ref;
    fn CFDictionaryCreate(alloc: Ref, keys: *const Ref, values: *const Ref, n: c_long, kc: Ref, vc: Ref) -> Ref;
    fn CFAttributedStringCreate(alloc: Ref, s: Ref, attributes: Ref) -> Ref;
    fn CTFontCreateUIFontForLanguage(kind: u32, size: f64, language: Ref) -> Ref;
    fn CTFontDescriptorCreateWithAttributes(a: Ref) -> Ref;
    fn CTFontCreateCopyWithAttributes(font: Ref, size: f64, matrix: Ref, descriptor: Ref) -> Ref;
    fn CTFontCreateForStringWithLanguage(font: Ref, s: Ref, range: Range, language: Ref) -> Ref;
    fn CTFontCreateWithName(name: Ref, size: f64, matrix: Ref) -> Ref;
    fn CTFontGetGlyphsForCharacters(font: Ref, units: *const u16, glyphs: *mut u16, n: c_long) -> u8;
    fn CTFontGetAdvancesForGlyphs(font: Ref, way: u32, glyphs: *const u16, out: *mut Point, n: c_long) -> f64;
    fn CTFontGetBoundingRectsForGlyphs(font: Ref, way: u32, glyphs: *const u16, out: *mut Area, n: c_long) -> Area;
    fn CTFontDrawGlyphs(font: Ref, glyphs: *const u16, at: *const Point, n: usize, c: Ref);
    fn CTLineCreateWithAttributedString(s: Ref) -> Ref;
    fn CTLineGetTypographicBounds(l: Ref, up: *mut f64, down: *mut f64, gap: *mut f64) -> f64;
    fn CTLineGetBoundsWithOptions(l: Ref, options: usize) -> Area;
    fn CTLineDraw(l: Ref, c: Ref);
    fn CGBitmapContextCreate(data: *mut u8, w: usize, h: usize, bits: usize, row: usize, space: Ref, info: u32) -> Ref;
    fn CGContextSetGrayFillColor(c: Ref, gray: f64, alpha: f64);
    fn CGContextSetTextPosition(c: Ref, x: f64, y: f64);
}

/// Something of the system's, released once when dropped. Never null: `owned` refuses a null, so no
/// system function is ever handed one, and a failure ends the drawing instead.
struct Owned(Ref);

/// Takes what a Create or Copy function returned, or None when it failed.
fn owned(r: Ref) -> Option<Owned> {
    (!r.is_null()).then_some(Owned(r))
}

impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

fn string(s: &str) -> Option<Owned> {
    let len = c_long::try_from(s.len()).ok()?;
    owned(unsafe { CFStringCreateWithBytes(null(), s.as_ptr(), len, UTF8, 0) })
}

/// Keys and values must all be live, non-null system objects; the dictionary keeps its own hold on them.
fn dictionary(of: &[(Ref, Ref)]) -> Option<Owned> {
    if of.iter().any(|(k, v)| k.is_null() || v.is_null()) {
        return None;
    }
    let (keys, values): (Vec<Ref>, Vec<Ref>) = of.iter().copied().unzip();
    owned(unsafe { CFDictionaryCreate(null(), keys.as_ptr(), values.as_ptr(), of.len() as c_long, &raw const kCFTypeDictionaryKeyCallBacks, &raw const kCFTypeDictionaryValueCallBacks) })
}

/// The font's glyph for each UTF-16 unit of the text, or None when it lacks one. `font` must be live.
unsafe fn glyphs(font: &Owned, text: &str) -> Option<Vec<u16>> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut out = vec![0; units.len()];
    (unsafe { CTFontGetGlyphsForCharacters(font.0, units.as_ptr(), out.as_mut_ptr(), units.len() as c_long) } != 0).then_some(out)
}

/// Whether Japanese fonts have this letter.
fn in_japanese(c: char) -> bool {
    let Some(name) = string("HiraginoSans-W3") else { return false };
    let Some(font) = owned(unsafe { CTFontCreateWithName(name.0, 12.0, null()) }) else { return false };
    unsafe { glyphs(&font, c.encode_utf8(&mut [0; 4])) }.is_some()
}

/// The common letters of the mainland, of Taiwan and of Japan.
const GB_2312: u32 = 0x0930;
const BIG5: u32 = 0x0a03;
const EUC_JP: u32 = 0x0920;

/// How many bytes a letter has in a character set, and the first of them. None when it is not in the set.
fn in_bytes(c: char, set: u32) -> Option<(c_long, u8)> {
    let s = string(c.encode_utf8(&mut [0; 4]))?;
    // One letter is at most 4 bytes in any of these sets; the buffer has room for twice that.
    let (mut b, mut used) = ([0u8; 8], 0);
    let done = unsafe { CFStringGetBytes(s.0, Range { at: 0, len: c.len_utf16() as c_long }, set, 0, 0, b.as_mut_ptr(), b.len() as c_long, &mut used) };
    (done > 0).then_some((used, b[0]))
}

fn in_set(c: char, set: u32) -> bool {
    in_bytes(c, set).is_some()
}

/// Whether Japanese writes with this letter today: it is in the first level of the Japanese standard,
/// or one of the letters from the second level that schools teach.
fn in_japanese_today(c: char) -> bool {
    "彙鬱曖錮摯諧潰瘍瞭毀緻璽剝訃".contains(c) || matches!(in_bytes(c, EUC_JP), Some((2, 0xb0..=0xcf)))
}

/// The interface font of the system in this weight.
fn system_font(size: f64, weight: f64) -> Option<Owned> {
    // 2: kCTFontUIFontSystem.
    let plain = owned(unsafe { CTFontCreateUIFontForLanguage(2, size, null()) })?;
    if weight == 0.0 {
        return Some(plain);
    }
    const DOUBLE: c_long = 13;
    let number = owned(unsafe { CFNumberCreate(null(), DOUBLE, (&raw const weight).cast()) })?;
    let traits = dictionary(&[(unsafe { kCTFontWeightTrait }, number.0)])?;
    let attributes = dictionary(&[(unsafe { kCTFontTraitsAttribute }, traits.0)])?;
    let wanted = owned(unsafe { CTFontDescriptorCreateWithAttributes(attributes.0) })?;
    owned(unsafe { CTFontCreateCopyWithAttributes(plain.0, size, null(), wanted.0) }).or(Some(plain))
}

/// The most text one drawing takes: a letter with a few marks. Longer clusters, such as hundreds of
/// stacked marks in a pasted text, are left to egui so they cannot slow the window down.
const LONGEST_CLUSTER: usize = 64;

fn draw(text: &str, weight: f64, size: f64, language: &str) -> Option<RasterizedGlyph> {
    if text.is_empty() || text.len() > LONGEST_CLUSTER || !(1.0..=egui::epaint::text::MAX_GLYPH_SIZE as f64).contains(&size) || !weight.is_finite() {
        return None;
    }
    let (s, language) = (string(text)?, string(language)?);
    let base = system_font(size, weight)?;
    // SAFETY: every object handed to a system function below is held in an Owned, which is never null
    // and lives until the end of this function. Every pointer passed with a count points to that many
    // values, and null is passed only where Apple's documentation allows it.
    unsafe {
        let font = owned(CTFontCreateForStringWithLanguage(base.0, s.0, Range { at: 0, len: CFStringGetLength(s.0) }, language.0))?;
        // One letter is drawn as it is: a line of text would squeeze a comma that stands alone. Letters
        // with a mark of their own need the line.
        let single = if text.chars().count() == 1 { glyphs(&font, text) } else { None };
        let marks = dictionary(&[(kCTFontAttributeName, font.0), (kCTLanguageAttributeName, language.0), (kCTForegroundColorFromContextAttributeName, kCFBooleanTrue)])?;
        let attributed = owned(CFAttributedStringCreate(null(), s.0, marks.0))?;
        let line = owned(CTLineCreateWithAttributedString(attributed.0))?;
        // 1: kCTFontOrientationHorizontal. The glyph of a letter written as two UTF-16 units is the first.
        let (advance, b) = match &single {
            Some(g) => (CTFontGetAdvancesForGlyphs(font.0, 1, g.as_ptr(), std::ptr::null_mut(), 1), CTFontGetBoundingRectsForGlyphs(font.0, 1, g.as_ptr(), std::ptr::null_mut(), 1)),
            // 1 << 3: kCTLineBoundsUseGlyphPathBounds, the bounds of the shapes themselves.
            None => (CTLineGetTypographicBounds(line.0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()), CTLineGetBoundsWithOptions(line.0, 1 << 3)),
        };
        let finite = [advance, b.at.x, b.at.y, b.size.x, b.size.y].iter().all(|v| v.is_finite());
        if !finite || advance < 0.0 || b.size.x <= 0.0 || b.size.y <= 0.0 {
            return None;
        }
        let (x, y) = ((b.at.x - 1.0).floor(), (b.at.y - 1.0).floor());
        let top = (b.at.y + b.size.y + 1.0).ceil();
        let (w, h) = ((b.at.x + b.size.x + 1.0).ceil() - x, top - y);
        // egui takes no glyph larger than this, so nothing larger is ever allocated.
        let most = egui::epaint::text::MAX_GLYPH_SIZE as f64;
        if !(1.0..=most).contains(&w) || !(1.0..=most).contains(&h) {
            return None;
        }
        let (w, h) = (w as usize, h as usize);
        let mut pixels = vec![0u8; w * h];
        // 8 bits a pixel, one byte a pixel in a row of w, no colour space, 7: kCGImageAlphaOnly. The
        // context draws into `pixels`, which stays in place and is not read until the context is gone.
        let c = owned(CGBitmapContextCreate(pixels.as_mut_ptr(), w, h, 8, w, null(), 7))?;
        CGContextSetGrayFillColor(c.0, 0.0, 1.0);
        match &single {
            Some(g) => CTFontDrawGlyphs(font.0, g.as_ptr(), &Point { x: -x, y: -y }, 1, c.0),
            None => {
                CGContextSetTextPosition(c.0, -x, -y);
                CTLineDraw(line.0, c.0);
            }
        }
        drop(c);
        let image = ColorImage::new([w, h], pixels.iter().map(|a| Color32::from_white_alpha(*a)).collect());
        Some(RasterizedGlyph { bitmap: GlyphBitmap { image, offset_px: vec2(x as f32, -top as f32), is_color: false }, advance_px: advance as f32 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_have_a_shape_their_full_width_and_their_weight() {
        let ink = |t: &str, w: f64| {
            let g = draw(t, w, 40.0, "zh-Hans").expect(t);
            let sum: u32 = g.bitmap.image.pixels.iter().map(|p| p.a() as u32).sum();
            (g.advance_px, sum, -g.bitmap.offset_px.y)
        };
        for t in ["经", "国", "，", "の", "한", "が", "か\u{3099}"] {
            let (advance, sum, _) = ink(t, 0.0);
            assert!(sum > 0 && (30.0..=44.0).contains(&advance), "{t}: {advance}");
        }
        let (thin, bold) = (ink("经", 0.0), ink("经", 0.3));
        assert!(bold.1 as f32 > thin.1 as f32 * 1.1, "{thin:?} {bold:?}");
        // Side by side, letters that Japanese shares and letters it lacks stand equally high.
        assert!((ink("数", 0.0).2 - ink("经", 0.0).2).abs() < 3.0);
        assert!(in_japanese('国') && !in_japanese('际'));
    }

    #[test]
    fn odd_requests_are_left_to_egui() {
        // Sizes that no text has, a weight that is not a number, and very long or empty clusters.
        for size in [0.0, -5.0, f64::NAN, f64::INFINITY, 5000.0] {
            assert!(draw("经", 0.0, size, "zh-Hans").is_none(), "{size}");
        }
        assert!(draw("经", f64::NAN, 20.0, "zh-Hans").is_none());
        assert!(draw("", 0.0, 20.0, "zh-Hans").is_none());
        let stacked = format!("经{}", "\u{0301}".repeat(200));
        assert!(draw(&stacked, 0.0, 20.0, "zh-Hans").is_none());
        // Text that is not a language code, or a letter the fonts lack, still ends safely.
        assert!(draw("经", 0.0, 20.0, "\u{0}\"'; rm -rf / \\input{x}").is_some());
        let _ = draw("\u{10fffd}", 0.0, 20.0, "zh-Hans");
        // The largest glyph egui takes is drawn; nothing larger is allocated.
        let big = draw("经", 0.0, 900.0, "zh-Hans").expect("900 px");
        assert!(big.bitmap.image.size.iter().all(|s| *s <= egui::epaint::text::MAX_GLYPH_SIZE));
    }

    #[test]
    fn only_chinese_and_japanese_text_is_looked_at() {
        for t in ["Lecture 3", "Café — naïve · ✓", "한국어 강의", "Привет", "مرحبا", "→ ∑ ∞"] {
            assert!(!has_han_or_kana(t), "{t}");
        }
        for t in ["数学", "の", "Lecture 3: 市場", "カタカナ"] {
            assert!(has_han_or_kana(t), "{t}");
        }
    }

    #[test]
    fn a_line_shows_its_language() {
        use Language::*;
        for (line, l) in [
            ("今天讲边际效应与国际贸易", Some(Simplified)),
            ("日语助词「の」的用法", Some(Simplified)),
            ("價格與數量", Some(Traditional)),
            ("經濟學導論：市場與價格", Some(Traditional)),
            ("這裡說明「の」的用法", Some(Traditional)),
            ("市場と価格の関係を説明する。", Some(Japanese)),
            ("経済学 図書館", Some(Japanese)),
            ("語彙を増やす、曖昧な憂鬱", Some(Japanese)),
            ("数学", None),
            ("市場", None),
            ("語彙", None),
            ("Lecture 3", None),
        ] {
            assert_eq!(language(line).0, l, "{line}");
        }
    }

    #[test]
    fn chinese_and_japanese_keep_their_own_shapes_side_by_side() {
        use egui::{pos2, Align2, FontId, Rect};
        let ctx = Context::default();
        let mut fonts = FontDefinitions::default();
        add_families(&mut fonts);
        ctx.set_fonts(fonts);
        ctx.add_glyph_rasterizer(GlyphRasterizer::new("test", rasterize).with_priority(FontPriority::Highest));
        // The place in the font image of the letter 直 in each line of each text.
        let shapes = |texts: &[&str], usual: Language| {
            let mut found = vec![];
            for _ in 0..2 {
                found.clear();
                let mut out = ctx.run_ui(Default::default(), |ui| {
                    let place = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 400.0));
                    let mut all: Vec<ClippedShape> = texts
                        .iter()
                        .map(|t| {
                            let galley = ui.painter().layout_no_wrap(t.to_string(), FontId::proportional(20.0), Color32::BLACK);
                            let at = Align2::LEFT_TOP.anchor_size(place.min, galley.size()).min;
                            ClippedShape { clip_rect: place, shape: Shape::galley(at, galley, Color32::BLACK), transform_after_tessellation: Default::default() }
                        })
                        .collect();
                    relayout(&mut all, Some(usual), |job| ui.ctx().fonts_mut(|f| f.layout_job(job)));
                    for s in &mut all {
                        each_text(&mut s.shape, &mut |g| {
                            for row in &g.rows {
                                for l in row.glyphs.iter().filter(|l| l.chr == '直') {
                                    let v = row.visuals.mesh.vertices[l.first_vertex as usize].uv;
                                    found.push((v.x as i32, v.y as i32));
                                }
                            }
                        });
                    }
                });
                out.textures_delta.clear();
            }
            found
        };
        for usual in [Language::Simplified, Language::Traditional, Language::Japanese] {
            // Two texts, and the same two as lines of one.
            for texts in [&["直线与际", "直線です"][..], &["直线与际\n直線です"][..]] {
                let f = shapes(texts, usual);
                assert!(f.len() == 2 && f[0] != f[1], "{usual:?} {texts:?} {f:?}");
            }
            // Every language gives a letter the same room, or a cursor would stand beside its place.
            let widths: Vec<f32> = [None, Some(Language::Simplified), Some(Language::Traditional), Some(Language::Japanese)]
                .iter()
                .map(|l| {
                    let family = l.map_or(FontFamily::Proportional, |l| l.family(&FontFamily::Proportional));
                    ctx.fonts_mut(|f| f.layout_no_wrap("直接，角。".repeat(20), FontId::new(20.0, family), Color32::BLACK).size().x)
                })
                .collect();
            assert!(widths.iter().all(|w| (w - widths[0]).abs() < 0.5), "{widths:?}");
            // A line that does not tell follows the one beside it.
            let f = shapes(&["直线与际", "です直", "直"], usual);
            assert!(f[1] == f[2] && f[0] != f[1], "{usual:?} {f:?}");
            let f = shapes(&["直线与际", "直線與學", "直線です"], usual);
            assert!(f[0] != f[1] && f[1] != f[2] && f[0] != f[2], "{usual:?} {f:?}");
        }
    }
}
