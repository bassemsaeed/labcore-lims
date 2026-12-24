use crate::domain::ranges::{format_range_text, match_reference_range};
use crate::i18n::tr;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::txt;
use crate::ui::{AgeSimGroup, LabApp, Message};
use iced::widget::{button, column, container, row, text_input, Space};
use iced::{Alignment, Element, Length};

pub fn view<'a>(app: &'a LabApp, p: Palette) -> Element<'a, Message> {
    let lang = app.lang;
    let curr = app.lab_profile.currency_symbol(lang);
    let q = app.encyc_search.trim().to_lowercase();

    // ---- LEFT/START: SEARCHABLE TEST LIST ----
    let mut list_col = column![
        txt(tr(lang, "دليل التحاليل الطبية", "Clinical Test Encyclopedia")).size(16).color(p.text),
        text_input(
            tr(lang, "ابحث باسم التحليل (عربي / إنجليزي / كود)...", "Search by test name (Arabic / English / Code)..."),
            &app.encyc_search
        )
        .on_input(Message::EncycSearchChanged)
        .padding(9)
        .style(theme::clean_input(p)),
    ]
    .spacing(8);

    for prof in &app.profiles {
        if !q.is_empty()
            && !prof.name_en.to_lowercase().contains(&q)
            && !prof.name_ar.to_lowercase().contains(&q)
            && !prof.code.to_lowercase().contains(&q)
            && !prof.department.to_lowercase().contains(&q)
        {
            continue;
        }
        let selected = app.encyc_selected_profile_id == Some(prof.id);
        list_col = list_col.push(
            button(
                column![
                    txt(if lang.is_rtl() { &prof.name_ar } else { &prof.name_en }).size(13),
                    txt(format!(
                        "{} • {} • {:.0} {curr}",
                        prof.code,
                        if lang.is_rtl() { &prof.department_ar } else { &prof.department },
                        prof.price
                    ))
                    .size(10)
                    .color(if selected { p.accent } else { p.text_muted }),
                ]
                .spacing(2)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([9, 12])
            .style(theme::nav_btn(p, selected))
            .on_press(Message::EncycSelectProfile(prof.id)),
        );
    }

    let left_panel = container(list_col)
        .width(Length::FillPortion(2))
        .padding(14)
        .style(theme::card_style(p));

    // ---- RIGHT/END: DETAILED TEST KNOWLEDGE CARD + AGE SIMULATOR ----
    let detail_panel: Element<'_, Message> = if let Some(prof) = app
        .encyc_selected_profile_id
        .and_then(|id| app.profiles.iter().find(|x| x.id == id))
    {
        let (sim_days, sim_sex, sim_preg) = app.encyc_age_sim.params();

        let mut sim_row = row![].spacing(6);
        for g in AgeSimGroup::ALL.iter().take(4) {
            sim_row = sim_row.push(
                button(txt(g.label(lang)).size(11))
                    .padding([5, 9])
                    .style(if app.encyc_age_sim == *g {
                        theme::primary_btn(p)
                    } else {
                        theme::secondary_btn(p)
                    })
                    .on_press(Message::EncycAgeSim(*g)),
            );
        }
        let mut sim_row2 = row![].spacing(6);
        for g in AgeSimGroup::ALL.iter().skip(4) {
            sim_row2 = sim_row2.push(
                button(txt(g.label(lang)).size(11))
                    .padding([5, 9])
                    .style(if app.encyc_age_sim == *g {
                        theme::primary_btn(p)
                    } else {
                        theme::secondary_btn(p)
                    })
                    .on_press(Message::EncycAgeSim(*g)),
            );
        }

        let mut detail = column![
            row![
                column![
                    txt(if lang.is_rtl() { &prof.name_ar } else { &prof.name_en }).size(19).color(p.accent),
                    txt(if lang.is_rtl() { &prof.name_en } else { &prof.name_ar }).size(12).color(p.text_muted),
                ]
                .width(Length::Fill),
                container(txt(format!("🧪 {}", prof.tube_color)).size(11).color(p.info))
                    .padding([5, 10])
                    .style(theme::pill_style(p.info_soft, p.info)),
                container(txt(format!("⏱ {}h", prof.turnaround_hours)).size(11).color(p.accent))
                    .padding([5, 10])
                    .style(theme::pill_style(p.accent_soft, p.accent)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            // What it is / Preparation / Methodology
            container(
                column![
                    txt(tr(lang, "ما هو هذا التحليل؟", "What is this test?")).size(13).color(p.accent),
                    txt(if lang.is_rtl() { &prof.description_ar } else { &prof.description_en }).size(12).color(p.text),
                    Space::new().height(4),
                    txt(tr(lang, "العينة وشروط التحضير والصيام:", "Specimen & Patient Preparation:")).size(13).color(p.accent),
                    txt(format!(
                        "{} — {}",
                        if lang.is_rtl() { &prof.sample_type_ar } else { &prof.sample_type_en },
                        if lang.is_rtl() { &prof.prep_ar } else { &prof.prep_en }
                    ))
                    .size(12)
                    .color(p.text),
                    Space::new().height(4),
                    txt(tr(lang, "كيف يُجرى التحليل بالمعمل؟", "How is it performed?")).size(13).color(p.accent),
                    txt(if lang.is_rtl() { &prof.procedure_ar } else { &prof.procedure_en }).size(12).color(p.text),
                ]
                .spacing(4)
            )
            .padding(12)
            .width(Length::Fill)
            .style(theme::soft_panel_style(p)),
            // Age / Sex Simulator
            container(
                column![
                    txt(tr(
                        lang,
                        "محاكي الفئة العمرية والنوع (اضغط لمعرفة المعدل الطبيعي لكل عمر):",
                        "Age & Sex Reference Range Simulator (click any group to highlight exact normal range):",
                    ))
                    .size(12)
                    .color(p.text_muted),
                    sim_row,
                    sim_row2,
                ]
                .spacing(6)
            )
            .padding(12)
            .width(Length::Fill)
            .style(theme::soft_panel_style(p)),
        ]
        .spacing(12);

        // Parameters + Stratified Ranges + High/Low Meaning
        for tp in &app.encyc_params {
            let ranges = app.encyc_ranges.get(&tp.id).cloned().unwrap_or_default();
            let matched = match_reference_range(&ranges, sim_days, sim_sex, sim_preg);
            let active_range_txt = matched.map(format_range_text).unwrap_or_else(|| "—".into());

            let mut range_table = column![].spacing(3);
            for r in &ranges {
                let is_matched = matched.map(|m| m.id == r.id).unwrap_or(false);
                let grp = if lang.is_rtl() { &r.group_label_ar } else { &r.group_label_en };
                let row_el = container(
                    row![
                        txt(grp).size(11).color(if is_matched { p.accent } else { p.text }).width(Length::Fill),
                        txt(format_range_text(r)).size(11).color(if is_matched { p.accent } else { p.text }),
                        txt(&tp.unit).size(10).color(p.text_muted).width(65),
                    ]
                    .spacing(8),
                )
                .padding([4, 8])
                .width(Length::Fill)
                .style(if is_matched {
                    theme::pill_style(p.accent_soft, p.accent)
                } else {
                    theme::soft_panel_style(p)
                });
                range_table = range_table.push(row_el);
            }

            let high_txt = if lang.is_rtl() { &tp.high_meaning_ar } else { &tp.high_meaning_en };
            let low_txt = if lang.is_rtl() { &tp.low_meaning_ar } else { &tp.low_meaning_en };

            let mut p_card = column![
                row![
                    txt(format!(
                        "{} ({})",
                        if lang.is_rtl() { &tp.name_ar } else { &tp.name_en },
                        tp.code
                    ))
                    .size(14)
                    .color(p.text)
                    .width(Length::Fill),
                    container(
                        txt(format!(
                            "{}: {} {}",
                            app.encyc_age_sim.label(lang),
                            active_range_txt,
                            tp.unit
                        ))
                        .size(11)
                        .color(p.success)
                    )
                    .padding([4, 10])
                    .style(theme::pill_style(p.success_soft, p.success)),
                ]
                .align_y(Alignment::Center),
                range_table,
            ]
            .spacing(6);

            if !high_txt.is_empty() {
                p_card = p_card.push(
                    txt(format!("▲ {}: {}", tr(lang, "أسباب الارتفاع", "High Result Meaning"), high_txt))
                        .size(11)
                        .color(p.danger),
                );
            }
            if !low_txt.is_empty() {
                p_card = p_card.push(
                    txt(format!("▼ {}: {}", tr(lang, "أسباب الانخفاض", "Low Result Meaning"), low_txt))
                        .size(11)
                        .color(p.info),
                );
            }

            detail = detail.push(
                container(p_card)
                    .padding(12)
                    .width(Length::Fill)
                    .style(theme::card_style(p)),
            );
        }

        container(detail)
            .width(Length::FillPortion(5))
            .padding(16)
            .style(theme::card_style(p))
            .into()
    } else {
        container(txt(tr(lang, "اختر تحليلاً من القائمة", "Select a test from the list")))
            .width(Length::FillPortion(5))
            .padding(20)
            .style(theme::card_style(p))
            .into()
    };

    if lang.is_rtl() {
        row![detail_panel, left_panel].spacing(16).into()
    } else {
        row![left_panel, detail_panel].spacing(16).into()
    }
}
