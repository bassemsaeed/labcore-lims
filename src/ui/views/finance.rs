use crate::i18n::tr;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::{kpi_card, txt};
use crate::ui::{LabApp, Message};
use iced::widget::{button, column, container, row, text_input, Space};
use iced::{Alignment, Element, Length};

pub fn view<'a>(app: &'a LabApp, p: Palette) -> Element<'a, Message> {
    let lang = app.lang;
    let curr = app.lab_profile.currency_symbol(lang);
    let rev = &app.revenue_summary;

    let filter_bar = container(
        row![
            txt(tr(lang, "من تاريخ:", "From:")).size(12).color(p.text_muted),
            text_input("YYYY-MM-DD", &app.finance_from)
                .on_input(Message::FinanceFromChanged)
                .padding(8)
                .width(130)
                .style(theme::clean_input(p)),
            txt(tr(lang, "إلى تاريخ:", "To:")).size(12).color(p.text_muted),
            text_input("YYYY-MM-DD", &app.finance_to)
                .on_input(Message::FinanceToChanged)
                .padding(8)
                .width(130)
                .style(theme::clean_input(p)),
            button(txt(tr(lang, "تحديث التقرير", "Refresh")).size(12))
                .padding([8, 14])
                .style(theme::primary_btn(p))
                .on_press(Message::RefreshFinance),
            Space::new().width(Length::Fill),
            button(txt(tr(lang, "تصدير تقرير الإيرادات PDF", "Export Revenue PDF")).size(12))
                .padding([8, 14])
                .style(theme::secondary_btn(p))
                .on_press(Message::PrintRevenueReport),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding(14)
    .width(Length::Fill)
    .style(theme::card_style(p));

    let kpis = row![
        kpi_card(p, tr(lang, "عدد الطلبات", "Orders"), rev.order_count.to_string(), p.accent),
        kpi_card(p, tr(lang, "صافي الفواتير", "Net Billed"), format!("{:.0} {curr}", rev.net_billed), p.text),
        kpi_card(p, tr(lang, "إجمالي التحصيل", "Collected"), format!("{:.0} {curr}", rev.total_collected), p.success),
        kpi_card(
            p,
            tr(lang, "المتبقي (آجل)", "Outstanding"),
            format!("{:.0} {curr}", rev.total_outstanding),
            if rev.total_outstanding > 0.0 { p.danger } else { p.text_muted }
        ),
    ]
    .spacing(12);

    // ---- OUTSTANDING BALANCES ----
    let mut unpaid_col = column![
        txt(tr(lang, "الطلبات ذات الرصيد المتبقي (تحصيل سريع)", "Orders with Outstanding Balances")).size(14).color(p.text),
    ]
    .spacing(6);
    let unpaid: Vec<_> = app.orders.iter().filter(|o| o.remaining_balance() > 0.5).collect();
    if unpaid.is_empty() {
        unpaid_col = unpaid_col.push(
            txt(tr(lang, "لا توجد مبالغ متبقية مستحقة.", "No outstanding balances."))
                .size(12)
                .color(p.success),
        );
    } else {
        for o in unpaid.into_iter().take(15) {
            let pt_name = if lang.is_rtl() { &o.patient_name_ar } else { &o.patient_name_en };
            unpaid_col = unpaid_col.push(
                container(
                    row![
                        txt(format!("{} — {}", o.order_number, pt_name)).size(12).color(p.text).width(Length::Fill),
                        txt(format!("{:.0} {curr}", o.remaining_balance())).size(12).color(p.danger),
                        button(txt(tr(lang, "تحصيل المتبقي", "Collect Due")).size(11))
                            .padding([5, 10])
                            .style(theme::primary_btn(p))
                            .on_press(Message::CollectRemainingBalance(o.id)),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding([8, 10])
                .style(theme::soft_panel_style(p)),
            );
        }
    }

    // ---- REFERRING DOCTORS ----
    let mut docs_col = column![
        txt(tr(lang, "الأطباء المحولون (إضافة ومتابعة)", "Referring Doctors")).size(14).color(p.text),
        row![
            text_input(tr(lang, "اسم الطبيب بالعربية", "Doctor Name (AR)"), &app.doc_name_ar)
                .on_input(Message::DocNameArChanged)
                .padding(8)
                .style(theme::clean_input(p)),
            text_input(tr(lang, "الاسم بالإنجليزية", "Doctor Name (EN)"), &app.doc_name_en)
                .on_input(Message::DocNameEnChanged)
                .padding(8)
                .style(theme::clean_input(p)),
            text_input(tr(lang, "التخصص", "Specialty"), &app.doc_specialty)
                .on_input(Message::DocSpecialtyChanged)
                .padding(8)
                .style(theme::clean_input(p)),
            text_input(tr(lang, "الموبايل", "Phone"), &app.doc_phone)
                .on_input(Message::DocPhoneChanged)
                .padding(8)
                .style(theme::clean_input(p)),
            button(txt(tr(lang, "+ إضافة", "+ Add")).size(12))
                .padding([8, 14])
                .style(theme::primary_btn(p))
                .on_press(Message::AddReferringDoctor),
        ]
        .spacing(8),
    ]
    .spacing(8);

    for d in &app.doctors {
        let rev_row = rev.by_doctor.iter().find(|r| r.doctor_id == d.id);
        let stats_txt = if let Some(r) = rev_row {
            format!("{} {} • {:.0} {curr}", r.order_count, tr(lang, "طلب", "orders"), r.total_billed)
        } else {
            format!("0 {}", tr(lang, "طلبات في الفترة", "orders in range"))
        };
        docs_col = docs_col.push(
            container(
                row![
                    column![
                        txt(d.display_name(lang)).size(13).color(p.text),
                        txt(format!("{} • {}", d.specialty, d.phone)).size(11).color(p.text_muted),
                    ]
                    .width(Length::Fill),
                    txt(stats_txt).size(12).color(p.accent),
                ]
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .style(theme::soft_panel_style(p)),
        );
    }

    column![
        filter_bar,
        kpis,
        container(unpaid_col).padding(16).width(Length::Fill).style(theme::card_style(p)),
        container(docs_col).padding(16).width(Length::Fill).style(theme::card_style(p)),
    ]
    .spacing(14)
    .into()
}
