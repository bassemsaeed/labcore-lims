use crate::domain::PaymentMethod;
use crate::i18n::tr;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::txt;
use crate::ui::{CatalogTab, LabApp, Message, Screen};
use iced::widget::{button, checkbox, column, container, row, text_input, Space};
use iced::{Alignment, Element, Length};

pub fn view<'a>(app: &'a LabApp, p: Palette) -> Element<'a, Message> {
    let lang = app.lang;
    let curr = app.lab_profile.currency_symbol(lang);

    // ---- PATIENT BANNER ----
    let patient_banner = if let Some(ref pt) = app.order_patient {
        container(
            row![
                column![
                    txt(format!(
                        "{}: {} ({})",
                        tr(lang, "المريض", "Patient"),
                        pt.display_name(lang),
                        pt.patient_code
                    ))
                    .size(14)
                    .color(p.text),
                    txt(format!(
                        "{} • {}",
                        pt.sex.label(lang),
                        pt.age_display(chrono::Local::now().date_naive(), lang)
                    ))
                    .size(12)
                    .color(p.text_muted),
                ]
                .width(Length::Fill),
                button(txt(tr(lang, "تغيير المريض", "Change Patient")).size(12))
                    .padding([6, 12])
                    .style(theme::secondary_btn(p))
                    .on_press(Message::Navigate(Screen::Patients)),
            ]
            .align_y(Alignment::Center),
        )
        .padding(12)
        .width(Length::Fill)
        .style(theme::card_style(p))
    } else {
        container(
            row![
                txt(tr(
                    lang,
                    "لم يتم اختيار مريض بعد — اختر مريضاً من قائمة المرضى أولاً.",
                    "No patient selected yet — pick a patient from the Patients directory first.",
                ))
                .size(13)
                .color(p.warning)
                .width(Length::Fill),
                button(txt(tr(lang, "اختيار مريض", "Select Patient")).size(12))
                    .padding([7, 14])
                    .style(theme::primary_btn(p))
                    .on_press(Message::Navigate(Screen::Patients)),
            ]
            .align_y(Alignment::Center),
        )
        .padding(12)
        .width(Length::Fill)
        .style(theme::pill_style(p.warning_soft, p.warning))
    };

    // ---- 3-TIER EGYPTIAN CATALOG SELECTOR ----
    let tab_btn = |tab: CatalogTab, ar: &str, en: &str| {
        button(txt(tr(lang, ar, en)).size(12))
            .padding([8, 14])
            .style(if app.order_catalog_tab == tab {
                theme::primary_btn(p)
            } else {
                theme::secondary_btn(p)
            })
            .on_press(Message::OrderCatalogTab(tab))
    };

    let tabs = row![
        tab_btn(CatalogTab::Packages, "باقات الفحص (Packages)", "Checkup Packages"),
        tab_btn(CatalogTab::Profiles, "البروفايلات الكاملة (Profiles)", "Clinical Profiles"),
        tab_btn(CatalogTab::SingleTests, "تحاليل فردية (Single Tests)", "Single Tests"),
    ]
    .spacing(8);

    let q = app.order_catalog_search.trim().to_lowercase();
    let mut list_col = column![].spacing(8);

    match app.order_catalog_tab {
        CatalogTab::Packages => {
            for pkg in &app.packages {
                if !q.is_empty()
                    && !pkg.name_en.to_lowercase().contains(&q)
                    && !pkg.name_ar.to_lowercase().contains(&q)
                    && !pkg.code.to_lowercase().contains(&q)
                {
                    continue;
                }
                let selected = app.selected_package_ids.contains(&pkg.id);
                let savings = (pkg.individual_sum_price - pkg.package_price).max(0.0);
                let items_preview = if lang.is_rtl() {
                    pkg.item_labels_ar.join(" • ")
                } else {
                    pkg.item_labels_en.join(" • ")
                };
                let card = container(
                    row![
                        column![
                            txt(if lang.is_rtl() { &pkg.name_ar } else { &pkg.name_en }).size(14).color(p.text),
                            txt(if lang.is_rtl() { &pkg.description_ar } else { &pkg.description_en })
                                .size(11)
                                .color(p.text_muted),
                            txt(items_preview).size(11).color(p.accent),
                        ]
                        .spacing(3)
                        .width(Length::Fill),
                        column![
                            txt(format!("{:.0} {curr}", pkg.package_price)).size(14).color(p.text),
                            if savings > 0.0 {
                                txt(format!(
                                    "{} {:.0} {curr}",
                                    tr(lang, "وفر", "Save"),
                                    savings
                                ))
                                .size(11)
                                .color(p.success)
                            } else {
                                txt("").size(10)
                            },
                            button(txt(if selected {
                                tr(lang, "✓ مضاف", "✓ Added")
                            } else {
                                tr(lang, "+ إضافة", "+ Add")
                            })
                            .size(12))
                            .padding([6, 12])
                            .style(if selected {
                                theme::primary_btn(p)
                            } else {
                                theme::secondary_btn(p)
                            })
                            .on_press(Message::TogglePackageSelection(pkg.id)),
                        ]
                        .spacing(4)
                        .align_x(Alignment::End),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding(12)
                .width(Length::Fill)
                .style(theme::soft_panel_style(p));
                list_col = list_col.push(card);
            }
        }
        CatalogTab::Profiles => {
            for prof in &app.profiles {
                if !q.is_empty()
                    && !prof.name_en.to_lowercase().contains(&q)
                    && !prof.name_ar.to_lowercase().contains(&q)
                    && !prof.code.to_lowercase().contains(&q)
                {
                    continue;
                }
                let selected = app.selected_profile_ids.contains(&prof.id);
                let card = container(
                    row![
                        column![
                            txt(format!(
                                "{} ({})",
                                if lang.is_rtl() { &prof.name_ar } else { &prof.name_en },
                                prof.code
                            ))
                            .size(13)
                            .color(p.text),
                            txt(format!(
                                "{} • {}",
                                if lang.is_rtl() { &prof.department_ar } else { &prof.department },
                                prof.tube_color
                            ))
                            .size(11)
                            .color(p.text_muted),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        txt(format!("{:.0} {curr}", prof.price)).size(13).color(p.text),
                        button(txt(if selected { "✓" } else { "+" }).size(12))
                            .padding([6, 12])
                            .style(if selected {
                                theme::primary_btn(p)
                            } else {
                                theme::secondary_btn(p)
                            })
                            .on_press(Message::ToggleProfileSelection(prof.id)),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([10, 12])
                .width(Length::Fill)
                .style(theme::soft_panel_style(p));
                list_col = list_col.push(card);
            }
        }
        CatalogTab::SingleTests => {
            for tp in app.all_parameters.iter().filter(|x| x.is_standalone_orderable) {
                if !q.is_empty()
                    && !tp.name_en.to_lowercase().contains(&q)
                    && !tp.name_ar.to_lowercase().contains(&q)
                    && !tp.code.to_lowercase().contains(&q)
                {
                    continue;
                }
                let selected = app.selected_param_ids.contains(&tp.id);
                let card = container(
                    row![
                        column![
                            txt(format!(
                                "{} ({})",
                                if lang.is_rtl() { &tp.name_ar } else { &tp.name_en },
                                tp.code
                            ))
                            .size(13)
                            .color(p.text),
                            txt(format!(
                                "{} {}",
                                tr(lang, "تحليل فردي • الوحدة:", "Single test • Unit:"),
                                if tp.unit.is_empty() { "—" } else { &tp.unit }
                            ))
                            .size(11)
                            .color(p.text_muted),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        txt(format!("{:.0} {curr}", tp.standalone_price)).size(13).color(p.text),
                        button(txt(if selected { "✓" } else { "+" }).size(12))
                            .padding([6, 12])
                            .style(if selected {
                                theme::primary_btn(p)
                            } else {
                                theme::secondary_btn(p)
                            })
                            .on_press(Message::ToggleParameterSelection(tp.id)),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([9, 12])
                .width(Length::Fill)
                .style(theme::soft_panel_style(p));
                list_col = list_col.push(card);
            }
        }
    }

    let catalog_panel = container(
        column![
            tabs,
            text_input(
                tr(lang, "ابحث عن باقة أو تحليل (مثال: CBC، أنيميا، فيتامين د)...", "Search packages or tests (e.g. CBC, Anemia, Vitamin D)..."),
                &app.order_catalog_search
            )
            .on_input(Message::OrderCatalogSearch)
            .padding(9)
            .style(theme::clean_input(p)),
            list_col,
        ]
        .spacing(10),
    )
    .width(Length::FillPortion(3))
    .padding(16)
    .style(theme::card_style(p));

    // ---- BILLING SUMMARY & CHECKOUT PANEL ----
    let mut subtotal = 0.0_f64;
    let mut chosen_labels: Vec<String> = Vec::new();
    for id in &app.selected_package_ids {
        if let Some(pkg) = app.packages.iter().find(|x| x.id == *id) {
            subtotal += pkg.package_price;
            chosen_labels.push(format!(
                "📦 {} ({:.0})",
                if lang.is_rtl() { &pkg.name_ar } else { &pkg.name_en },
                pkg.package_price
            ));
        }
    }
    for id in &app.selected_profile_ids {
        if let Some(prof) = app.profiles.iter().find(|x| x.id == *id) {
            subtotal += prof.price;
            chosen_labels.push(format!(
                "🧪 {} ({:.0})",
                if lang.is_rtl() { &prof.name_ar } else { &prof.name_en },
                prof.price
            ));
        }
    }
    for id in &app.selected_param_ids {
        if let Some(tp) = app.all_parameters.iter().find(|x| x.id == *id) {
            subtotal += tp.standalone_price;
            chosen_labels.push(format!(
                "• {} ({:.0})",
                if lang.is_rtl() { &tp.name_ar } else { &tp.name_en },
                tp.standalone_price
            ));
        }
    }

    let contract_pct = app
        .order_contract_id
        .and_then(|cid| app.contracts.iter().find(|c| c.id == cid))
        .map(|c| c.discount_pct)
        .unwrap_or(0.0);
    let contract_disc = (subtotal * contract_pct / 100.0).round();
    let extra_disc = app.order_extra_discount.trim().parse::<f64>().unwrap_or(0.0).max(0.0);
    let home_fee = if app.order_is_home_visit {
        app.lab_profile.default_home_visit_fee
    } else {
        0.0
    };
    let net_total = (subtotal - (contract_disc + extra_disc).min(subtotal) + home_fee).max(0.0);

    // Referring Doctor chips
    let mut doc_row = row![button(txt(tr(lang, "بدون طبيب", "Self")).size(11))
        .padding([5, 8])
        .style(if app.order_doctor_id.is_none() {
            theme::primary_btn(p)
        } else {
            theme::secondary_btn(p)
        })
        .on_press(Message::OrderSelectDoctor(None))]
    .spacing(6);
    for d in app.doctors.iter().take(4) {
        doc_row = doc_row.push(
            button(txt(d.display_name(lang)).size(11))
                .padding([5, 8])
                .style(if app.order_doctor_id == Some(d.id) {
                    theme::primary_btn(p)
                } else {
                    theme::secondary_btn(p)
                })
                .on_press(Message::OrderSelectDoctor(Some(d.id))),
        );
    }

    // Contract / Syndicate chips
    let mut contract_col = column![button(txt(tr(lang, "نقدي بدون تعاقد", "No Contract")).size(11))
        .padding([5, 8])
        .style(if app.order_contract_id.is_none() {
            theme::primary_btn(p)
        } else {
            theme::secondary_btn(p)
        })
        .on_press(Message::OrderSelectContract(None))]
    .spacing(5);
    for c in &app.contracts {
        let lbl = format!(
            "{} (-{:.0}%)",
            if lang.is_rtl() { &c.name_ar } else { &c.name_en },
            c.discount_pct
        );
        contract_col = contract_col.push(
            button(txt(lbl).size(11))
                .width(Length::Fill)
                .padding([5, 8])
                .style(if app.order_contract_id == Some(c.id) {
                    theme::primary_btn(p)
                } else {
                    theme::secondary_btn(p)
                })
                .on_press(Message::OrderSelectContract(Some(c.id))),
        );
    }

    let mut method_row = row![].spacing(5);
    for m in PaymentMethod::ALL {
        method_row = method_row.push(
            button(txt(m.label(lang)).size(10))
                .padding([5, 7])
                .style(if app.order_payment_method == m {
                    theme::primary_btn(p)
                } else {
                    theme::secondary_btn(p)
                })
                .on_press(Message::OrderPaymentMethodChanged(m)),
        );
    }

    let mut chosen_col = column![].spacing(4);
    if chosen_labels.is_empty() {
        chosen_col = chosen_col.push(
            txt(tr(lang, "لم يتم اختيار تحاليل بعد.", "No items selected yet."))
                .size(12)
                .color(p.text_muted),
        );
    } else {
        for lbl in chosen_labels {
            chosen_col = chosen_col.push(txt(lbl).size(12).color(p.text));
        }
    }

    let checkout_panel = container(
        column![
            txt(tr(lang, "ملخص الطلب والفاتورة", "Order & Billing Summary")).size(15).color(p.text),
            chosen_col,
            Space::new().height(4),
            txt(tr(lang, "الطبيب المحول", "Referring Doctor")).size(12).color(p.text_muted),
            doc_row,
            txt(tr(lang, "التعاقدات والنقابات", "Contract / Syndicate Discount")).size(12).color(p.text_muted),
            contract_col,
            checkbox(app.order_is_home_visit)
                .label(format!(
                    "{} (+{:.0} {curr})",
                    tr(lang, "سحب عينة منزلي", "Home Visit Phlebotomy"),
                    app.lab_profile.default_home_visit_fee
                ))
                .on_toggle(Message::OrderToggleHomeVisit),
            row![
                column![
                    txt(tr(lang, "خصم إضافي", "Extra Discount")).size(11).color(p.text_muted),
                    text_input("0", &app.order_extra_discount)
                        .on_input(Message::OrderExtraDiscountChanged)
                        .padding(8)
                        .style(theme::clean_input(p)),
                ]
                .spacing(3)
                .width(Length::Fill),
                column![
                    txt(tr(lang, "المبلغ المدفوع الآن", "Paid Now")).size(11).color(p.text_muted),
                    text_input(&format!("{net_total:.0}"), &app.order_initial_payment)
                        .on_input(Message::OrderInitialPaymentChanged)
                        .padding(8)
                        .style(theme::clean_input(p)),
                ]
                .spacing(3)
                .width(Length::Fill),
            ]
            .spacing(8),
            txt(tr(lang, "طريقة الدفع", "Payment Method")).size(11).color(p.text_muted),
            method_row,
            container(
                column![
                    txt(format!("{}: {:.0} {curr}", tr(lang, "الإجمالي الفرعي", "Subtotal"), subtotal)).size(12).color(p.text_muted),
                    txt(format!("{}: -{:.0} {curr}", tr(lang, "إجمالي الخصم", "Total Discount"), contract_disc + extra_disc)).size(12).color(p.success),
                    txt(format!("{}: {:.0} {curr}", tr(lang, "الصافي المطلوب", "Net Total"), net_total)).size(16).color(p.accent),
                ]
                .spacing(4)
            )
            .padding(10)
            .width(Length::Fill)
            .style(theme::soft_panel_style(p)),
            row![
                button(txt(tr(lang, "تأكيد الطلب", "Create Order")).size(13))
                    .width(Length::Fill)
                    .padding(10)
                    .style(theme::primary_btn(p))
                    .on_press(Message::SubmitNewOrder(false)),
                button(txt(tr(lang, "تأكيد + طباعة إيصال", "Create + Print Slip")).size(12))
                    .width(Length::Fill)
                    .padding(10)
                    .style(theme::secondary_btn(p))
                    .on_press(Message::SubmitNewOrder(true)),
            ]
            .spacing(8),
        ]
        .spacing(8),
    )
    .width(Length::FillPortion(2))
    .padding(16)
    .style(theme::card_style(p));

    let split = if lang.is_rtl() {
        row![checkout_panel, catalog_panel].spacing(16)
    } else {
        row![catalog_panel, checkout_panel].spacing(16)
    };

    column![patient_banner, split].spacing(14).into()
}
