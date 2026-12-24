use crate::domain::Sex;
use crate::i18n::tr;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::{status_badge, txt};
use crate::ui::{LabApp, Message};
use chrono::Local;
use iced::widget::{button, checkbox, column, container, row, text_input, Space};
use iced::{Alignment, Element, Length};

pub fn view<'a>(app: &'a LabApp, p: Palette) -> Element<'a, Message> {
    let lang = app.lang;
    let today = Local::now().date_naive();

    // ---- LEFT/START: REGISTER NEW PATIENT FORM ----
    let sex_row = row![
        button(txt(Sex::Male.label(lang)).size(12))
            .padding([7, 14])
            .style(if app.pt_sex == Sex::Male {
                theme::primary_btn(p)
            } else {
                theme::secondary_btn(p)
            })
            .on_press(Message::PatientFormSex(Sex::Male)),
        button(txt(Sex::Female.label(lang)).size(12))
            .padding([7, 14])
            .style(if app.pt_sex == Sex::Female {
                theme::primary_btn(p)
            } else {
                theme::secondary_btn(p)
            })
            .on_press(Message::PatientFormSex(Sex::Female)),
    ]
    .spacing(8);

    let mut form = column![
        txt(tr(lang, "تسجيل مريض جديد", "Register New Patient")).size(16).color(p.text),
        txt(tr(lang, "الاسم بالعربية *", "Full Name (Arabic) *")).size(12).color(p.text_muted),
        text_input(tr(lang, "مثال: محمد أحمد علي", "e.g. محمد أحمد علي"), &app.pt_name_ar)
            .on_input(Message::PatientFormNameAr)
            .padding(9)
            .style(theme::clean_input(p)),
        txt(tr(lang, "الاسم بالإنجليزية (للتقارير)", "Full Name (English)")).size(12).color(p.text_muted),
        text_input("e.g. Mohamed Ahmed Ali", &app.pt_name_en)
            .on_input(Message::PatientFormNameEn)
            .padding(9)
            .style(theme::clean_input(p)),
        txt(tr(lang, "النوع", "Sex")).size(12).color(p.text_muted),
        sex_row,
        row![
            column![
                txt(tr(lang, "السن (بالسنوات)", "Age (Years)")).size(12).color(p.text_muted),
                text_input("30", &app.pt_age_years)
                    .on_input(Message::PatientFormAgeYears)
                    .padding(9)
                    .style(theme::clean_input(p)),
            ]
            .spacing(4)
            .width(Length::FillPortion(1)),
            column![
                txt(tr(lang, "تاريخ الميلاد (YYYY-MM-DD)", "Date of Birth")).size(12).color(p.text_muted),
                text_input("1995-01-01", &app.pt_dob)
                    .on_input(Message::PatientFormDob)
                    .padding(9)
                    .style(theme::clean_input(p)),
            ]
            .spacing(4)
            .width(Length::FillPortion(2)),
        ]
        .spacing(8),
    ]
    .spacing(7);

    if app.pt_sex == Sex::Female {
        form = form.push(
            checkbox(app.pt_pregnant)
                .label(tr(lang, "سيدة حامل (تطبيق معدلات الحمل)", "Pregnant (apply pregnancy ranges)"))
                .on_toggle(Message::PatientFormPregnant),
        );
    }

    form = form
        .push(txt(tr(lang, "رقم الموبايل / واتساب", "Phone / WhatsApp")).size(12).color(p.text_muted))
        .push(
            text_input("010xxxxxxxx", &app.pt_phone)
                .on_input(Message::PatientFormPhone)
                .padding(9)
                .style(theme::clean_input(p)),
        )
        .push(txt(tr(lang, "الرقم القومي (اختياري)", "National ID (Optional)")).size(12).color(p.text_muted))
        .push(
            text_input("14 digits", &app.pt_national_id)
                .on_input(Message::PatientFormNationalId)
                .padding(9)
                .style(theme::clean_input(p)),
        )
        .push(txt(tr(lang, "ملاحظات طبية (أدوية / أمراض مزمنة)", "Clinical Notes")).size(12).color(p.text_muted))
        .push(
            text_input(tr(lang, "مثال: مريض سكر / يأخذ ماريفان", "e.g. Diabetic, on Warfarin"), &app.pt_notes)
                .on_input(Message::PatientFormNotes)
                .padding(9)
                .style(theme::clean_input(p)),
        )
        .push(Space::new().height(4))
        .push(
            button(
                txt(tr(lang, "حفظ بيانات المريض", "Save Patient"))
                    .size(13)
                    .width(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center),
            )
            .width(Length::Fill)
            .padding(10)
            .style(theme::primary_btn(p))
            .on_press(Message::SavePatient),
        );

    let form_card = container(form)
        .width(Length::FillPortion(2))
        .padding(16)
        .style(theme::card_style(p));

    // ---- RIGHT/END: PATIENT DIRECTORY & VISIT HISTORY ----
    let mut dir_col = column![
        row![
            txt(tr(lang, "دليل المرضى", "Patient Directory")).size(16).color(p.text),
            Space::new().width(Length::Fill),
            txt(format!("{} {}", app.patients.len(), tr(lang, "مريض", "patients"))).size(12).color(p.text_muted),
        ]
        .align_y(Alignment::Center),
        text_input(
            tr(lang, "بحث بالاسم، الموبايل، الكود، أو الرقم القومي...", "Search by name, phone, code, or ID..."),
            &app.patient_search
        )
        .on_input(Message::PatientSearchChanged)
        .padding(10)
        .style(theme::clean_input(p)),
    ]
    .spacing(10);

    for pt in &app.patients {
        let age_str = pt.age_display(today, lang);
        let row_item = container(
            row![
                column![
                    txt(format!("{}  ({})", pt.display_name(lang), pt.patient_code)).size(13).color(p.text),
                    txt(format!(
                        "{} • {} • {}",
                        pt.sex.label(lang),
                        age_str,
                        if pt.phone.is_empty() { "—" } else { &pt.phone }
                    ))
                    .size(11)
                    .color(p.text_muted),
                ]
                .spacing(3)
                .width(Length::Fill),
                button(txt(tr(lang, "السجل", "History")).size(11))
                    .padding([6, 10])
                    .style(theme::secondary_btn(p))
                    .on_press(Message::SelectPatientHistory(pt.id)),
                button(txt(tr(lang, "+ طلب تحليل", "+ New Order")).size(11))
                    .padding([6, 12])
                    .style(theme::primary_btn(p))
                    .on_press(Message::StartOrderForPatient(pt.id)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([10, 12])
        .width(Length::Fill)
        .style(theme::soft_panel_style(p));
        dir_col = dir_col.push(row_item);
    }

    if let Some(_pid) = app.selected_patient_id {
        let mut hist = column![
            Space::new().height(8),
            txt(tr(lang, "زيارات وتحاليل المريض المختار", "Selected Patient Visit History")).size(14).color(p.accent),
        ]
        .spacing(6);
        if app.selected_patient_orders.is_empty() {
            hist = hist.push(txt(tr(lang, "لا توجد زيارات سابقة.", "No prior orders.")).size(12).color(p.text_muted));
        } else {
            for o in &app.selected_patient_orders {
                hist = hist.push(
                    container(
                        row![
                            txt(format!("{} ({})", o.order_number, o.created_at)).size(12).color(p.text).width(Length::Fill),
                            status_badge(p, o.status, lang),
                            button(txt(tr(lang, "النتائج", "Results")).size(11))
                                .padding([5, 10])
                                .style(theme::secondary_btn(p))
                                .on_press(Message::OpenOrderResults(o.id)),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 10])
                    .style(theme::soft_panel_style(p)),
                );
            }
        }
        dir_col = dir_col.push(hist);
    }

    let dir_card = container(dir_col)
        .width(Length::FillPortion(3))
        .padding(16)
        .style(theme::card_style(p));

    if lang.is_rtl() {
        row![dir_card, form_card].spacing(16).into()
    } else {
        row![form_card, dir_card].spacing(16).into()
    }
}
