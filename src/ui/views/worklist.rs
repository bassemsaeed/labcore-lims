use crate::domain::{OrderStatus, Role};
use crate::i18n::tr;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::{flag_badge, status_badge, txt};
use crate::ui::{LabApp, Message, Screen};
use iced::widget::{button, column, container, row, text_input, Space};
use iced::{Alignment, Element, Length};

pub fn view_worklist<'a>(app: &'a LabApp, p: Palette) -> Element<'a, Message> {
    let lang = app.lang;
    let curr = app.lab_profile.currency_symbol(lang);

    let filter_chip = |st: Option<OrderStatus>, ar: &str, en: &str| {
        button(txt(tr(lang, ar, en)).size(12))
            .padding([6, 12])
            .style(if app.worklist_status_filter == st {
                theme::primary_btn(p)
            } else {
                theme::secondary_btn(p)
            })
            .on_press(Message::WorklistStatusFilter(st))
    };

    let filters = row![
        filter_chip(None, "الكل", "All"),
        filter_chip(Some(OrderStatus::Registered), "مسجل", "Registered"),
        filter_chip(Some(OrderStatus::InProgress), "قيد العمل", "In Progress"),
        filter_chip(Some(OrderStatus::PendingReview), "بانتظار الاعتماد", "Needs Review"),
        filter_chip(Some(OrderStatus::Approved), "معتمد", "Approved"),
    ]
    .spacing(8);

    let search = text_input(
        tr(lang, "بحث برقم الطلب، اسم المريض، أو الموبايل...", "Search by order #, patient name, or phone..."),
        &app.worklist_search,
    )
    .on_input(Message::WorklistSearchChanged)
    .padding(10)
    .style(theme::clean_input(p));

    let mut list = column![].spacing(8);
    if app.orders.is_empty() {
        list = list.push(
            txt(tr(lang, "لا توجد طلبات مطابقة للبحث.", "No matching orders found."))
                .size(13)
                .color(p.text_muted),
        );
    } else {
        for o in &app.orders {
            let pt_name = if lang.is_rtl() { &o.patient_name_ar } else { &o.patient_name_en };
            let rem = o.remaining_balance();
            let card = container(
                row![
                    column![
                        row![
                            txt(&o.order_number).size(13).color(p.accent),
                            txt("•").size(12).color(p.text_muted),
                            txt(pt_name).size(14).color(p.text),
                            if o.has_critical {
                                container(txt(tr(lang, "قيمة حرجة!", "CRITICAL!")).size(10).color(iced::Color::WHITE))
                                    .padding([2, 7])
                                    .style(theme::pill_style(p.danger, iced::Color::WHITE))
                            } else {
                                container(Space::new().width(0))
                            }
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                        txt(format!(
                            "{} | {}/{} {} | {}: {:.0} {curr}",
                            o.created_at,
                            o.filled_count,
                            o.result_count,
                            tr(lang, "نتائج", "results"),
                            tr(lang, "المتبقي", "Due"),
                            rem
                        ))
                        .size(11)
                        .color(p.text_muted),
                    ]
                    .spacing(3)
                    .width(Length::Fill),
                    status_badge(p, o.status, lang),
                    button(txt(tr(lang, "إيصال", "Slip")).size(11))
                        .padding([6, 10])
                        .style(theme::secondary_btn(p))
                        .on_press(Message::PrintIntakeSlip(o.id)),
                    button(txt(tr(lang, "إدخال / عرض النتائج", "Results")).size(12))
                        .padding([7, 14])
                        .style(theme::primary_btn(p))
                        .on_press(Message::OpenOrderResults(o.id)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding(12)
            .width(Length::Fill)
            .style(theme::soft_panel_style(p));
            list = list.push(card);
        }
    }

    container(column![filters, search, list].spacing(12))
        .padding(16)
        .width(Length::Fill)
        .style(theme::card_style(p))
        .into()
}

pub fn view_result_entry<'a>(app: &'a LabApp, p: Palette) -> Element<'a, Message> {
    let lang = app.lang;
    let role = app.current_user.as_ref().map(|u| u.role).unwrap_or(Role::Receptionist);

    let Some(ref order) = app.active_order else {
        return container(txt("No active order selected")).padding(20).into();
    };

    let pt_name = if lang.is_rtl() {
        &order.patient_name_ar
    } else {
        &order.patient_name_en
    };
    let can_edit = role.can_enter_results() && order.status != OrderStatus::Approved;

    // ---- HEADER CARD ----
    let header_card = container(
        row![
            button(txt(tr(lang, "← رجوع للقائمة", "← Back")).size(12))
                .padding([7, 12])
                .style(theme::secondary_btn(p))
                .on_press(Message::Navigate(Screen::Worklist)),
            column![
                txt(format!("{} — {} ({})", order.order_number, pt_name, order.patient_code))
                    .size(15)
                    .color(p.text),
                txt(format!(
                    "{} • DOB: {} • {}",
                    order.patient_sex.label(lang),
                    order.patient_dob,
                    order.created_at
                ))
                .size(11)
                .color(p.text_muted),
            ]
            .spacing(2)
            .width(Length::Fill),
            status_badge(p, order.status, lang),
            button(txt(tr(lang, "معاينة / فتح PDF", "Open PDF")).size(12))
                .padding([7, 12])
                .style(theme::secondary_btn(p))
                .on_press(Message::PrintOrderReport(false)),
            button(txt(tr(lang, "طباعة التقرير", "Print Report")).size(12))
                .padding([7, 14])
                .style(theme::primary_btn(p))
                .on_press(Message::PrintOrderReport(true)),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding(14)
    .width(Length::Fill)
    .style(theme::card_style(p));

    // ---- CLINICAL SANITY WARNINGS (from Auto-Calc Engine) ----
    let mut main_col = column![header_card].spacing(12);
    if !app.active_warnings.is_empty() {
        let mut w_col = column![].spacing(4);
        for w in &app.active_warnings {
            w_col = w_col.push(txt(format!("⚠ {}", w.message(lang))).size(12).color(p.warning));
        }
        main_col = main_col.push(
            container(w_col)
                .padding(12)
                .width(Length::Fill)
                .style(theme::pill_style(p.warning_soft, p.warning)),
        );
    }

    // ---- GROUPED RESULT INPUT ROWS ----
    let mut results_col = column![].spacing(8);
    let mut last_profile_id = -1i64;

    for (idx, r) in app.active_results.iter().enumerate() {
        if r.profile_id != last_profile_id {
            last_profile_id = r.profile_id;
            let prof_title = if lang.is_rtl() {
                format!("{} — {}", r.department_ar, r.profile_name_ar)
            } else {
                format!("{} — {}", r.department, r.profile_name_en)
            };
            results_col = results_col.push(
                container(
                    row![
                        txt(prof_title).size(13).color(p.accent).width(Length::Fill),
                        button(txt(tr(lang, "؟ دليل التحليل", "? Test Guide")).size(11))
                            .padding([4, 10])
                            .style(theme::secondary_btn(p))
                            .on_press(Message::JumpToEncyclopedia(r.profile_id)),
                    ]
                    .align_y(Alignment::Center),
                )
                .padding([8, 12])
                .width(Length::Fill)
                .style(theme::pill_style(p.accent_soft, p.accent)),
            );
        }

        let param_label = if lang.is_rtl() {
            format!("{} ({})", r.parameter_name_ar, r.parameter_code)
        } else {
            format!("{} ({})", r.parameter_name_en, r.parameter_code)
        };

        let auto_badge: Element<'_, Message> = if r.is_auto_calculated {
            container(txt(tr(lang, "⚡ تلقائي", "⚡ Auto")).size(10).color(p.info))
                .padding([2, 6])
                .style(theme::pill_style(p.info_soft, p.info))
                .into()
        } else if r.is_manual_override && r.formula_key.is_some() {
            button(txt(tr(lang, "↺ إعادة حساب", "↺ Auto")).size(10))
                .padding([2, 6])
                .style(theme::secondary_btn(p))
                .on_press(Message::ResultResetAuto(idx))
                .into()
        } else {
            Space::new().width(0).into()
        };

        let input_widget: Element<'_, Message> = if can_edit {
            text_input(tr(lang, "النتيجة...", "Value..."), &r.raw_value)
                .on_input(move |v| Message::ResultValueChanged(idx, v))
                .padding(7)
                .width(120)
                .style(theme::clean_input(p))
                .into()
        } else {
            txt(if r.raw_value.is_empty() { "—" } else { &r.raw_value })
                .size(13)
                .color(p.text)
                .width(120)
                .into()
        };

        let row_box = container(
            row![
                column![
                    txt(param_label).size(13).color(p.text),
                    row![
                        auto_badge,
                        if let Some(ref prev) = r.previous_value {
                            txt(format!("{}: {}", tr(lang, "السابق", "Prev"), prev))
                                .size(10)
                                .color(p.text_muted)
                        } else {
                            txt("").size(10)
                        }
                    ]
                    .spacing(6),
                ]
                .width(Length::FillPortion(3)),
                input_widget,
                txt(&r.unit).size(11).color(p.text_muted).width(75),
                flag_badge(p, r.flag),
                txt(&r.matched_range_text)
                    .size(11)
                    .color(p.text_muted)
                    .width(Length::FillPortion(2)),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .width(Length::Fill)
        .style(theme::soft_panel_style(p));

        results_col = results_col.push(row_box);
    }

    // ---- COMMENT & WORKFLOW SIGN-OFF BAR ----
    let mut actions = row![].spacing(10);
    if can_edit {
        actions = actions
            .push(
                button(txt(tr(lang, "حفظ النتائج", "Save Results")).size(13))
                    .padding([9, 16])
                    .style(theme::primary_btn(p))
                    .on_press(Message::SaveOrderResults),
            )
            .push(
                button(txt(tr(lang, "إرسال لاعتماد الطبيب", "Submit for Doctor Review")).size(13))
                    .padding([9, 16])
                    .style(theme::secondary_btn(p))
                    .on_press(Message::SetOrderStatus(OrderStatus::PendingReview)),
            );
    }
    if role.can_approve_reports() {
        if order.status != OrderStatus::Approved {
            actions = actions.push(
                button(txt(tr(lang, "✓ اعتماد وتوقيع التقرير", "✓ Approve & Sign Off")).size(13))
                    .padding([9, 18])
                    .style(theme::primary_btn(p))
                    .on_press(Message::SetOrderStatus(OrderStatus::Approved)),
            );
        } else {
            actions = actions.push(
                button(txt(tr(lang, "فتح للتعديل (إصدار معدل)", "Unlock for Amendment")).size(12))
                    .padding([8, 14])
                    .style(theme::danger_btn(p))
                    .on_press(Message::SetOrderStatus(OrderStatus::Amended)),
            );
        }
    }

    let comment_section = column![
        txt(tr(lang, "ملاحظات طبية / تعليق المعمل على التقرير", "Clinical Comment (printed on report)"))
            .size(12)
            .color(p.text_muted),
        text_input(
            tr(lang, "أضف ملاحظة إكلينيكية...", "Add clinical correlation note..."),
            &app.active_comment
        )
        .on_input(Message::ResultCommentChanged)
        .padding(9)
        .style(theme::clean_input(p)),
        Space::new().height(4),
        actions,
    ]
    .spacing(8);

    main_col = main_col
        .push(
            container(results_col)
                .padding(14)
                .width(Length::Fill)
                .style(theme::card_style(p)),
        )
        .push(
            container(comment_section)
                .padding(14)
                .width(Length::Fill)
                .style(theme::card_style(p)),
        );

    main_col.into()
}
