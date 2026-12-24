#[path = "../../../desktop/src/backends/ui/font_lookup.rs"]
mod font_lookup;
use font_lookup::find_device_font;
#[path = "../../../desktop/src/backends/ui/cjk_fonts.rs"]
mod cjk_fonts;

#[derive(Default)]
struct OutlineCounter(usize);
impl ttf_parser::OutlineBuilder for OutlineCounter {
    fn move_to(&mut self, _: f32, _: f32) { self.0 += 1; }
    fn line_to(&mut self, _: f32, _: f32) { self.0 += 1; }
    fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) { self.0 += 1; }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) { self.0 += 1; }
    fn close(&mut self) { self.0 += 1; }
}

fn main() {
    #[cfg(target_os = "macos")]
    let platform = cjk_fonts::Platform::MacOs;
    #[cfg(target_os = "windows")]
    let platform = cjk_fonts::Platform::Windows;
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    println!("OS={} architecture={} installed font faces={}", std::env::consts::OS, std::env::consts::ARCH, db.len());
    for locale_str in ["zh-CN", "zh-TW"] {
        let locale = locale_str.parse().expect("valid locale");
        println!("Preferred families: {:?}", cjk_fonts::default_chinese_font_families(&locale));
        for (bold, italic) in [(false,false),(true,false),(false,true),(true,true)] {
            let candidates = cjk_fonts::device_font_candidates(&db, "Arial", bold, italic, &locale, platform);
            println!("Locale={locale_str} bold={bold} italic={italic} selected={:?}", candidates.iter().map(|(s,_)|s).collect::<Vec<_>>());
            assert!(candidates.len() > 1, "No installed Chinese fallback face; cannot verify");
            assert_eq!(candidates[0].0, "Arial");
            let mut missing: Vec<char> = "中文简体繁體測試".chars().collect();
            for (name, id) in candidates.into_iter().skip(1) {
                db.with_face_data(id, |bytes, index| {
                    if let Ok(face) = ttf_parser::Face::parse(bytes, index) {
                        missing.retain(|&ch| {
                            let mut outline = OutlineCounter::default();
                            let valid = face.glyph_index(ch).is_some_and(|glyph| {
                                face.glyph_hor_advance(glyph).is_some_and(|advance| advance > 0)
                                    && face.outline_glyph(glyph, &mut outline).is_some_and(|bounds| bounds.x_max > bounds.x_min && bounds.y_max > bounds.y_min)
                                    && outline.0 > 0
                            });
                            if valid { println!("U+{:04X} {} loaded from {name}, face_index={index}, outline_commands={}",ch as u32,ch,outline.0); }
                            !valid
                        });
                    }
                });
                if missing.is_empty() { break; }
            }
            assert!(missing.is_empty(), "Missing glyphs after fallback: {missing:?}");
        }
    }
    println!("Native selection and actual nonempty font outlines passed for both locales and all four styles.");
}
