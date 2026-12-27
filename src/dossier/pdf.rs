//! A small sheet of paper on top of `pdf-writer`: text, lines and areas, measured from the top left corner.

use super::metrics;
use pdf_writer::types::{ActionType, AnnotationType, LineCapStyle, LineJoinStyle};
use pdf_writer::{Content, Date, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr};

/// A4 in points.
pub const WIDTH: f32 = 595.0;
pub const HEIGHT: f32 = 842.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Font {
    Regular,
    Bold,
}

/// How a text looks. The colour is `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    pub font: Font,
    pub size: f32,
    pub ink: u32,
}

impl Style {
    pub fn new(font: Font, size: f32, ink: u32) -> Self {
        Self { font, size, ink }
    }
}

pub struct Meta<'a> {
    pub title: &'a str,
    pub subject: &'a str,
    pub lang: &'a str,
    /// Year, month, day.
    pub date: (u16, u8, u8),
}

/// Where a text stands, for the check that nothing overlaps.
#[cfg(test)]
#[derive(Debug, Clone)]
pub struct Placed {
    pub page: usize,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub text: String,
}

struct Page {
    content: Content,
    links: Vec<([f32; 4], String)>,
}

pub struct Paper {
    pages: Vec<Page>,
    now: usize,
    #[cfg(test)]
    pub placed: Vec<Placed>,
}

/// Bytes of a text in the encoding of the standard fonts. `None` when a character is missing there.
fn encode(text: &str) -> Option<Vec<u8>> {
    text.chars()
        .map(|c| match c {
            ' '..='~' | '\u{a0}'..='\u{ff}' => Some(c as u8),
            '€' => Some(0x80),
            '\u{2013}' => Some(0x96),
            '\u{2014}' => Some(0x97),
            '\u{2018}' => Some(0x91),
            '\u{2019}' => Some(0x92),
            '\u{201c}' => Some(0x93),
            '\u{201d}' => Some(0x94),
            '\u{2026}' => Some(0x85),
            _ => None,
        })
        .collect()
}

fn bytes(text: &str) -> Vec<u8> {
    encode(text).unwrap_or_else(|| text.chars().map(|c| encode(&c.to_string()).map_or(b'?', |b| b[0])).collect())
}

pub fn width(text: &str, font: Font, size: f32) -> f32 {
    let table = if font == Font::Bold { &metrics::BOLD } else { &metrics::REGULAR };
    let sum: u32 = bytes(text).iter().map(|b| u32::from(table[usize::from(b.saturating_sub(32))])).sum();
    sum as f32 * size / 1000.0
}

/// Colour channels from 0 to 1, short enough to keep the file small.
fn channels(c: [u8; 3]) -> [f32; 3] {
    c.map(|v| (f32::from(v) / 255.0 * 1000.0).round() / 1000.0)
}

fn rgb(ink: u32) -> [u8; 3] {
    [(ink >> 16) as u8, (ink >> 8) as u8, ink as u8]
}

/// Two decimals are a third of a hundredth of a millimetre.
fn short(v: f32) -> f32 {
    (v * 100.0).round() / 100.0
}

impl Paper {
    pub fn new() -> Self {
        Self {
            pages: vec![Page::new()],
            now: 0,
            #[cfg(test)]
            placed: Vec::new(),
        }
    }

    pub fn add_page(&mut self) {
        self.pages.push(Page::new());
        self.now = self.pages.len() - 1;
    }

    pub fn pages(&self) -> usize {
        self.pages.len()
    }

    /// Go back to a page, to number it for example.
    pub fn open(&mut self, page: usize) {
        self.now = page.min(self.pages.len() - 1);
    }

    fn ink(&mut self) -> &mut Content {
        &mut self.pages[self.now].content
    }

    /// Text with its base line at `y`. Returns the right end.
    pub fn text(&mut self, x: f32, y: f32, s: Style, text: &str) -> f32 {
        let [r, g, b] = channels(rgb(s.ink));
        let name = if s.font == Font::Bold { Name(b"B") } else { Name(b"R") };
        let content = self.ink();
        content.begin_text().set_fill_rgb(r, g, b).set_font(name, s.size);
        content.next_line(short(x), short(HEIGHT - y)).show(Str(&bytes(text))).end_text();
        let end = x + width(text, s.font, s.size);
        #[cfg(test)]
        self.placed.push(Placed {
            page: self.now,
            x0: x,
            y0: y - 0.72 * s.size,
            x1: end,
            // Digits and most letters stand on the line.
            y1: y + if text.contains(['g', 'j', 'p', 'q', 'y', 'Q', ',', ';', '(', ')']) { 0.21 } else { 0.02 }
                * s.size,
            text: text.to_string(),
        });
        end
    }

