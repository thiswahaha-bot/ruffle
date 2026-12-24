// Verification-only integration test. This file is not part of PR #5.
use super::{cjk_fonts, load_fontdb_font, DeviceFontRenderer, FontAtlases, FontDefinition};
use ruffle_core::font::FontFace;
use ruffle_render::backend::{null::NullRenderer, ViewportDimensions};

#[test]
fn native_ci_real_system_font_shapes() {
    #[cfg(target_os = "macos")]
    let platform = cjk_fonts::Platform::MacOs;
    #[cfg(target_os = "windows")]
    let platform = cjk_fonts::Platform::Windows;
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    let atlases = FontAtlases::new();
    for locale_str in ["zh-CN", "zh-TW"] {
        let locale = locale_str.parse().expect("valid locale");
        for (bold, italic) in [(false, false), (true, false), (false, true), (true, true)] {
            let fonts = cjk_fonts::device_font_candidates(&db, "Arial", bold, italic, &locale, platform);
            assert!(fonts.len() > 1, "No installed Chinese fallback; cannot claim a pass");
            let mut missing: Vec<char> = "中文简体繁體測試".chars().collect();
            let mut renderer = NullRenderer::new(ViewportDimensions {width:640,height:360,scale_factor:1.0});
            for (name, id) in fonts.into_iter().skip(1) {
                let face_info = db.face(id).expect("selected face");
                let definition = load_fontdb_font(name.clone(), face_info, DeviceFontRenderer::Embedded, &atlases).expect("the actual desktop font loader can load this face");
                let FontDefinition::FontFile { data, index, .. } = definition else { panic!("embedded renderer must load font files") };
                let face = FontFace::new(data, index).expect("Ruffle font parser accepts selected font data");
                missing.retain(|&ch| {
                    let valid = face.get_glyph(ch).is_some_and(|glyph| glyph.advance().get() > 0 && glyph.glyph_render_data(&mut renderer).is_some());
                    if valid { println!("Ruffle shape: {locale_str} bold={bold} italic={italic} U+{:04X} {ch} {name} index={index}", ch as u32); }
                    !valid
                });
                if missing.is_empty() { break; }
            }
            assert!(missing.is_empty(), "Ruffle did not produce glyph shapes: {missing:?}");
        }
    }
}
