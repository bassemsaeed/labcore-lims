use crate::domain::Role;
use crate::i18n::tr;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::txt;
use crate::ui::{LabApp, Message};
use iced::widget::{button, column, container, row, text_input, Space};
use iced::{Alignment, Element, Length};

pub fn view<'a>(app: &'a LabApp, p: Palette) -> Element<'a, Message> {
    let lang = app.lang;
    let curr = app.lab_profile.currency_symbol(lang);

    // ---- 1. DATABASE BACKUP ----
    let backup_card = container(
        row![
            column![
                txt(tr(lang, "النسخ الاحتياطي لقاعدة البيانات (SQLite)", "Database Online Backup")).size(15).color(p.text),
                txt(tr(
                    lang,
                    "أخذ نسخة احتياطية آمنة وفورية من جميع بيانات المرضى والنتائج والحسابات داخل مجلد backups.",
                    "Creates a safe, live snapshot of all patients, results, and billing in the local backups folder.",
                ))
                .size(12)
                .color(p.text_muted),
            ]
            .width(Length::Fill),
            button(txt(tr(lang, "أخذ نسخة احتياطية الآن", "Create Backup Now")).size(13))
                .padding([9, 16])
                .style(theme::primary_btn(p))
                .on_press(Message::AdminBackupDatabase),
        ]
        .align_y(Alignment::Center),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_style(p));

    // ---- 2. USERS & ROLES MANAGEMENT ----
    let role_btn = |r: Role| {
        button(txt(r.label(lang)).size(11))
            .padding([6, 10])
            .style(if app.new_user_role == r {
                theme::primary_btn(p)
            } else {
                theme::secondary_btn(p)
            })
            .on_press(Message::AdminNewUserRole(r))
    };

    let mut users_col = column![
        txt(tr(lang, "إدارة المستخدمين والصلاحيات", "Users & Role Permissions")).size(15).color(p.text),
        row![
            text_input(tr(lang, "اسم المستخدم", "Username"), &app.new_user_username)
                .on_input(Message::AdminNewUserUsername)
                .padding(8)
                .style(theme::clean_input(p)),
            text_input(tr(lang, "كلمة المرور", "Password"), &app.new_user_password)
                .secure(true)
                .on_input(Message::AdminNewUserPassword)
                .padding(8)
                .style(theme::clean_input(p)),
            text_input(tr(lang, "الاسم بالعربية", "Full Name (AR)"), &app.new_user_name_ar)
                .on_input(Message::AdminNewUserNameAr)
                .padding(8)
                .style(theme::clean_input(p)),
            text_input(tr(lang, "الاسم بالإنجليزية", "Full Name (EN)"), &app.new_user_name_en)
                .on_input(Message::AdminNewUserNameEn)
                .padding(8)
                .style(theme::clean_input(p)),
        ]
        .spacing(8),
        row![
            role_btn(Role::Receptionist),
            role_btn(Role::LabTechnician),
            role_btn(Role::AdminDoctor),
            Space::new().width(Length::Fill),
            button(txt(tr(lang, "+ إنشاء مستخدم", "+ Create User")).size(12))
                .padding([8, 16])
                .style(theme::primary_btn(p))
                .on_press(Message::AdminCreateUser),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(8);

    for u in &app.users {
        users_col = users_col.push(
            container(
                row![
                    txt(format!("@{} — {}", u.username, u.display_name(lang))).size(12).color(p.text).width(Length::Fill),
                    txt(u.role.label(lang)).size(11).color(p.accent),
                    button(txt(if u.is_active {
                        tr(lang, "نشط (إيقاف)", "Active (Disable)")
                    } else {
                        tr(lang, "معطل (تفعيل)", "Disabled (Enable)")
                    })
                    .size(11))
                    .padding([5, 10])
                    .style(if u.is_active { theme::secondary_btn(p) } else { theme::danger_btn(p) })
                    .on_press(Message::AdminToggleUserActive(u.id, !u.is_active)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .style(theme::soft_panel_style(p)),
        );
    }

    // ---- 3. PACKAGE & PROFILE PRICE EDITOR ----
    let mut pkg_prices = column![
        txt(tr(lang, "أسعار باقات التحاليل (EGP)", "Checkup Package Pricing")).size(14).color(p.accent),
    ]
    .spacing(6);
    for pkg in &app.packages {
        let val = app
            .admin_package_prices
            .get(&pkg.id)
            .cloned()
            .unwrap_or_else(|| format!("{:.0}", pkg.package_price));
        let pid = pkg.id;
        pkg_prices = pkg_prices.push(
            row![
                txt(if lang.is_rtl() { &pkg.name_ar } else { &pkg.name_en }).size(12).color(p.text).width(Length::Fill),
                text_input("0", &val)
                    .on_input(move |v| Message::AdminPackagePriceInput(pid, v))
                    .padding(6)
                    .width(90)
                    .style(theme::clean_input(p)),
                txt(curr).size(11).color(p.text_muted),
                button(txt(tr(lang, "حفظ", "Save")).size(11))
                    .padding([6, 10])
                    .style(theme::primary_btn(p))
                    .on_press(Message::AdminSavePackagePrice(pid)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }

    let mut prof_prices = column![
        txt(tr(lang, "أسعار البروفايلات الطبية (EGP)", "Clinical Profile Pricing")).size(14).color(p.accent),
    ]
    .spacing(6);
    for prof in &app.profiles {
        let val = app
            .admin_profile_prices
            .get(&prof.id)
            .cloned()
            .unwrap_or_else(|| format!("{:.0}", prof.price));
        let pid = prof.id;
        prof_prices = prof_prices.push(
            row![
                txt(format!(
                    "{} ({})",
                    if lang.is_rtl() { &prof.name_ar } else { &prof.name_en },
                    prof.code
                ))
                .size(12)
                .color(p.text)
                .width(Length::Fill),
                text_input("0", &val)
                    .on_input(move |v| Message::AdminProfilePriceInput(pid, v))
                    .padding(6)
                    .width(90)
                    .style(theme::clean_input(p)),
                txt(curr).size(11).color(p.text_muted),
                button(txt(tr(lang, "حفظ", "Save")).size(11))
                    .padding([6, 10])
                    .style(theme::primary_btn(p))
                    .on_press(Message::AdminSaveProfilePrice(pid)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }

    // ---- 4. RECENT AUDIT LOG ----
    let mut audit_col = column![
        txt(tr(lang, "سجل العمليات والمراجعة (Audit Log)", "Recent Audit Log")).size(14).color(p.text),
    ]
    .spacing(4);
    for log in app.audit_logs.iter().take(20) {
        audit_col = audit_col.push(
            txt(format!(
                "[{}] @{} — {} ({} #{}) {}",
                log.created_at, log.user_name, log.action, log.entity_type, log.entity_id, log.details
            ))
            .size(11)
            .color(p.text_muted),
        );
    }

    column![
        backup_card,
        container(users_col).padding(16).width(Length::Fill).style(theme::card_style(p)),
        row![
            container(pkg_prices).padding(16).width(Length::Fill).style(theme::card_style(p)),
            container(prof_prices).padding(16).width(Length::Fill).style(theme::card_style(p)),
        ]
        .spacing(16),
        container(audit_col).padding(16).width(Length::Fill).style(theme::card_style(p)),
    ]
    .spacing(14)
    .into()
}