    pub fn right(&mut self, x: f32, y: f32, s: Style, text: &str) {
        self.text(x - width(text, s.font, s.size), y, s, text);
    }

    /// Text broken into lines. `y` is the first base line; returns the base line after the last one.
    pub fn para(&mut self, x: f32, y: f32, column: f32, s: Style, text: &str) -> f32 {
        let mut y = y;
        for line in lines(text, column, s) {
            self.text(x, y, s, &line);
            y += s.size * 1.36;
        }
        y
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, ink: u32) {
        let [r, g, b] = channels(rgb(ink));
        let c = self.ink();
        c.set_fill_rgb(r, g, b).rect(short(x), short(HEIGHT - y - h), short(w), short(h)).fill_nonzero();
    }

    pub fn line(&mut self, points: &[(f32, f32)], width: f32, ink: u32) {
        let [r, g, b] = channels(rgb(ink));
        let c = self.ink();
        c.set_stroke_rgb(r, g, b).set_line_width(width).set_line_join(LineJoinStyle::RoundJoin);
        c.set_line_cap(LineCapStyle::RoundCap);
        path(c, points);
        c.stroke();
    }

    /// A filled area. It is outlined in its own colour, so neighbours leave no gap between them.
    pub fn area(&mut self, points: &[(f32, f32)], fill: [u8; 3]) {
        let [r, g, b] = channels(fill);
        let c = self.ink();
        c.set_fill_rgb(r, g, b).set_stroke_rgb(r, g, b).set_line_width(0.2).set_line_join(LineJoinStyle::RoundJoin);
        path(c, points);
        c.close_fill_nonzero_and_stroke();
    }

    /// A polygon in one colour, with an outline if one is asked for.
    pub fn shape(&mut self, points: &[(f32, f32)], fill: u32, edge: Option<u32>) {
        let [r, g, b] = channels(rgb(fill));
        let c = self.ink();
        c.set_fill_rgb(r, g, b);
        path(c, points);
        match edge.map(|e| channels(rgb(e))) {
            Some([r, g, b]) => {
                c.set_stroke_rgb(r, g, b).set_line_width(1.2).set_line_join(LineJoinStyle::MiterJoin);
                c.close_fill_nonzero_and_stroke();
            }
            None => {
                c.fill_nonzero();
            }
        }
    }

    pub fn disc(&mut self, x: f32, y: f32, radius: f32, ink: u32) {
        let [r, g, b] = channels(rgb(ink));
        let (y, k) = (HEIGHT - y, radius * 0.5523);
        let c = self.ink();
        c.set_fill_rgb(r, g, b).move_to(x + radius, y);
        c.cubic_to(x + radius, y + k, x + k, y + radius, x, y + radius);
        c.cubic_to(x - k, y + radius, x - radius, y + k, x - radius, y);
        c.cubic_to(x - radius, y - k, x - k, y - radius, x, y - radius);
        c.cubic_to(x + k, y - radius, x + radius, y - k, x + radius, y);
        c.fill_nonzero();
    }

    /// Makes a box clickable: left, top, right, bottom.
    pub fn link(&mut self, at: [f32; 4], url: &str) {
        let place = [at[0], HEIGHT - at[3], at[2], HEIGHT - at[1]];
        self.pages[self.now].links.push((place, url.to_string()));
    }

