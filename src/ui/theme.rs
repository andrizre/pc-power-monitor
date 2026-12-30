use iced::{
    font::{Family, Stretch, Style as FontStyle, Weight},
    overlay::menu,
    widget::{button, checkbox, container, pick_list, text_input},
    Border, Color, Font, Shadow, Theme, Vector,
};

pub const BG: Color = Color::from_rgb8(0xE9, 0xE6, 0xDC);
pub const PAPER: Color = Color::from_rgb8(0xF7, 0xF5, 0xEE);
pub const INK: Color = Color::from_rgb8(0x1A, 0x1A, 0x1A);
pub const BLUE: Color = Color::from_rgb8(0x0E, 0x3A, 0x8C);
pub const BLUE_HOVER: Color = Color::from_rgb8(0x0A, 0x2C, 0x6B);
pub const BLUE_SOFT: Color = Color::from_rgb8(0xFF, 0xD7, 0xD3);
pub const RED: Color = Color::from_rgb8(0xD6, 0x28, 0x28);
pub const RED_DARK: Color = Color::from_rgb8(0x8F, 0x1B, 0x1B);
pub const WARN_BG: Color = Color::from_rgb8(0xFF, 0xF1, 0xD6);
pub const BORDER: Color = Color::from_rgb8(0xC9, 0xC4, 0xB5);
pub const GRID: Color = Color::from_rgb8(0xD8, 0xD3, 0xC6);
pub const MUTED: Color = Color::from_rgb8(0x55, 0x55, 0x55);
pub const MUTED2: Color = Color::from_rgb8(0x6A, 0x66, 0x5B);
pub const MUTED3: Color = Color::from_rgb8(0x77, 0x73, 0x6A);
pub const DIM: Color = Color::from_rgb8(0x8E, 0x8A, 0x7E);
pub const HOVER_BG: Color = Color::from_rgb8(0xED, 0xEA, 0xE0);

pub fn pill_border() -> Color {
    Color::from_rgba8(0xF7, 0xF5, 0xEE, 0.35)
}

pub fn pill_fill() -> Color {
    Color::from_rgba8(0xF7, 0xF5, 0xEE, 0.12)
}

pub const fn barlow(weight: Weight) -> Font {
    Font {
        family: Family::Name("Barlow Condensed"),
        weight,
        stretch: Stretch::Normal,
        style: FontStyle::Normal,
    }
}

pub const fn mono() -> Font {
    Font {
        family: Family::Name("Share Tech Mono"),
        weight: Weight::Normal,
        stretch: Stretch::Normal,
        style: FontStyle::Normal,
    }
}

pub fn display() -> Font {
    barlow(Weight::Bold)
}

pub fn heading() -> Font {
    barlow(Weight::Semibold)
}

pub fn app_theme() -> Theme {
    Theme::custom(
        "Struk Token PLN",
        iced::theme::Palette {
            background: BG,
            text: INK,
            primary: BLUE,
            success: BLUE,
            warning: RED,
            danger: RED,
        },
    )
}

pub fn paper(_: &Theme) -> container::Style {
    container::Style {
        background: Some(PAPER.into()),
        border: Border::default().color(BORDER).width(1.0),
        text_color: Some(INK),
        shadow: Shadow {
            color: Color::from_rgba8(0x1A, 0x1A, 0x1A, 0.10),
            offset: Vector::new(0.0, 10.0),
            blur_radius: 24.0,
        },
        ..Default::default()
    }
}

pub fn panel(_: &Theme) -> container::Style {
    container::Style {
        background: Some(PAPER.into()),
        border: Border::default().color(BORDER).width(1.0),
        text_color: Some(INK),
        ..Default::default()
    }
}

pub fn topbar(_: &Theme) -> container::Style {
    container::Style {
        background: Some(BLUE.into()),
        text_color: Some(PAPER),
        ..Default::default()
    }
}

pub fn red_bar(_: &Theme) -> container::Style {
    container::Style {
        background: Some(RED.into()),
        ..Default::default()
    }
}

pub fn warn(_: &Theme) -> container::Style {
    container::Style {
        background: Some(WARN_BG.into()),
        border: Border::default().color(RED).width(1.0),
        text_color: Some(RED_DARK),
        ..Default::default()
    }
}

pub fn footer(_: &Theme) -> container::Style {
    container::Style {
        background: Some(BG.into()),
        border: Border::default().color(BORDER).width(1.0),
        text_color: Some(MUTED2),
        ..Default::default()
    }
}

pub fn pill(_: &Theme) -> container::Style {
    container::Style {
        border: Border::default().color(Color::from_rgba8(0xF7, 0xF5, 0xEE, 0.5)).width(1.0),
        text_color: Some(PAPER),
        ..Default::default()
    }
}

