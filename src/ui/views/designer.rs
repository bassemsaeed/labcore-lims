use crate::i18n::tr;
use crate::reports::config::{HeaderStyle, ReceiptFormat, ReportLanguageMode};
use crate::ui::theme::{self, Palette, BRAND_PRESETS};
use crate::ui::widgets::txt;
use crate::ui::{LabApp, Message};
use iced::widget::{button, checkbox, column, container, image, row, text_input, Space};
use iced::{Alignment, Color, Element, Length};

pub fn view<'a>(app: &'a LabApp, p: Palette) -> Element<'a, Message> {
    let lang = app.lang;
    let prof = &app.lab_profile;
    let cfg = &app.report_config;

    // ---- BRAND COLOR PRESETS ----
    let mut color_row = row![].spacing(6);
    for (name, hex) in BRAND_PRESETS {
        let swatch_color = theme::parse_hex_color(hex);
        let active = prof.brand_color_hex.eq_ignore_ascii_case(hex);
        color_row = color_row.push(
            button(txt(if active { "✓" } else { name }).size(10).color(Color::WHITE))
                .padding([6, 9])
                .style(move |_, _| iced::widget::button::Style {
                    background: Some(swatch_color.into()),
                    text_color: Color::WHITE,
                    border: iced::Border {
                        color: if active { p.text } else { Color::TRANSPARENT },
                        width: if active { 2.0 } else { 0.0 },
                        radius: 6.0.into(),
                    },
                    ..Default::default()
                })
                .on_press(Message::BrandColorHex(hex.to_string())),
        );
    }

    // ---- REPORT LANGUAGE MODES ----
    let mut lang_modes = column![].spacing(5);
    for m in ReportLanguageMode::ALL {
        let lbl = if lang.is_rtl() { m.label_ar() } else { m.label_en() };
        lang_modes = lang_modes.push(
            button(txt(lbl).size(11))
                .width(Length::Fill)
                .padding([6, 10])
                .style(if cfg.language_mode == m {
                    theme::primary_btn(p)
                } else {
                    theme::secondary_btn(p)
                })
                .on_press(Message::ReportLangMode(m)),
        );
    }

    // ---- HEADER STYLES ----
    let mut header_styles = column![].spacing(5);
    for h in HeaderStyle::ALL {
        let lbl = if lang.is_rtl() { h.label_ar() } else { h.label_en() };
        header_styles = header_styles.push(
            button(txt(lbl).size(11))
                .width(Length::Fill)
                .padding([6, 10])
                .style(if cfg.header_style == h {
                    theme::primary_btn(p)
                } else {
                    theme::secondary_btn(p)
                })
                .on_press(Message::ReportHeaderStyle(h)),
        );
    }

    let mut controls = column![
        txt(tr(lang, "هوية المعمل (تظهر في البرنامج والتقارير)", "Lab Branding (App & Reports)"))
            .size(16)
            .color(p.accent),
        row![
            column![
                txt(tr(lang, "اسم المعمل بالعربية", "Lab Name (Arabic)")).size(11).color(p.text_muted),
                text_input("", &prof.name_ar).on_input(Message::BrandNameAr).padding(8).style(theme::clean_input(p)),
            ].spacing(3).width(Length::Fill),
            column![
                txt(tr(lang, "اسم المعمل بالإنجليزية", "Lab Name (English)")).size(11).color(p.text_muted),
                text_input("", &prof.name_en).on_input(Message::BrandNameEn).padding(8).style(theme::clean_input(p)),
            ].spacing(3).width(Length::Fill),
        ].spacing(8),
        row![
            column![
                txt(tr(lang, "الشعار اللفظي (عربي)", "Tagline (AR)")).size(11).color(p.text_muted),
                text_input("", &prof.tagline_ar).on_input(Message::BrandTaglineAr).padding(8).style(theme::clean_input(p)),
            ].spacing(3).width(Length::Fill),
            column![
                txt(tr(lang, "الشعار اللفظي (إنجليزي)", "Tagline (EN)")).size(11).color(p.text_muted),
                text_input("", &prof.tagline_en).on_input(Message::BrandTaglineEn).padding(8).style(theme::clean_input(p)),
            ].spacing(3).width(Length::Fill),
        ].spacing(8),
        row![
            column![
                txt(tr(lang, "مدير المعمل (عربي)", "Director Name (AR)")).size(11).color(p.text_muted),
                text_input("", &prof.director_name_ar).on_input(Message::BrandDirectorAr).padding(8).style(theme::clean_input(p)),
            ].spacing(3).width(Length::Fill),
            column![
                txt(tr(lang, "مدير المعمل (إنجليزي)", "Director Name (EN)")).size(11).color(p.text_muted),
                text_input("", &prof.director_name_en).on_input(Message::BrandDirectorEn).padding(8).style(theme::clean_input(p)),
            ].spacing(3).width(Length::Fill),
        ].spacing(8),
        row![
            column![
                txt(tr(lang, "العنوان (عربي)", "Address (AR)")).size(11).color(p.text_muted),
                text_input("", &prof.address_ar).on_input(Message::BrandAddressAr).padding(8).style(theme::clean_input(p)),
            ].spacing(3).width(Length::Fill),
            column![
                txt(tr(lang, "العنوان (إنجليزي)", "Address (EN)")).size(11).color(p.text_muted),
                text_input("", &prof.address_en).on_input(Message::BrandAddressEn).padding(8).style(theme::clean_input(p)),
            ].spacing(3).width(Length::Fill),
        ].spacing(8),
        row![
            column![
                txt(tr(lang, "التليفون / الخط الساخن", "Phone / Hotline")).size(11).color(p.text_muted),
                text_input("", &prof.phone).on_input(Message::BrandPhone).padding(8).style(theme::clean_input(p)),
            ].spacing(3).width(Length::Fill),
            column![
                txt(tr(lang, "واتساب النتائج", "WhatsApp")).size(11).color(p.text_muted),
                text_input("", &prof.whatsapp).on_input(Message::BrandWhatsapp).padding(8).style(theme::clean_input(p)),
            ].spacing(3).width(Length::Fill),
        ].spacing(8),
        // Logo, Signature & Stamp Upload
        row![
            button(txt(tr(lang, "رفع شعار المعمل (Logo)", "Upload Lab Logo")).size(11))
                .padding([7, 10])
                .style(theme::secondary_btn(p))
                .on_press(Message::PickLogoFile),
            button(txt(tr(lang, "إزالة الشعار", "Clear Logo")).size(11))
                .padding([7, 10])
                .style(theme::secondary_btn(p))
                .on_press(Message::ClearLogoFile),
            button(txt(tr(lang, "رفع التوقيع", "Signature PNG")).size(11))
                .padding([7, 10])
                .style(theme::secondary_btn(p))
                .on_press(Message::PickSignatureFile),
            button(txt(tr(lang, "رفع الختم", "Stamp PNG")).size(11))
                .padding([7, 10])
                .style(theme::secondary_btn(p))
                .on_press(Message::PickStampFile),
        ].spacing(6),
        txt(tr(lang, "اللون الأساسي لهوية المعمل", "Brand Accent Color")).size(12).color(p.text_muted),
        color_row,
        Space::new().height(4),
        txt(tr(lang, "لغة واتجاه التقرير المطبوع", "Printed Report Language & Direction")).size(12).color(p.text_muted),
        lang_modes,
        txt(tr(lang, "تصميم الهيدر (رأس الصفحة)", "Report Header Style")).size(12).color(p.text_muted),
        header_styles,
    ]
    .spacing(8);

    if cfg.header_style == HeaderStyle::PrePrintedLetterhead {
        controls = controls.push(
            row![
                column![
                    txt(tr(lang, "الهامش العلوي (مم)", "Top Margin (mm)")).size(11).color(p.text_muted),
                    text_input("38", &app.letterhead_top_input)
                        .on_input(Message::ReportLetterheadTop)
                        .padding(7)
                        .style(theme::clean_input(p)),
                ].width(Length::Fill),
                column![
                    txt(tr(lang, "الهامش السفلي (مم)", "Bottom Margin (mm)")).size(11).color(p.text_muted),
                    text_input("24", &app.letterhead_bottom_input)
                        .on_input(Message::ReportLetterheadBottom)
                        .padding(7)
                        .style(theme::clean_input(p)),
                ].width(Length::Fill),
            ]
            .spacing(8),
        );
    }

    controls = controls
        .push(txt(tr(lang, "عناصر التقرير الحديث", "Modern Report Features")).size(12).color(p.text_muted))
        .push(checkbox(cfg.show_range_bar).label(tr(lang, "إظهار مؤشر المعدل الطبيعي البصري", "Show Visual Normal-Range Bar")).on_toggle(Message::ReportToggleRangeBar))
        .push(checkbox(cfg.show_flag_badges).label(tr(lang, "إظهار شارات H / L / Critical الملونة", "Show Color-Coded H / L / Critical Pills")).on_toggle(Message::ReportToggleFlagBadges))
        .push(checkbox(cfg.show_previous_result).label(tr(lang, "إظهار عمود النتيجة السابقة للمقارنة", "Show Previous Result Trend Column")).on_toggle(Message::ReportTogglePrevResult))
        .push(checkbox(cfg.show_qr_code).label(tr(lang, "إظهار رمز QR للتحقق من التقرير", "Show QR Verification Code")).on_toggle(Message::ReportToggleQr))
        .push(checkbox(cfg.show_signature_block).label(tr(lang, "إظهار التوقيع والختم", "Show Director Signature & Stamp")).on_toggle(Message::ReportToggleSignature))
        .push(checkbox(cfg.show_clinical_disclaimer).label(tr(lang, "إظهار ملاحظة المراجعة الطبية", "Show Clinical Correlation Note")).on_toggle(Message::ReportToggleDisclaimer))
        .push(checkbox(cfg.page_break_per_department).label(tr(lang, "صفحة مستقلة لكل قسم", "Page Break per Department")).on_toggle(Message::ReportTogglePageBreak))
        .push(
            row![
                txt(tr(lang, "مقاس إيصال الاستلام:", "Receipt Size:")).size(12).color(p.text_muted),
                button(txt("A5").size(11))
                    .padding([5, 10])
                    .style(if cfg.receipt_format == ReceiptFormat::A5Slip { theme::primary_btn(p) } else { theme::secondary_btn(p) })
                    .on_press(Message::ReportReceiptFormat(ReceiptFormat::A5Slip)),
                button(txt("80mm Thermal").size(11))
                    .padding([5, 10])
                    .style(if cfg.receipt_format == ReceiptFormat::Thermal80mm { theme::primary_btn(p) } else { theme::secondary_btn(p) })
                    .on_press(Message::ReportReceiptFormat(ReceiptFormat::Thermal80mm)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .push(Space::new().height(4))
        .push(
            row![
                button(txt(tr(lang, "تحديث المعاينة الحية", "Refresh Live Preview")).size(12))
                    .padding([9, 14])
                    .style(theme::secondary_btn(p))
                    .on_press(Message::RefreshReportPreview),
                button(txt(tr(lang, "حفظ هوية المعمل والتصميم", "Save Branding & Template")).size(13))
                    .width(Length::Fill)
                    .padding([9, 16])
                    .style(theme::primary_btn(p))
                    .on_press(Message::SaveBrandingAndTemplate),
            ]
            .spacing(8),
        );

    let left_panel = container(controls)
        .width(Length::FillPortion(3))
        .padding(16)
        .style(theme::card_style(p));

    // ---- LIVE A4 REPORT PREVIEW ----
    let preview_body: Element<'_, Message> = if let Some(ref handle) = app.preview_handle {
        image(handle.clone()).width(Length::Fill).into()
    } else {
        container(
            txt(tr(lang, "اضغط تحديث المعاينة لعرض شكل التقرير المطبوع", "Click Refresh Preview to render live A4 report"))
                .size(13)
                .color(p.text_muted),
        )
        .padding(30)
        .into()
    };

    let preview_panel = container(
        column![
            txt(tr(lang, "معاينة حية لتقرير A4 المطبوع", "Live A4 Printed Report Preview"))
                .size(15)
                .color(p.text),
            container(preview_body)
                .padding(8)
                .width(Length::Fill)
                .style(theme::soft_panel_style(p)),
        ]
        .spacing(10),
    )
    .width(Length::FillPortion(3))
    .padding(16)
    .style(theme::card_style(p));

    if lang.is_rtl() {
        row![preview_panel, left_panel].spacing(16).into()
    } else {
        row![left_panel, preview_panel].spacing(16).into()
    }
}