    pub fn finish(self, meta: &Meta) -> Vec<u8> {
        let mut next = 0;
        let mut id = || {
            next += 1;
            Ref::new(next)
        };
        let (catalog, tree, info, regular, bold) = (id(), id(), id(), id(), id());
        let mut pdf = Pdf::new();
        {
            let mut c = pdf.catalog(catalog);
            c.pages(tree).lang(TextStr(meta.lang));
            c.viewer_preferences().display_doc_title(true);
        }
        let (y, m, d) = meta.date;
        pdf.document_info(info)
            .title(TextStr(meta.title))
            .subject(TextStr(meta.subject))
            .creator(TextStr(crate::pages::SITE))
            .creation_date(Date::new(y).month(m).day(d));
        for (font, name) in [(regular, b"Helvetica".as_slice()), (bold, b"Helvetica-Bold")] {
            let mut f = pdf.type1_font(font);
            f.base_font(Name(name));
            f.encoding_predefined(Name(b"WinAnsiEncoding"));
        }
        let ids: Vec<(Ref, Ref, Vec<Ref>)> =
            self.pages.iter().map(|p| (id(), id(), p.links.iter().map(|_| id()).collect())).collect();
        pdf.pages(tree).kids(ids.iter().map(|i| i.0)).count(ids.len() as i32);
        for (page, (me, body, notes)) in self.pages.into_iter().zip(ids) {
            let mut p = pdf.page(me);
            p.parent(tree).media_box(Rect::new(0.0, 0.0, WIDTH, HEIGHT)).contents(body);
            p.resources().fonts().pair(Name(b"R"), regular).pair(Name(b"B"), bold);
            p.annotations(notes.iter().copied());
            p.finish();
            for (note, ([x0, y0, x1, y1], url)) in notes.into_iter().zip(page.links) {
                let mut a = pdf.annotation(note);
                a.subtype(AnnotationType::Link).rect(Rect::new(short(x0), short(y0), short(x1), short(y1)));
                a.border(0.0, 0.0, 0.0, None);
                a.action().action_type(ActionType::Uri).uri(Str(url.as_bytes()));
            }
            let packed = miniz_oxide::deflate::compress_to_vec_zlib(&page.content.finish(), 7);
            pdf.stream(body, &packed).filter(Filter::FlateDecode);
        }
        pdf.finish()
    }
}

impl Page {
    fn new() -> Self {
        Self { content: Content::new(), links: Vec::new() }
    }
}

fn path(c: &mut Content, points: &[(f32, f32)]) {
    for (i, (x, y)) in points.iter().enumerate() {
        let (x, y) = (short(*x), short(HEIGHT - y));
        if i == 0 {
            c.move_to(x, y)
        } else {
            c.line_to(x, y)
        };
    }
}

pub fn lines(text: &str, column: f32, s: Style) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match out.last_mut() {
            Some(l)
                if width(l, s.font, s.size) + width(" ", s.font, s.size) + width(word, s.font, s.size) <= column =>
            {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_are_those_of_the_font() {
        // Measured with PyMuPDF.
        assert!((width("Uzbekistan", Font::Bold, 10.0) - 52.79).abs() < 0.02);
        assert!((width("Côte d'Ivoire, Türkiye \u{2013} 57.03", Font::Regular, 9.0) - 117.27).abs() < 0.02);
    }

    #[test]
    fn every_name_can_be_written() {
        for c in atlas_core::countries() {
            assert!(encode(c.name).is_some(), "{}", c.name);
        }
        assert!(encode("\u{2192}").is_none(), "arrows are not in the font");
        for f in (0..9)
            .flat_map(crate::story::region_facts)
            .chain(crate::story::central_asia().steps.iter().flat_map(|s| &s.facts))
        {
            assert!(encode(f.text).is_some(), "{}", f.text);
        }
    }

    #[test]
    fn paragraphs_stay_in_their_column() {
        let mut p = Paper::new();
        let text = "Every point of the relief is a way to weigh the index, and height is the rank there.";
        let end = p.para(40.0, 100.0, 120.0, Style::new(Font::Regular, 9.0, 0), text);
        assert!(end > 130.0);
        assert!(p.placed.iter().all(|b| b.x0 >= 40.0 && b.x1 <= 160.01));
        let words: Vec<&str> = p.placed.iter().flat_map(|b| b.text.split(' ')).collect();
        assert_eq!(words.join(" "), text, "no word is lost");
    }

    #[test]
    fn file_is_a_pdf_and_repeats_exactly() {
        let make = || {
            let mut p = Paper::new();
            p.text(40.0, 60.0, Style::new(Font::Bold, 12.0, 0x141414), "Atlas");
            p.link([40.0, 50.0, 90.0, 62.0], "https://oxfordinsights.com/ai-readiness/");
            p.finish(&Meta { title: "Test", subject: "s", lang: "en", date: (2026, 12, 25) })
        };
        let file = make();
        assert!(file.starts_with(b"%PDF-1.7") && file.ends_with(b"%%EOF"));
        assert_eq!(file, make());
    }
}
