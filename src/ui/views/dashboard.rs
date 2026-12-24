use crate::i18n::tr;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::{kpi_card, status_badge, txt};
use crate::ui::{LabApp, Message, Screen};
use iced::widget::{button, column, container, row, Space};
use iced::{Alignment, Element, Length};

pub fn view<'a>(app: &'a LabApp, p: Palette) -> Element<'a, Message> {
    let lang = app.lang;
    let curr = app.lab_profile.currency_symbol(lang);
    let s = &app.stats;

    let kpi_row_1 = row![
        kpi_card(p, tr(lang, "طلبات اليوم", "Today's Orders"), s.today_orders.to_string(), p.accent),
        kpi_card(p, tr(lang, "بانتظار السحب / العمل", "Pending Samples"), s.pending_samples.to_string(), p.info),
        kpi_card(p, tr(lang, "قيد إدخال النتائج", "In Progress"), s.in_progress.to_string(), p.warning),
        kpi_card(p, tr(lang, "بانتظار اعتماد الطبيب", "Pending Doctor Review"), s.pending_review.to_string(), p.accent),
    ]
    .spacing(12);

    let kpi_row_2 = row![
        kpi_card(
            p,
            tr(lang, "تنبيهات قيم حرجة", "Critical Alerts"),
            s.critical_alerts.to_string(),
            if s.critical_alerts > 0 { p.danger } else { p.success }
        ),
        kpi_card(
            p,
            tr(lang, "فواتير اليوم", "Today Billed"),
            format!("{:.0} {curr}", s.today_revenue_billed),
            p.text
        ),
        kpi_card(
            p,
            tr(lang, "تحصيل اليوم", "Today Collected"),
            format!("{:.0} {curr}", s.today_collected),
            p.success
        ),
        kpi_card(
            p,
            tr(lang, "إجمالي المتبقي (آجل)", "Total Outstanding"),
            format!("{:.0} {curr}", s.total_outstanding),
            if s.total_outstanding > 0.0 { p.danger } else { p.text_muted }
        ),
    ]
    .spacing(12);

    let quick_actions = row![
        button(txt(tr(lang, "+ تسجيل مريض جديد", "+ Register Patient")).size(13))
            .padding([10, 16])
            .style(theme::primary_btn(p))
            .on_press(Message::Navigate(Screen::Patients)),
        button(txt(tr(lang, "+ طلب باقة / تحليل", "+ New Order / Package")).size(13))
            .padding([10, 16])
            .style(theme::secondary_btn(p))
            .on_press(Message::Navigate(Screen::NewOrder)),
        button(txt(tr(lang, "قائمة العمل والنتائج", "Open Worklist")).size(13))
            .padding([10, 16])
            .style(theme::secondary_btn(p))
            .on_press(Message::Navigate(Screen::Worklist)),
        button(txt(tr(lang, "دليل التحاليل الطبية", "Test Encyclopedia")).size(13))
            .padding([10, 16])
            .style(theme::secondary_btn(p))
            .on_press(Message::Navigate(Screen::Encyclopedia)),
    ]
    .spacing(10);

    let mut recent_list = column![
        txt(tr(lang, "أحدث الطلبات والعينات", "Recent Lab Orders")).size(15).color(p.text),
        Space::new().height(4),
    ]
    .spacing(8);

    if app.orders.is_empty() {
        recent_list = recent_list.push(
            txt(tr(
                lang,
                "لا توجد طلبات مسجلة بعد. ابدأ بتسجيل مريض جديد أو إنشاء طلب تحليل.",
                "No lab orders yet. Start by registering a patient or creating a new order.",
            ))
            .size(13)
            .color(p.text_muted),
        );
    } else {
        for o in app.orders.iter().take(12) {
            let pt_name = if lang.is_rtl() { &o.patient_name_ar } else { &o.patient_name_en };
            let row_card = container(
                row![
                    column![
                        txt(format!("{} — {}", o.order_number, pt_name)).size(13).color(p.text),
                        txt(format!(
                            "{} | {}/{} {}",
                            o.created_at,
                            o.filled_count,
                            o.result_count,
                            tr(lang, "نتائج مكتملة", "results filled")
                        ))
                        .size(11)
                        .color(p.text_muted),
                    ]
                    .spacing(3)
                    .width(Length::Fill),
                    status_badge(p, o.status, lang),
                    txt(format!("{:.0} {curr}", o.total_amount)).size(12).color(p.text),
                    button(txt(tr(lang, "فتح النتائج", "Open")).size(12))
                        .padding([6, 12])
                        .style(theme::primary_btn(p))
                        .on_press(Message::OpenOrderResults(o.id)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding([10, 14])
            .width(Length::Fill)
            .style(theme::soft_panel_style(p));
            recent_list = recent_list.push(row_card);
        }
    }

    column![
        kpi_row_1,
        kpi_row_2,
        quick_actions,
        container(recent_list).padding(16).width(Length::Fill).style(theme::card_style(p)),
    ]
    .spacing(14)
    .into()
}
