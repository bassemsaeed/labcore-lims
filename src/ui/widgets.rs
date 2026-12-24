use crate::domain::{Language, OrderStatus, ResultFlag};
use crate::ui::theme::{self, Palette};
use iced::widget::{column, container, row, text, Text};
use iced::{Alignment, Color, Element, Length};

/// Creates an Iced Text widget with `Shaping::Advanced` so Arabic ligatures,
/// diacritics, and mixed Arabic/English runs always render accurately via cosmic-text.
pub fn txt<'a>(s: impl Into<String>) -> Text<'a> {
    text(s.into()).shaping(text::Shaping::Advanced)
}

/// Renders a clean KPI summary card.
pub fn kpi_card<'a, M: 'a>(
    p: Palette,
    label: &str,
    value: String,
    accent_color: Color,
) -> Element<'a, M> {
    container(
        column![
            txt(label).size(12).color(p.text_muted),
            txt(value).size(22).color(accent_color),
        ]
        .spacing(6),
    )
    .padding(14)
    .width(Length::Fill)
    .style(theme::card_style(p))
    .into()
}

/// Renders a colored status pill for an OrderStatus.
pub fn status_badge<'a, M: 'a>(p: Palette, status: OrderStatus, lang: Language) -> Element<'a, M> {
    let (bg, fg) = match status {
        OrderStatus::Registered => (p.info_soft, p.info),
        OrderStatus::SampleCollected => (p.info_soft, p.info),
        OrderStatus::InProgress => (p.warning_soft, p.warning),
        OrderStatus::PendingReview => (p.accent_soft, p.accent),
        OrderStatus::Approved | OrderStatus::Delivered => (p.success_soft, p.success),
        OrderStatus::Amended => (p.danger_soft, p.danger),
    };
    container(txt(status.label(lang)).size(11).color(fg))
        .padding([3, 9])
        .style(theme::pill_style(bg, fg))
        .into()
}

/// Renders a colored clinical flag pill (`N`, `L`, `H`, `LL!`, `HH!`, `ABN`).
pub fn flag_badge<'a, M: 'a>(p: Palette, flag: ResultFlag) -> Element<'a, M> {
    if flag == ResultFlag::Pending {
        return container(txt("—").size(11).color(p.text_muted)).into();
    }
    let (bg, fg) = match flag {
        ResultFlag::Normal | ResultFlag::QualitativeNormal => (p.success_soft, p.success),
        ResultFlag::Low => (p.info_soft, p.info),
        ResultFlag::High | ResultFlag::QualitativeAbnormal => (p.danger_soft, p.danger),
        ResultFlag::CriticalLow => (p.info, Color::WHITE),
        ResultFlag::CriticalHigh => (p.danger, Color::WHITE),
        ResultFlag::Pending => (p.surface_alt, p.text_muted),
    };
    container(txt(flag.short_badge()).size(11).color(fg))
        .padding([2, 8])
        .style(theme::pill_style(bg, fg))
        .into()
}

/// Arranges two elements horizontally, mirroring their order automatically when `lang.is_rtl()`.
pub fn rtl_pair<'a, M: 'a>(
    lang: Language,
    first: Element<'a, M>,
    second: Element<'a, M>,
    spacing: f32,
) -> Element<'a, M> {
    if lang.is_rtl() {
        row![second, first]
            .spacing(spacing)
            .align_y(Alignment::Center)
            .into()
    } else {
        row![first, second]
            .spacing(spacing)
            .align_y(Alignment::Center)
            .into()
    }
}