pub fn seg_box(_: &Theme) -> container::Style {
    container::Style {
        border: Border::default().color(BLUE).width(1.0),
        ..Default::default()
    }
}

pub fn btn_primary(_: &Theme, status: button::Status) -> button::Style {
    let (bg, fg) = match status {
        button::Status::Hovered => (BLUE_HOVER, PAPER),
        button::Status::Pressed => (INK, PAPER),
        button::Status::Disabled => (GRID, DIM),
        button::Status::Active => (BLUE, PAPER),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default(),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_red(_: &Theme, status: button::Status) -> button::Style {
    let (bg, fg) = match status {
        button::Status::Hovered => (RED_DARK, PAPER),
        button::Status::Pressed => (INK, PAPER),
        button::Status::Disabled => (GRID, DIM),
        button::Status::Active => (RED, PAPER),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default(),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_ghost(_: &Theme, status: button::Status) -> button::Style {
    let (bg, fg, border) = match status {
        button::Status::Hovered => (HOVER_BG, BLUE, BLUE),
        button::Status::Pressed => (BLUE, PAPER, BLUE),
        button::Status::Disabled => (PAPER, DIM, BORDER),
        button::Status::Active => (PAPER, BLUE, BLUE),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default().color(border).width(1.0),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_danger(_: &Theme, status: button::Status) -> button::Style {
    let (bg, fg) = match status {
        button::Status::Hovered | button::Status::Pressed => (RED, PAPER),
        button::Status::Disabled => (PAPER, DIM),
        button::Status::Active => (PAPER, RED),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default().color(RED).width(1.0),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_tab(_: &Theme, status: button::Status, active: bool) -> button::Style {
    let (bg, fg, border) = if active {
        (PAPER, BLUE, PAPER)
    } else {
        match status {
            button::Status::Hovered | button::Status::Pressed => {
                (pill_fill(), PAPER, Color::from_rgba8(0xF7, 0xF5, 0xEE, 0.6))
            }
            _ => (Color::TRANSPARENT, PAPER, pill_border()),
        }
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default().color(border).width(1.0),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_seg(_: &Theme, status: button::Status, active: bool) -> button::Style {
    let (bg, fg) = if active {
        (BLUE, PAPER)
    } else {
        match status {
            button::Status::Hovered | button::Status::Pressed => (HOVER_BG, BLUE),
            _ => (PAPER, BLUE),
        }
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default(),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_update(_: &Theme, status: button::Status) -> button::Style {
    let (bg, fg) = match status {
        button::Status::Hovered => (PAPER, RED),
        button::Status::Pressed => (BLUE_SOFT, RED),
        _ => (RED, PAPER),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default(),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn input(_: &Theme, status: text_input::Status, invalid: bool) -> text_input::Style {
    let (border, background, value) = if invalid {
        (RED, PAPER, INK)
    } else {
        match status {
            text_input::Status::Focused { .. } => (BLUE, PAPER, INK),
            text_input::Status::Hovered => (DIM, PAPER, INK),
            text_input::Status::Disabled => (BORDER, BG, DIM),
            text_input::Status::Active => (BORDER, PAPER, INK),
        }
    };
    text_input::Style {
        background: background.into(),
        border: Border::default().color(border).width(1.0),
        icon: MUTED,
        placeholder: DIM,
        value,
        selection: BLUE_SOFT,
    }
}

pub fn pick(_: &Theme, status: pick_list::Status) -> pick_list::Style {
    let border = match status {
        pick_list::Status::Opened { .. } => BLUE,
        pick_list::Status::Hovered => DIM,
        pick_list::Status::Active => BORDER,
    };
    pick_list::Style {
        text_color: INK,
        placeholder_color: MUTED2,
        handle_color: BLUE,
        background: PAPER.into(),
        border: Border::default().color(border).width(1.0),
    }
}

pub fn pick_menu(_: &Theme) -> menu::Style {
    menu::Style {
        background: PAPER.into(),
        border: Border::default().color(BLUE).width(1.0),
        text_color: INK,
        selected_text_color: PAPER,
        selected_background: BLUE.into(),
        shadow: Shadow {
            color: Color::from_rgba8(0x1A, 0x1A, 0x1A, 0.16),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 14.0,
        },
    }
}

pub fn checkbox_style(_: &Theme, status: checkbox::Status) -> checkbox::Style {
    let (is_checked, hovered) = match status {
        checkbox::Status::Active { is_checked } => (is_checked, false),
        checkbox::Status::Hovered { is_checked } => (is_checked, true),
        checkbox::Status::Disabled { is_checked } => (is_checked, false),
    };
    checkbox::Style {
        background: if is_checked { BLUE.into() } else { PAPER.into() },
        icon_color: PAPER,
        border: Border::default()
            .color(if hovered { BLUE } else { DIM })
            .width(1.0),
        text_color: Some(INK),
    }
}
