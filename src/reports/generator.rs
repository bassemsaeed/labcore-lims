use crate::domain::ranges::range_bar_position;
use crate::domain::{
    LabOrder, LabProfile, Language, OrderItem, ResultFlag, RevenueSummary, Sex, TestResultRow,
};
use crate::reports::config::{HeaderStyle, ReceiptFormat, ReportLanguageMode, ReportTemplateConfig};
use crate::reports::printer::{document_to_pdf, render_page_png};
use crate::reports::typst_world::LabTypstWorld;
use chrono::{Local, NaiveDate};
use qrcode::render::svg;
use qrcode::QrCode;
use std::collections::BTreeMap;
use std::path::Path;
use typst::layout::PagedDocument;

pub struct CompiledReport {
    pub document: PagedDocument,
    pub pdf_bytes: Vec<u8>,
}

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' | '#' | '[' | ']' | '{' | '}' | '*' | '_' | '`' | '$' | '@' | '<' | '>' | '"' => {
                out.push('\\');
                out.push(ch);
            }
            '\n' => out.push_str(" \\ "),
            _ => out.push(ch),
        }
    }
    out
}

fn sanitize_hex(hex: &str) -> String {
    let h = hex.trim();
    if h.starts_with('#') && (h.len() == 7 || h.len() == 4) && h[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        h.to_string()
    } else {
        "#0F766E".to_string()
    }
}

fn load_virtual_image(
    path: &Option<String>,
    base_name: &str,
    vfiles: &mut Vec<(String, Vec<u8>)>,
) -> Option<String> {
    let p = path.as_deref()?.trim();
    if p.is_empty() {
        return None;
    }
    let ext = Path::new(p)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_else(|| "png".into());
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "svg") {
        return None;
    }
    let bytes = std::fs::read(p).ok()?;
    let vname = format!("{base_name}.{ext}");
    vfiles.push((vname.clone(), bytes));
    Some(vname)
}

fn build_qr_svg(content: &str) -> Option<Vec<u8>> {
    let code = QrCode::new(content.as_bytes()).ok()?;
    let xml = code
        .render::<svg::Color<'_>>()
        .min_dimensions(96, 96)
        .dark_color(svg::Color("#0F172A"))
        .light_color(svg::Color("#FFFFFF"))
        .build();
    Some(xml.into_bytes())
}

fn compile_typst(markup: String, vfiles: Vec<(String, Vec<u8>)>) -> Result<CompiledReport, String> {
    let world = LabTypstWorld::new(markup, vfiles);
    let warned = typst::compile::<PagedDocument>(&world);
    let document = warned.output.map_err(|errs| {
        errs.iter()
            .map(|e| e.message.to_string())
            .collect::<Vec<_>>()
            .join("; ")
    })?;
    let pdf_bytes = document_to_pdf(&document)?;
    Ok(CompiledReport {
        document,
        pdf_bytes,
    })
}

