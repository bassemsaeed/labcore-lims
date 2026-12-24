use crate::i18n::tr;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::txt;
use crate::ui::{LabApp, Message};
use iced::widget::{button, column, container, image, row, text_input, Space};
use iced::{Alignment, Color, Element, Length};

pub fn view<'a>(app: &'a LabApp, p: Palette) -> Element<'a, Message> {
    let lang = app.lang;

    let mut logo_col = column![].spacing(8).align_x(Alignment::Center);
    if let Some(ref handle) = app.logo_handle {
        logo_col = logo_col.push(image(handle.clone()).width(72).height(72));
    } else {
        logo_col = logo_col.push(
            container(txt("LAB").size(22).color(Color::WHITE))
                .padding([14, 24])
                .style(theme::pill_style(p.accent, Color::WHITE)),
        );
    }
    logo_col = logo_col
        .push(txt(app.lab_profile.display_name(lang)).size(22).color(p.text))
        .push(
            txt(if lang.is_rtl() {
                &app.lab_profile.tagline_ar
            } else {
                &app.lab_profile.tagline_en
            })
            .size(13)
            .color(p.text_muted),
        );

    let mut form = column![
        logo_col,
        Space::new().height(10),
        txt(tr(lang, "اسم المستخدم", "Username")).size(12).color(p.text_muted),
        text_input(tr(lang, "أدخل اسم المستخدم", "Enter username"), &app.login_username)
            .on_input(Message::LoginUserChanged)
            .on_submit(Message::SubmitLogin)
            .padding(10)
            .style(theme::clean_input(p)),
        txt(tr(lang, "كلمة المرور", "Password")).size(12).color(p.text_muted),
        text_input(tr(lang, "أدخل كلمة المرور", "Enter password"), &app.login_password)
            .secure(true)
            .on_input(Message::LoginPassChanged)
            .on_submit(Message::SubmitLogin)
            .padding(10)
            .style(theme::clean_input(p)),
    ]
    .spacing(8);

    if let Some(ref err) = app.login_error {
        form = form.push(
            container(txt(err).size(12).color(p.danger))
                .padding([6, 10])
                .width(Length::Fill)
                .style(theme::pill_style(p.danger_soft, p.danger)),
        );
    }

    form = form
        .push(Space::new().height(4))
        .push(
            button(
                txt(tr(lang, "تسجيل الدخول", "Sign In"))
                    .size(14)
                    .width(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center),
            )
            .width(Length::Fill)
            .padding(11)
            .style(theme::primary_btn(p))
            .on_press(Message::SubmitLogin),
        )
        .push(Space::new().height(6))
        .push(
            txt(tr(
                lang,
                "حسابات تجريبية سريعة (اضغط للتعبئة):",
                "Quick Demo Roles (click to fill):",
            ))
            .size(11)
            .color(p.text_muted),
        )
        .push(
            row![
                button(txt(tr(lang, "المدير / الدكتور", "Admin/Doctor")).size(11))
                    .padding([6, 10])
                    .style(theme::secondary_btn(p))
                    .on_press(Message::QuickFillRole("admin", "admin123")),
                button(txt(tr(lang, "فني المعمل", "Lab Tech")).size(11))
                    .padding([6, 10])
                    .style(theme::secondary_btn(p))
                    .on_press(Message::QuickFillRole("tech", "tech123")),
                button(txt(tr(lang, "الاستقبال", "Reception")).size(11))
                    .padding([6, 10])
                    .style(theme::secondary_btn(p))
                    .on_press(Message::QuickFillRole("reception", "recep123")),
            ]
            .spacing(6),
        )
        .push(Space::new().height(6))
        .push(
            row![
                button(txt(if lang.is_rtl() { "Switch to English" } else { "التحويل للعربية" }).size(12))
                    .padding([6, 12])
                    .style(theme::secondary_btn(p))
                    .on_press(Message::ToggleLanguage),
                Space::new().width(Length::Fill),
                button(
                    txt(if app.dark_mode {
                        tr(lang, "وضع فاتح", "Light Mode")
                    } else {
                        tr(lang, "وضع داكن", "Dark Mode")
                    })
                    .size(12)
                )
                .padding([6, 12])
                .style(theme::secondary_btn(p))
                .on_press(Message::ToggleDarkMode),
            ]
            .align_y(Alignment::Center),
        );

    let card = container(form)
        .width(430)
        .padding(28)
        .style(theme::card_style(p));

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(p.bg.into()),
            ..Default::default()
        })
        .into()
}
