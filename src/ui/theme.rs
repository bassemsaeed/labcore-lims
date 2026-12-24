use iced::widget::{button, container, text_input};
use iced::{Border, Color, Font, Shadow, Theme, Vector};

pub const APP_FONT: Font = Font::with_name("IBM Plex Sans Arabic");

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub sidebar: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub success: Color,
    pub success_soft: Color,
    pub warning: Color,
    pub warning_soft: Color,
    pub danger: Color,
    pub danger_soft: Color,
    pub info: Color,
    pub info_soft: Color,
}

pub fn parse_hex_color(hex: &str) -> Color {
    let h = hex.trim().trim_start_matches('#');
    if h.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&h[0..2], 16),
            u8::from_str_radix(&h[2..4], 16),
            u8::from_str_radix(&h[4..6], 16),
        ) {
            return Color::from_rgb8(r, g, b);
        }
    }
    Color::from_rgb8(15, 118, 110) // Medical Teal #0F766E
}

pub fn palette(dark: bool, brand_hex: &str) -> Palette {
    let accent = parse_hex_color(brand_hex);
    if dark {
        Palette {
            bg: Color::from_rgb8(11, 17, 32),
            surface: Color::from_rgb8(19, 28, 46),
            surface_alt: Color::from_rgb8(27, 39, 61),
            sidebar: Color::from_rgb8(15, 23, 42),
            border: Color::from_rgb8(42, 56, 82),
            text: Color::from_rgb8(241, 245, 249),
            text_muted: Color::from_rgb8(148, 163, 184),
            accent,
            accent_soft: Color::from_rgba(accent.r, accent.g, accent.b, 0.22),
            success: Color::from_rgb8(52, 211, 153),
            success_soft: Color::from_rgba(0.06, 0.72, 0.50, 0.18),
            warning: Color::from_rgb8(251, 191, 36),
            warning_soft: Color::from_rgba(0.96, 0.62, 0.04, 0.20),
            danger: Color::from_rgb8(248, 113, 113),
            danger_soft: Color::from_rgba(0.93, 0.27, 0.27, 0.20),
            info: Color::from_rgb8(96, 165, 250),
            info_soft: Color::from_rgba(0.23, 0.51, 0.96, 0.20),
        }
    } else {
        Palette {
            bg: Color::from_rgb8(244, 247, 250),
            surface: Color::WHITE,
            surface_alt: Color::from_rgb8(248, 250, 252),
            sidebar: Color::from_rgb8(255, 255, 255),
            border: Color::from_rgb8(226, 232, 240),
            text: Color::from_rgb8(15, 23, 42),
            text_muted: Color::from_rgb8(100, 116, 139),
            accent,
            accent_soft: Color::from_rgba(accent.r, accent.g, accent.b, 0.11),
            success: Color::from_rgb8(5, 150, 105),
            success_soft: Color::from_rgb8(236, 253, 245),
            warning: Color::from_rgb8(217, 119, 6),
            warning_soft: Color::from_rgb8(255, 251, 235),
            danger: Color::from_rgb8(220, 38, 38),
            danger_soft: Color::from_rgb8(254, 242, 242),
            info: Color::from_rgb8(37, 99, 235),
            info_soft: Color::from_rgb8(239, 246, 255),
        }
    }
}

pub fn card_style(p: Palette) -> Box<dyn Fn(&Theme) -> container::Style> {
    Box::new(move |_| container::Style {
        background: Some(p.surface.into()),
        text_color: Some(p.text),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.04),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        },
        ..Default::default()
    })
}

pub fn soft_panel_style(p: Palette) -> Box<dyn Fn(&Theme) -> container::Style> {
    Box::new(move |_| container::Style {
        background: Some(p.surface_alt.into()),
        text_color: Some(p.text),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    })
}

pub fn sidebar_style(p: Palette) -> Box<dyn Fn(&Theme) -> container::Style> {
    Box::new(move |_| container::Style {
        background: Some(p.sidebar.into()),
        text_color: Some(p.text),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    })
}

pub fn pill_style(bg: Color, fg: Color) -> Box<dyn Fn(&Theme) -> container::Style> {
    Box::new(move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(fg),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    })
}

pub fn primary_btn(p: Palette) -> Box<dyn Fn(&Theme, button::Status) -> button::Style> {
    Box::new(move |_, status| {
        let bg = match status {
            button::Status::Hovered => Color::from_rgba(p.accent.r, p.accent.g, p.accent.b, 0.88),
            button::Status::Pressed => Color::from_rgba(p.accent.r, p.accent.g, p.accent.b, 0.78),
            button::Status::Disabled => p.border,
            _ => p.accent,
        };
        button::Style {
            background: Some(bg.into()),
            text_color: Color::WHITE,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    })
}

pub fn secondary_btn(p: Palette) -> Box<dyn Fn(&Theme, button::Status) -> button::Style> {
    Box::new(move |_, status| {
        let bg = match status {
            button::Status::Hovered => p.accent_soft,
            _ => p.surface_alt,
        };
        button::Style {
            background: Some(bg.into()),
            text_color: p.text,
            border: Border {
                color: p.border,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    })
}

pub fn danger_btn(p: Palette) -> Box<dyn Fn(&Theme, button::Status) -> button::Style> {
    Box::new(move |_, status| {
        let bg = match status {
            button::Status::Hovered => Color::from_rgba(p.danger.r, p.danger.g, p.danger.b, 0.88),
            _ => p.danger,
        };
        button::Style {
            background: Some(bg.into()),
            text_color: Color::WHITE,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    })
}

pub fn nav_btn(p: Palette, active: bool) -> Box<dyn Fn(&Theme, button::Status) -> button::Style> {
    Box::new(move |_, status| {
        let bg = if active {
            p.accent_soft
        } else if matches!(status, button::Status::Hovered) {
            p.surface_alt
        } else {
            Color::TRANSPARENT
        };
        let fg = if active { p.accent } else { p.text };
        button::Style {
            background: Some(bg.into()),
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 9.0.into(),
            },
            ..Default::default()
        }
    })
}

pub fn clean_input(p: Palette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let border_color = match status {
            text_input::Status::Focused { .. } => p.accent,
            text_input::Status::Hovered => p.text_muted,
            _ => p.border,
        };
        text_input::Style {
            background: p.surface.into(),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 8.0.into(),
            },
            icon: p.text_muted,
            placeholder: p.text_muted,
            value: p.text,
            selection: p.accent_soft,
        }
    }
}

pub const BRAND_PRESETS: [(&str, &str); 6] = [
    ("Medical Teal", "#0F766E"),
    ("Royal Navy", "#1D4ED8"),
    ("Burgundy Lab", "#9F1239"),
    ("Emerald", "#047857"),
    ("Indigo Pro", "#4338CA"),
    ("Slate Dark", "#334155"),
];
