use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportLanguageMode {
    ArabicRtl,
    EnglishLtr,
    BilingualRtl,
    BilingualLtr,
}

impl ReportLanguageMode {
    pub const ALL: [ReportLanguageMode; 4] = [
        ReportLanguageMode::BilingualRtl,
        ReportLanguageMode::ArabicRtl,
        ReportLanguageMode::BilingualLtr,
        ReportLanguageMode::EnglishLtr,
    ];

    pub fn is_rtl(self) -> bool {
        matches!(self, ReportLanguageMode::ArabicRtl | ReportLanguageMode::BilingualRtl)
    }

    pub fn label_en(self) -> &'static str {
        match self {
            ReportLanguageMode::ArabicRtl => "Arabic Only (RTL)",
            ReportLanguageMode::EnglishLtr => "English Only (LTR)",
            ReportLanguageMode::BilingualRtl => "Bilingual Arabic + English (RTL)",
            ReportLanguageMode::BilingualLtr => "Bilingual English + Arabic (LTR)",
        }
    }

    pub fn label_ar(self) -> &'static str {
        match self {
            ReportLanguageMode::ArabicRtl => "عربي فقط (من اليمين لليسار)",
            ReportLanguageMode::EnglishLtr => "إنجليزي فقط (من اليسار لليمين)",
            ReportLanguageMode::BilingualRtl => "ثنائي اللغة عربي + إنجليزي (RTL)",
            ReportLanguageMode::BilingualLtr => "ثنائي اللغة إنجليزي + عربي (LTR)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeaderStyle {
    ModernMedicalBanner,
    CleanEgyptianLab,
    MinimalClassic,
    PrePrintedLetterhead,
}

impl HeaderStyle {
    pub const ALL: [HeaderStyle; 4] = [
        HeaderStyle::CleanEgyptianLab,
        HeaderStyle::ModernMedicalBanner,
        HeaderStyle::MinimalClassic,
        HeaderStyle::PrePrintedLetterhead,
    ];

    pub fn label_en(self) -> &'static str {
        match self {
            HeaderStyle::ModernMedicalBanner => "Modern Full-Width Banner",
            HeaderStyle::CleanEgyptianLab => "Clean Egyptian Lab (Logo + Split Info)",
            HeaderStyle::MinimalClassic => "Minimal Classic Header",
            HeaderStyle::PrePrintedLetterhead => "Pre-Printed Letterhead (Blank Margins)",
        }
    }

    pub fn label_ar(self) -> &'static str {
        match self {
            HeaderStyle::ModernMedicalBanner => "شريط علوي عصري ملون",
            HeaderStyle::CleanEgyptianLab => "تصميم معامل مصر الحديث (شعار + بيانات)",
            HeaderStyle::MinimalClassic => "تصميم كلاسيكي هادئ",
            HeaderStyle::PrePrintedLetterhead => "ورق معمل مطبوع مسبقاً (هوامش فارغة)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReceiptFormat {
    A5Slip,
    Thermal80mm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportTemplateConfig {
    pub language_mode: ReportLanguageMode,
    pub header_style: HeaderStyle,
    pub letterhead_top_mm: f32,
    pub letterhead_bottom_mm: f32,
    pub accent_color_override: Option<String>,
    pub font_size_pt: f32,
    pub show_range_bar: bool,
    pub show_flag_badges: bool,
    pub show_previous_result: bool,
    pub show_qr_code: bool,
    pub show_signature_block: bool,
    pub show_clinical_disclaimer: bool,
    pub page_break_per_department: bool,
    pub footer_note_ar: String,
    pub footer_note_en: String,
    pub receipt_format: ReceiptFormat,
}

impl Default for ReportTemplateConfig {
    fn default() -> Self {
        Self {
            language_mode: ReportLanguageMode::BilingualRtl,
            header_style: HeaderStyle::CleanEgyptianLab,
            letterhead_top_mm: 38.0,
            letterhead_bottom_mm: 24.0,
            accent_color_override: None,
            font_size_pt: 9.5,
            show_range_bar: true,
            show_flag_badges: true,
            show_previous_result: true,
            show_qr_code: true,
            show_signature_block: true,
            show_clinical_disclaimer: true,
            page_break_per_department: false,
            footer_note_ar: "يُرجى مراجعة الطبيب المعالج لتفسير النتائج في ضوء الحالة الإكلينيكية.".to_string(),
            footer_note_en: "Please correlate laboratory findings with clinical presentation by your physician.".to_string(),
            receipt_format: ReceiptFormat::A5Slip,
        }
    }
}
