use eframe::egui;

pub const JAPANESE_FONT_ID: &str = "noto_sans_cjk_jp";

pub fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(japanese_font_definitions());
}

fn japanese_font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        JAPANESE_FONT_ID.to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "assets/NotoSansCJKjp-Regular.otf"
        ))),
    );

    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, JAPANESE_FONT_ID.to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(0, JAPANESE_FONT_ID.to_owned());

    fonts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn japanese_font_is_registered_for_common_families() {
        let fonts = japanese_font_definitions();

        assert!(fonts.font_data.contains_key(JAPANESE_FONT_ID));
        assert_eq!(
            fonts.families[&egui::FontFamily::Proportional].first(),
            Some(&JAPANESE_FONT_ID.to_owned())
        );
        assert_eq!(
            fonts.families[&egui::FontFamily::Monospace].first(),
            Some(&JAPANESE_FONT_ID.to_owned())
        );
    }
}