/// Generates a modern, publication-grade A4 Clinical Lab Report (Arabic RTL, English LTR, or Bilingual).
pub fn generate_lab_report(
    profile: &LabProfile,
    cfg: &ReportTemplateConfig,
    order: &LabOrder,
    results: &[TestResultRow],
) -> Result<CompiledReport, String> {
    let mut vfiles: Vec<(String, Vec<u8>)> = Vec::new();
    let logo_file = load_virtual_image(&profile.logo_path, "logo", &mut vfiles);
    let sig_file = load_virtual_image(&profile.signature_path, "signature", &mut vfiles);
    let stamp_file = load_virtual_image(&profile.stamp_path, "stamp", &mut vfiles);

    let qr_file = if cfg.show_qr_code {
        let payload = format!(
            "LAB:{}|ORD:{}|PT:{}|DATE:{}",
            profile.name_en, order.order_number, order.patient_code, order.created_at
        );
        if let Some(svg_bytes) = build_qr_svg(&payload) {
            vfiles.push(("qr.svg".into(), svg_bytes));
            Some("qr.svg".to_string())
        } else {
            None
        }
    } else {
        None
    };

    let accent = sanitize_hex(
        cfg.accent_color_override
            .as_deref()
            .unwrap_or(&profile.brand_color_hex),
    );
    let is_rtl = cfg.language_mode.is_rtl();
    let dir_str = if is_rtl { "rtl" } else { "ltr" };
    let show_ar = !matches!(cfg.language_mode, ReportLanguageMode::EnglishLtr);
    let show_en = !matches!(cfg.language_mode, ReportLanguageMode::ArabicRtl);

    let top_margin = if cfg.header_style == HeaderStyle::PrePrintedLetterhead {
        cfg.letterhead_top_mm.max(15.0)
    } else {
        12.0
    };
    let bottom_margin = if cfg.header_style == HeaderStyle::PrePrintedLetterhead {
        cfg.letterhead_bottom_mm.max(15.0)
    } else {
        16.0
    };

    let order_date = NaiveDate::parse_from_str(
        order.created_at.get(..10).unwrap_or("2026-01-01"),
        "%Y-%m-%d",
    )
    .unwrap_or_else(|_| Local::now().date_naive());
    let patient_stub = crate::domain::Patient {
        id: order.patient_id,
        patient_code: order.patient_code.clone(),
        full_name_ar: order.patient_name_ar.clone(),
        full_name_en: order.patient_name_en.clone(),
        sex: order.patient_sex,
        dob: order.patient_dob.clone(),
        is_pregnant: order.patient_is_pregnant,
        phone: String::new(),
        national_id: String::new(),
        notes: String::new(),
        created_at: String::new(),
    };
    let age_text = patient_stub.age_display(
        order_date,
        if is_rtl {
            Language::Arabic
        } else {
            Language::English
        },
    );
    let sex_text = order.patient_sex.label(if is_rtl {
        Language::Arabic
    } else {
        Language::English
    });
    let pt_name = if show_ar && !order.patient_name_ar.is_empty() {
        &order.patient_name_ar
    } else if !order.patient_name_en.is_empty() {
        &order.patient_name_en
    } else {
        &order.patient_name_ar
    };

    // Group filled or all results by department -> profile
    let mut grouped: BTreeMap<(String, String), Vec<&TestResultRow>> = BTreeMap::new();
    for r in results {
        let key = (
            format!("{}|{}", r.department, r.department_ar),
            format!("{}|{}", r.profile_name_en, r.profile_name_ar),
        );
        grouped.entry(key).or_default().push(r);
    }

    let mut m = String::with_capacity(16_384);
    m.push_str(&format!(
        r##"#let accent = rgb("{accent}")
#let slate_dark = rgb("#0F172A")
#let slate_mid = rgb("#475569")
#let slate_line = rgb("#E2E8F0")
#let slate_soft = rgb("#F8FAFC")
#let ok_green = rgb("#059669")
#let low_blue = rgb("#2563EB")
#let high_red = rgb("#DC2626")
#let crit_bg = rgb("#FEF2F2")
#let low_bg = rgb("#EFF6FF")

#set page(
  paper: "a4",
  margin: (top: {top_margin}mm, bottom: {bottom_margin}mm, left: 13mm, right: 13mm),
  footer: context [
    #line(length: 100%, stroke: 0.6pt + slate_line)
    #v(2pt)
    #set text(size: 7.5pt, fill: slate_mid)
    #grid(
      columns: (1fr, auto),
      [{footer_left}],
      [{page_label} #counter(page).display("1 / 1", both: true)]
    )
  ]
)
#set text(font: "IBM Plex Sans Arabic", size: {font_pt}pt, fill: slate_dark, dir: {dir_str})
"##,
        font_pt = cfg.font_size_pt,
        footer_left = if is_rtl {
            format!(
                "{} — {} | {}",
                esc(&profile.name_ar),
                esc(&profile.address_ar),
                esc(&profile.phone)
            )
        } else {
            format!(
                "{} — {} | {}",
                esc(&profile.name_en),
                esc(&profile.address_en),
                esc(&profile.phone)
            )
        },
        page_label = if is_rtl { "صفحة" } else { "Page" },
    ));

    // ---- HEADER SECTION ----
    match cfg.header_style {
        HeaderStyle::PrePrintedLetterhead => {
            // Leave top space blank for physical pre-printed lab paper
        }
        HeaderStyle::ModernMedicalBanner => {
            let logo_cell = logo_file
                .as_ref()
                .map(|f| format!(r##"#image("{f}", height: 15mm)"##))
                .unwrap_or_else(|| "[]".into());
            m.push_str(&format!(
                r##"
#block(width: 100%, fill: accent, radius: 6pt, inset: (x: 12pt, y: 10pt))[
  #set text(fill: white)
  #grid(
    columns: (auto, 1fr, auto),
    gutter: 10pt,
    align: horizon,
    [{logo_cell}],
    [
      #text(size: 14pt, weight: "bold")[{lab_primary}]
      #linebreak()
      #text(size: 8.5pt, fill: rgb("#E2E8F0"))[{lab_secondary}]
    ],
    [
      #set text(size: 8pt)
      {phone} #linebreak() {addr}
    ]
  )
]
#v(6pt)
"##,
                lab_primary = if show_ar { esc(&profile.name_ar) } else { esc(&profile.name_en) },
                lab_secondary = if show_ar && show_en {
                    format!("{} • {}", esc(&profile.name_en), esc(&profile.tagline_ar))
                } else if show_ar {
                    esc(&profile.tagline_ar)
                } else {
                    esc(&profile.tagline_en)
                },
                phone = esc(&profile.phone),
                addr = if is_rtl { esc(&profile.address_ar) } else { esc(&profile.address_en) },
            ));
        }
        HeaderStyle::CleanEgyptianLab => {
            let logo_cell = logo_file
                .as_ref()
                .map(|f| format!(r##"#image("{f}", height: 16mm)"##))
                .unwrap_or_else(|| {
                    format!(
                        r##"#box(fill: accent, radius: 6pt, inset: 8pt)[#text(fill: white, size: 12pt, weight: "bold")[LAB]]"##
                    )
                });
            m.push_str(&format!(
                r##"
#grid(
  columns: (auto, 1fr, auto),
  gutter: 10pt,
  align: horizon,
  [{logo_cell}],
  [
    #text(size: 14pt, weight: "bold", fill: accent)[{name_ar}]
    #linebreak()
    #text(size: 10pt, weight: "semibold", fill: slate_dark)[{name_en}]
    #linebreak()
    #text(size: 8pt, fill: slate_mid)[{tagline}]
  ],
  [
    #set text(size: 8pt, fill: slate_mid)
    *Tel:* {phone} #linebreak()
    *WhatsApp:* {wa} #linebreak()
    {addr}
  ]
)
#v(4pt)
#line(length: 100%, stroke: 1.6pt + accent)
#v(6pt)
"##,
                name_ar = if show_ar { esc(&profile.name_ar) } else { esc(&profile.name_en) },
                name_en = if show_ar && show_en { esc(&profile.name_en) } else { String::new() },
                tagline = if is_rtl { esc(&profile.tagline_ar) } else { esc(&profile.tagline_en) },
                phone = esc(&profile.phone),
                wa = esc(&profile.whatsapp),
                addr = if is_rtl { esc(&profile.address_ar) } else { esc(&profile.address_en) },
            ));
        }
        HeaderStyle::MinimalClassic => {
            m.push_str(&format!(
                r##"
#align(center)[
  #text(size: 13pt, weight: "bold", fill: slate_dark)[{title}]
  #linebreak()
  #text(size: 8pt, fill: slate_mid)[{sub}]
]
#v(3pt)
#line(length: 100%, stroke: 0.8pt + slate_dark)
#v(6pt)
"##,
                title = if show_ar && show_en {
                    format!("{}  |  {}", esc(&profile.name_ar), esc(&profile.name_en))
                } else if show_ar {
                    esc(&profile.name_ar)
                } else {
                    esc(&profile.name_en)
                },
                sub = format!("{}  •  {}", esc(&profile.address_ar), esc(&profile.phone)),
            ));
        }
    }

    // ---- PATIENT METADATA CARD ----
    let (lbl_pt, lbl_code, lbl_age, lbl_ord, lbl_doc, lbl_date) = if is_rtl {
        ("اسم المريض:", "كود المريض:", "السن / النوع:", "رقم الطلب:", "الطبيب المحول:", "تاريخ السحب:")
    } else {
        ("Patient Name:", "Patient ID:", "Age / Sex:", "Order No.:", "Referred By:", "Sample Date:")
    };
    let doc_name = order
        .doctor_name
        .as_deref()
        .unwrap_or(if is_rtl { "طلب شخصي" } else { "Self-Referred" });
    let qr_block = qr_file
        .as_ref()
        .map(|f| format!(r##"#image("{f}", width: 17mm)"##))
        .unwrap_or_else(|| "[]".into());

    m.push_str(&format!(
        r##"
#block(width: 100%, fill: slate_soft, stroke: 0.7pt + slate_line, radius: 6pt, inset: 8pt)[
  #grid(
    columns: (1fr, 1fr, auto),
    gutter: 8pt,
    align: horizon,
    [
      #set text(size: 8.5pt)
      #text(fill: slate_mid)[{lbl_pt}] #text(weight: "bold")[{pt_name}] #linebreak()
      #text(fill: slate_mid)[{lbl_age}] *{age_text}* / *{sex_text}* #linebreak()
      #text(fill: slate_mid)[{lbl_doc}] {doc_name}
    ],
    [
      #set text(size: 8.5pt)
      #text(fill: slate_mid)[{lbl_ord}] #text(weight: "bold", fill: accent)[{ord_no}] #linebreak()
      #text(fill: slate_mid)[{lbl_code}] {pt_code} #linebreak()
      #text(fill: slate_mid)[{lbl_date}] {created_at}
    ],
    [{qr_block}]
  )
]
#v(8pt)
"##,
        pt_name = esc(pt_name),
        age_text = esc(&age_text),
        sex_text = esc(sex_text),
        doc_name = esc(doc_name),
        ord_no = esc(&order.order_number),
        pt_code = esc(&order.patient_code),
        created_at = esc(&order.created_at),
    ));

    // ---- RESULTS TABLES GROUPED BY DEPARTMENT / PROFILE ----
    let mut last_dept = String::new();
    let mut dept_idx = 0usize;

    for ((dept_key, prof_key), rows) in &grouped {
        let mut d_parts = dept_key.split('|');
        let dept_en = d_parts.next().unwrap_or("");
        let dept_ar = d_parts.next().unwrap_or("");
        let mut p_parts = prof_key.split('|');
        let prof_en = p_parts.next().unwrap_or("");
        let prof_ar = p_parts.next().unwrap_or("");

        if *dept_key != last_dept {
            if dept_idx > 0 && cfg.page_break_per_department {
                m.push_str("#pagebreak()\n");
            }
            let dept_title = match cfg.language_mode {
                ReportLanguageMode::ArabicRtl => esc(dept_ar),
                ReportLanguageMode::EnglishLtr => esc(dept_en),
                ReportLanguageMode::BilingualRtl => format!("{} — {}", esc(dept_ar), esc(dept_en)),
                ReportLanguageMode::BilingualLtr => format!("{} — {}", esc(dept_en), esc(dept_ar)),
            };
            let bar_side = if is_rtl { "right" } else { "left" };
            m.push_str(&format!(
                r##"
#block(width: 100%, fill: accent.lighten(90%), stroke: ({bar_side}: 3pt + accent), inset: (x: 8pt, y: 4pt), radius: 2pt)[
  #text(weight: "bold", size: 9.5pt, fill: accent)[{dept_title}]
]
#v(3pt)
"##
            ));
            last_dept = dept_key.clone();
            dept_idx += 1;
        }

        let prof_title = match cfg.language_mode {
            ReportLanguageMode::ArabicRtl => esc(prof_ar),
            ReportLanguageMode::EnglishLtr => esc(prof_en),
            ReportLanguageMode::BilingualRtl => format!("{} ({})", esc(prof_ar), esc(prof_en)),
            ReportLanguageMode::BilingualLtr => format!("{} ({})", esc(prof_en), esc(prof_ar)),
        };
        m.push_str(&format!(
            r##"#text(weight: "semibold", size: 9pt, fill: slate_dark)[{prof_title}]
#v(2pt)
"##
        ));

        // Build column layout dynamically based on user toggles
        let mut col_widths = vec!["2.3fr", "0.95fr"];
        let mut headers = vec![
            if is_rtl { "التحليل" } else { "Test Parameter" },
            if is_rtl { "النتيجة" } else { "Result" },
        ];
        if cfg.show_flag_badges {
            col_widths.push("0.55fr");
            headers.push(if is_rtl { "الحالة" } else { "Flag" });
        }
        if cfg.show_range_bar {
            col_widths.push("1.1fr");
            headers.push(if is_rtl { "المؤشر" } else { "Indicator" });
        }
        col_widths.push("1.3fr");
        headers.push(if is_rtl { "المعدل الطبيعي" } else { "Reference Range" });
        col_widths.push("0.7fr");
        headers.push(if is_rtl { "الوحدة" } else { "Unit" });
        if cfg.show_previous_result {
            col_widths.push("0.75fr");
            headers.push(if is_rtl { "السابق" } else { "Prev." });
        }

        m.push_str(&format!(
            r##"#table(
  columns: ({cols}),
  stroke: (x: none, y: 0.4pt + slate_line),
  inset: (x: 5pt, y: 4.5pt),
  align: horizon,
  fill: (_, y) => if y == 0 {{ slate_soft }} else {{ none }},
  table.header({hdrs}),
"##,
            cols = col_widths.join(", "),
            hdrs = headers
                .iter()
                .map(|h| format!("[#text(weight: \"bold\", size: 8pt, fill: slate_mid)[{h}]]"))
                .collect::<Vec<_>>()
                .join(", "),
        ));

        for r in rows {
            let test_label = match cfg.language_mode {
                ReportLanguageMode::ArabicRtl => esc(&r.parameter_name_ar),
                ReportLanguageMode::EnglishLtr => esc(&r.parameter_name_en),
                ReportLanguageMode::BilingualRtl => {
                    format!("{} #text(size: 7.5pt, fill: slate_mid)[({})]", esc(&r.parameter_name_ar), esc(&r.parameter_name_en))
                }
                ReportLanguageMode::BilingualLtr => {
                    format!("{} #text(size: 7.5pt, fill: slate_mid)[({})]", esc(&r.parameter_name_en), esc(&r.parameter_name_ar))
                }
            };

            let val_display = if r.raw_value.trim().is_empty() {
                "—".to_string()
            } else {
                esc(&r.raw_value)
            };
            let val_styled = match r.flag {
                ResultFlag::High | ResultFlag::CriticalHigh | ResultFlag::QualitativeAbnormal => {
                    format!(r##"#text(weight: "bold", fill: high_red)[{val_display}]"##)
                }
                ResultFlag::Low | ResultFlag::CriticalLow => {
                    format!(r##"#text(weight: "bold", fill: low_blue)[{val_display}]"##)
                }
                _ => format!(r##"#text(weight: "semibold")[{val_display}]"##),
            };

            let mut cells = vec![format!("[{test_label}]"), format!("[{val_styled}]")];

            if cfg.show_flag_badges {
                let badge = match r.flag {
                    ResultFlag::High => r##"#box(fill: crit_bg, inset: (x: 4pt, y: 1.5pt), radius: 3pt)[#text(size: 7pt, weight: "bold", fill: high_red)[H]]"##.into(),
                    ResultFlag::CriticalHigh => r##"#box(fill: high_red, inset: (x: 4pt, y: 1.5pt), radius: 3pt)[#text(size: 7pt, weight: "bold", fill: white)[HH!]]"##.into(),
                    ResultFlag::Low => r##"#box(fill: low_bg, inset: (x: 4pt, y: 1.5pt), radius: 3pt)[#text(size: 7pt, weight: "bold", fill: low_blue)[L]]"##.into(),
                    ResultFlag::CriticalLow => r##"#box(fill: low_blue, inset: (x: 4pt, y: 1.5pt), radius: 3pt)[#text(size: 7pt, weight: "bold", fill: white)[LL!]]"##.into(),
                    ResultFlag::QualitativeAbnormal => r##"#box(fill: crit_bg, inset: (x: 4pt, y: 1.5pt), radius: 3pt)[#text(size: 7pt, weight: "bold", fill: high_red)[!]]"##.into(),
                    ResultFlag::Normal | ResultFlag::QualitativeNormal => {
                        r##"#text(size: 7.5pt, fill: ok_green)[✓]"##.into()
                    }
                    ResultFlag::Pending => String::new(),
                };
                cells.push(format!("[{badge}]"));
            }

            if cfg.show_range_bar {
                let bar = if let Some(val) = r.numeric_value {
                    if let Some(pos) = range_bar_position(val, r.range_low, r.range_high) {
                        let dot_color = match r.flag {
                            ResultFlag::High | ResultFlag::CriticalHigh => "high_red",
                            ResultFlag::Low | ResultFlag::CriticalLow => "low_blue",
                            _ => "ok_green",
                        };
                        let pct_x = (pos * 100.0).clamp(4.0, 94.0);
                        format!(
                            r##"#box(width: 100%, height: 6pt, radius: 3pt, fill: slate_line)[
  #place(left + horizon, dx: 25%)[#rect(width: 50%, height: 6pt, fill: ok_green.lighten(70%))]
  #place(left + horizon, dx: {pct_x:.1}% - 2.5pt)[#circle(radius: 2.8pt, fill: {dot_color})]
]"##
                        )
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };
                cells.push(format!("[{bar}]"));
            }

            cells.push(format!(
                "[#text(size: 8pt, fill: slate_mid)[{}]]",
                esc(&r.matched_range_text)
            ));
            cells.push(format!(
                "[#text(size: 8pt, fill: slate_mid)[{}]]",
                esc(&r.unit)
            ));
            if cfg.show_previous_result {
                let prev = r.previous_value.as_deref().unwrap_or("—");
                cells.push(format!("[#text(size: 8pt, fill: slate_mid)[{}]]", esc(prev)));
            }

            m.push_str("  ");
            m.push_str(&cells.join(", "));
            m.push_str(",\n");
        }
        m.push_str(")\n#v(6pt)\n");
    }

    // ---- CLINICAL COMMENT ----
    if !order.clinical_comment.trim().is_empty() {
        let lbl = if is_rtl { "ملاحظات الطبيب / المعمل:" } else { "Clinical Comment:" };
        m.push_str(&format!(
            r##"
#block(width: 100%, fill: slate_soft, stroke: 0.5pt + slate_line, radius: 4pt, inset: 7pt)[
  #text(weight: "bold", size: 8.5pt, fill: accent)[{lbl}] #linebreak()
  #text(size: 8.5pt)[{comment}]
]
#v(6pt)
"##,
            comment = esc(&order.clinical_comment)
        ));
    }

    // ---- SIGNATURE & DISCLAIMER ----
    if cfg.show_signature_block {
        let sig_img = sig_file
            .as_ref()
            .map(|f| format!(r##"#image("{f}", height: 12mm)"##))
            .unwrap_or_else(|| r##"#v(10mm)"##.into());
        let stamp_img = stamp_file
            .as_ref()
            .map(|f| format!(r##"#image("{f}", height: 15mm)"##))
            .unwrap_or_else(|| "[]".into());
        let dir_name = if is_rtl {
            esc(&profile.director_name_ar)
        } else {
            esc(&profile.director_name_en)
        };
        let dir_title = if is_rtl {
            esc(&profile.director_title_ar)
        } else {
            esc(&profile.director_title_en)
        };
        let verified_lbl = if is_rtl {
            "اعتماد مدير المعمل"
        } else {
            "Approved & Signed By"
        };
        m.push_str(&format!(
            r##"
#v(6pt)
#grid(
  columns: (1fr, auto, auto),
  gutter: 12pt,
  align: bottom,
  [
    {disclaimer}
  ],
  [{stamp_img}],
  [
    #align(center)[
      #text(size: 7.5pt, fill: slate_mid)[{verified_lbl}] #linebreak()
      {sig_img} #linebreak()
      #text(weight: "bold", size: 9pt)[{dir_name}] #linebreak()
      #text(size: 7.5pt, fill: slate_mid)[{dir_title}]
    ]
  ]
)
"##,
            disclaimer = if cfg.show_clinical_disclaimer {
                let note = if is_rtl {
                    esc(&cfg.footer_note_ar)
                } else {
                    esc(&cfg.footer_note_en)
                };
                format!(r##"#text(size: 7.5pt, fill: slate_mid, style: "italic")[{note}]"##)
            } else {
                String::new()
            }
        ));
    }

    compile_typst(m, vfiles)
}

/// Generates a crisp Patient Intake / Billing Receipt (A5 or 80mm Thermal).
pub fn generate_intake_receipt(
    profile: &LabProfile,
    cfg: &ReportTemplateConfig,
    order: &LabOrder,
    items: &[OrderItem],
    lang: Language,
) -> Result<CompiledReport, String> {
    let mut vfiles = Vec::new();
    let accent = sanitize_hex(
        cfg.accent_color_override
            .as_deref()
            .unwrap_or(&profile.brand_color_hex),
    );
    let is_rtl = lang.is_rtl();
    let dir_str = if is_rtl { "rtl" } else { "ltr" };
    let curr = profile.currency_symbol(lang);

    let (page_spec, font_pt) = match cfg.receipt_format {
        ReceiptFormat::Thermal80mm => ("width: 80mm, height: auto, margin: 4mm", 8.0),
        ReceiptFormat::A5Slip => ("paper: \"a5\", margin: 10mm", 9.0),
    };

    let qr_svg = build_qr_svg(&order.order_number);
    let qr_block = if let Some(b) = qr_svg {
        vfiles.push(("qr.svg".into(), b));
        r##"#image("qr.svg", width: 15mm)"##
    } else {
        ""
    };

    let mut rows_markup = String::new();
    for it in items {
        let lbl = if is_rtl { &it.label_ar } else { &it.label_en };
        rows_markup.push_str(&format!(
            "  [{}], [{} {}],\n",
            esc(lbl),
            format!("{:.0}", it.unit_price),
            esc(curr)
        ));
    }

    let (t_receipt, t_pt, t_ord, t_sub, t_disc, t_home, t_tot, t_paid, t_rem) = if is_rtl {
        (
            "إيصال استلام عينات وسداد",
            "المريض",
            "رقم الطلب",
            "الإجمالي الفرعي",
            "الخصم",
            "رسوم السحب المنزلي",
            "الإجمالي الصافي",
            "المدفوع",
            "المتبقي",
        )
    } else {
        (
            "Patient Intake & Billing Receipt",
            "Patient",
            "Order #",
            "Subtotal",
            "Discount",
            "Home Visit Fee",
            "Net Total",
            "Paid",
            "Remaining Balance",
        )
    };

    let pt_name = if is_rtl { &order.patient_name_ar } else { &order.patient_name_en };
    let markup = format!(
        r##"#let accent = rgb("{accent}")
#set page({page_spec})
#set text(font: "IBM Plex Sans Arabic", size: {font_pt}pt, dir: {dir_str})

#align(center)[
  #text(size: 12pt, weight: "bold", fill: accent)[{lab_name}] #linebreak()
  #text(size: 8pt, fill: rgb("#475569"))[{phone} • {addr}] #linebreak()
  #v(3pt)
  #box(fill: accent.lighten(88%), inset: (x: 8pt, y: 3pt), radius: 3pt)[
    #text(weight: "bold", fill: accent)[{t_receipt}]
  ]
]
#v(6pt)
#grid(
  columns: (1fr, auto),
  align: horizon,
  [
    *{t_pt}:* {pt_name} ({pt_code}) #linebreak()
    *{t_ord}:* {ord_no} #linebreak()
    {created_at}
  ],
  [{qr_block}]
)
#v(5pt)
#table(
  columns: (1fr, auto),
  stroke: (x: none, y: 0.4pt + rgb("#CBD5E1")),
  inset: 4pt,
{rows_markup}
)
#v(4pt)
#align(end)[
  {t_sub}: {sub:.0} {curr} #linebreak()
  {disc_line}
  {home_line}
  #text(weight: "bold", size: 10pt)[{t_tot}: {tot:.0} {curr}] #linebreak()
  {t_paid}: {paid:.0} {curr} #linebreak()
  #text(weight: "bold", fill: rgb("#DC2626"))[{t_rem}: {rem:.0} {curr}]
]
"##,
        lab_name = esc(profile.display_name(lang)),
        phone = esc(&profile.phone),
        addr = esc(if is_rtl { &profile.address_ar } else { &profile.address_en }),
        pt_name = esc(pt_name),
        pt_code = esc(&order.patient_code),
        ord_no = esc(&order.order_number),
        created_at = esc(&order.created_at),
        sub = order.subtotal,
        disc_line = if order.discount_amount > 0.0 {
            format!("{t_disc}: -{:.0} {} #linebreak()", order.discount_amount, esc(curr))
        } else {
            String::new()
        },
        home_line = if order.home_visit_fee > 0.0 {
            format!("{t_home}: +{:.0} {} #linebreak()", order.home_visit_fee, esc(curr))
        } else {
            String::new()
        },
        tot = order.total_amount,
        paid = order.paid_amount,
        rem = order.remaining_balance(),
        curr = esc(curr),
    );

    compile_typst(markup, vfiles)
}

/// Generates an A4 Daily / Date-Range Financial Revenue Report.
pub fn generate_revenue_report(
    profile: &LabProfile,
    summary: &RevenueSummary,
    lang: Language,
) -> Result<CompiledReport, String> {
    let accent = sanitize_hex(&profile.brand_color_hex);
    let is_rtl = lang.is_rtl();
    let dir_str = if is_rtl { "rtl" } else { "ltr" };
    let curr = esc(profile.currency_symbol(lang));

    let title = if is_rtl {
        format!("تقرير الإيرادات اليومي ({} إلى {})", summary.date_from, summary.date_to)
    } else {
        format!("Daily Revenue Summary ({} to {})", summary.date_from, summary.date_to)
    };

    let mut method_rows = String::new();
    for (m, amt) in &summary.by_method {
        method_rows.push_str(&format!(
            "  [{}], [{:.0} {}],\n",
            esc(m.label(lang)),
            amt,
            curr
        ));
    }
    if method_rows.is_empty() {
        method_rows.push_str("  [—], [0],\n");
    }

    let mut doc_rows = String::new();
    for d in &summary.by_doctor {
        let name = if is_rtl { &d.name_ar } else { &d.name_en };
        doc_rows.push_str(&format!(
            "  [{}], [{}], [{:.0} {}],\n",
            esc(name),
            d.order_count,
            d.total_billed,
            curr
        ));
    }
    if doc_rows.is_empty() {
        doc_rows.push_str("  [—], [0], [0],\n");
    }

    let markup = format!(
        r##"#let accent = rgb("{accent}")
#set page(paper: "a4", margin: 14mm)
#set text(font: "IBM Plex Sans Arabic", size: 9.5pt, dir: {dir_str})

#text(size: 14pt, weight: "bold", fill: accent)[{lab_name}] #linebreak()
#text(size: 11pt, weight: "semibold")[{title}]
#v(4pt)
#line(length: 100%, stroke: 1.2pt + accent)
#v(8pt)

#table(
  columns: (1fr, 1fr, 1fr, 1fr),
  stroke: 0.5pt + rgb("#CBD5E1"),
  inset: 7pt,
  fill: rgb("#F8FAFC"),
  [*{l_orders}* #linebreak() #text(size: 12pt, weight: "bold")[{orders}]],
  [*{l_net}* #linebreak() #text(size: 12pt, weight: "bold", fill: accent)[{net:.0} {curr}]],
  [*{l_coll}* #linebreak() #text(size: 12pt, weight: "bold", fill: rgb("#059669"))[{coll:.0} {curr}]],
  [*{l_out}* #linebreak() #text(size: 12pt, weight: "bold", fill: rgb("#DC2626"))[{out:.0} {curr}]],
)
#v(10pt)
#text(weight: "bold", size: 10pt)[{l_methods}]
#table(columns: (1fr, auto), stroke: 0.4pt + rgb("#CBD5E1"), inset: 5pt, {method_rows})
#v(10pt)
#text(weight: "bold", size: 10pt)[{l_docs}]
#table(columns: (1fr, auto, auto), stroke: 0.4pt + rgb("#CBD5E1"), inset: 5pt, {doc_rows})
"##,
        lab_name = esc(profile.display_name(lang)),
        title = esc(&title),
        l_orders = if is_rtl { "عدد الطلبات" } else { "Orders" },
        l_net = if is_rtl { "صافي الفواتير" } else { "Net Billed" },
        l_coll = if is_rtl { "إجمالي التحصيل" } else { "Collected" },
        l_out = if is_rtl { "المتبقي (آجل)" } else { "Outstanding" },
        l_methods = if is_rtl { "التحصيل حسب طريقة الدفع" } else { "Collections by Payment Method" },
        l_docs = if is_rtl { "تحويلات الأطباء" } else { "Referring Doctors Breakdown" },
        orders = summary.order_count,
        net = summary.net_billed,
        coll = summary.total_collected,
        out = summary.total_outstanding,
    );

    compile_typst(markup, Vec::new())
}

/// Generates a sample live-preview PNG (first page) for the Report Designer UI.
pub fn render_sample_report_preview_png(
    profile: &LabProfile,
    cfg: &ReportTemplateConfig,
) -> Result<Vec<u8>, String> {
    let sample_order = LabOrder {
        id: 1,
        order_number: "ORD-20261224-0042".into(),
        patient_id: 1,
        patient_name_ar: "يوسف محمد السيد".into(),
        patient_name_en: "Youssef Mohamed El-Sayed".into(),
        patient_code: "PT-2026-0108".into(),
        patient_sex: Sex::Male,
        patient_dob: "1994-05-15".into(),
        patient_is_pregnant: false,
        doctor_id: Some(1),
        doctor_name: Some("د. محمد عبد الرحمن".into()),
        contract_id: None,
        contract_name: None,
        status: crate::domain::OrderStatus::Approved,
        is_home_visit: false,
        home_visit_fee: 0.0,
        subtotal: 580.0,
        discount_amount: 0.0,
        total_amount: 580.0,
        paid_amount: 580.0,
        created_by: 1,
        approved_by: Some(1),
        approved_by_name: Some(profile.director_name_ar.clone()),
        approved_at: Some("2026-12-24 14:30".into()),
        clinical_comment: "Mild microcytic anemia noted; recommend Serum Ferritin follow-up.".into(),
        created_at: "2026-12-24 10:15:00".into(),
        has_critical: false,
        result_count: 5,
        filled_count: 5,
    };

    let sample_results = vec![
        TestResultRow {
            id: 1, order_id: 1, parameter_id: 1, parameter_code: "HGB".into(),
            parameter_name_en: "Hemoglobin (Hb)".into(), parameter_name_ar: "الهيموجلوبين".into(),
            profile_id: 1, profile_name_en: "Complete Blood Count (CBC)".into(), profile_name_ar: "صورة الدم الكاملة".into(),
            department: "Hematology".into(), department_ar: "أمراض الدم".into(),
            unit: "g/dL".into(), value_type: "numeric".into(), formula_key: None,
            raw_value: "11.8".into(), numeric_value: Some(11.8), flag: ResultFlag::Low,
            is_auto_calculated: false, is_manual_override: false,
            matched_range_text: "13.5 – 17.5".into(), range_low: Some(13.5), range_high: Some(17.5),
            previous_value: Some("12.4".into()), note: String::new(), display_order: 1,
        },
        TestResultRow {
            id: 2, order_id: 1, parameter_id: 2, parameter_code: "WBC".into(),
            parameter_name_en: "White Blood Cells (WBC)".into(), parameter_name_ar: "كرات الدم البيضاء".into(),
            profile_id: 1, profile_name_en: "Complete Blood Count (CBC)".into(), profile_name_ar: "صورة الدم الكاملة".into(),
            department: "Hematology".into(), department_ar: "أمراض الدم".into(),
            unit: "×10³/µL".into(), value_type: "numeric".into(), formula_key: None,
            raw_value: "7.4".into(), numeric_value: Some(7.4), flag: ResultFlag::Normal,
            is_auto_calculated: false, is_manual_override: false,
            matched_range_text: "4 – 11".into(), range_low: Some(4.0), range_high: Some(11.0),
            previous_value: Some("6.9".into()), note: String::new(), display_order: 2,
        },
        TestResultRow {
            id: 3, order_id: 1, parameter_id: 3, parameter_code: "PLT".into(),
            parameter_name_en: "Platelet Count".into(), parameter_name_ar: "الصفائح الدموية".into(),
            profile_id: 1, profile_name_en: "Complete Blood Count (CBC)".into(), profile_name_ar: "صورة الدم الكاملة".into(),
            department: "Hematology".into(), department_ar: "أمراض الدم".into(),
            unit: "×10³/µL".into(), value_type: "numeric".into(), formula_key: None,
            raw_value: "285".into(), numeric_value: Some(285.0), flag: ResultFlag::Normal,
            is_auto_calculated: false, is_manual_override: false,
            matched_range_text: "150 – 450".into(), range_low: Some(150.0), range_high: Some(450.0),
            previous_value: Some("270".into()), note: String::new(), display_order: 3,
        },
        TestResultRow {
            id: 4, order_id: 1, parameter_id: 4, parameter_code: "ALT".into(),
            parameter_name_en: "ALT (SGPT)".into(), parameter_name_ar: "إنزيم الكبد (ALT)".into(),
            profile_id: 2, profile_name_en: "Liver Function Tests".into(), profile_name_ar: "وظائف الكبد".into(),
            department: "Clinical Chemistry".into(), department_ar: "الكيمياء الحيوية".into(),
            unit: "U/L".into(), value_type: "numeric".into(), formula_key: None,
            raw_value: "62".into(), numeric_value: Some(62.0), flag: ResultFlag::High,
            is_auto_calculated: false, is_manual_override: false,
            matched_range_text: "7 – 45".into(), range_low: Some(7.0), range_high: Some(45.0),
            previous_value: Some("48".into()), note: String::new(), display_order: 1,
        },
        TestResultRow {
            id: 5, order_id: 1, parameter_id: 5, parameter_code: "HBA1C".into(),
            parameter_name_en: "HbA1c".into(), parameter_name_ar: "السكر التراكمي".into(),
            profile_id: 3, profile_name_en: "Diabetes Profile".into(), profile_name_ar: "تحاليل السكر".into(),
            department: "Clinical Chemistry".into(), department_ar: "الكيمياء الحيوية".into(),
            unit: "%".into(), value_type: "numeric".into(), formula_key: None,
            raw_value: "5.4".into(), numeric_value: Some(5.4), flag: ResultFlag::Normal,
            is_auto_calculated: false, is_manual_override: false,
            matched_range_text: "4 – 5.6".into(), range_low: Some(4.0), range_high: Some(5.6),
            previous_value: None, note: String::new(), display_order: 1,
        },
    ];

    let compiled = generate_lab_report(profile, cfg, &sample_order, &sample_results)?;
    render_page_png(&compiled.document, 0, 110.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_rtl_ltr_and_letterhead_pdfs_and_preview_png() {
        let profile = LabProfile::default();
        for mode in ReportLanguageMode::ALL {
            let mut cfg = ReportTemplateConfig::default();
            cfg.language_mode = mode;
            let png = render_sample_report_preview_png(&profile, &cfg).expect("preview png");
            assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
        }
        let mut lh_cfg = ReportTemplateConfig::default();
        lh_cfg.header_style = HeaderStyle::PrePrintedLetterhead;
        let png = render_sample_report_preview_png(&profile, &lh_cfg).expect("letterhead png");
        assert!(png.len() > 2000);
    }
}
