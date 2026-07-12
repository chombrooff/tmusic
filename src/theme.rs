use ratatui::style::Color;

#[derive(Debug, Clone)]
pub struct Theme {
    pub name:        &'static str,
    pub black:       Color,
    pub white:       Color,
    pub accent:      Color,
    pub yellow:      Color,
    pub green:       Color,
    pub light_green: Color,
    pub light_yellow: Color,
    pub gray:        Color,
    pub dark_gray:   Color,
    pub blue:        Color,
    pub magenta:     Color,
    pub sel_bg:      Color,
    pub hl_bg:       Color,
    pub vis_low:     (u8, u8, u8),
    pub vis_mid:     (u8, u8, u8),
    pub vis_high:    (u8, u8, u8),
}

impl Theme {
    pub fn presets() -> Vec<Theme> {
        vec![
            Theme::default_theme(),
            Theme::nord(),
            Theme::dracula(),
            Theme::catppuccin(),
            Theme::tokyo_night(),
        ]
    }

    pub fn next(&self) -> Self {
        let all = Theme::presets();
        let idx = all.iter().position(|t| t.name == self.name).unwrap_or(0);
        all[(idx + 1) % all.len()].clone()
    }

    fn default_theme() -> Self {
        Theme {
            name:         "Default",
            black:        Color::Black,
            white:        Color::White,
            accent:       Color::Cyan,
            yellow:       Color::Yellow,
            green:        Color::Green,
            light_green:  Color::LightGreen,
            light_yellow: Color::LightYellow,
            gray:         Color::Gray,
            dark_gray:    Color::DarkGray,
            blue:         Color::LightBlue,
            magenta:      Color::LightMagenta,
            sel_bg:       Color::Rgb(30, 30, 50),
            hl_bg:        Color::Rgb(40, 40, 70),
            vis_low:      (60,  210, 60),
            vis_mid:      (220, 200, 30),
            vis_high:     (230, 80,  20),
        }
    }

    fn nord() -> Self {
        let b = |r, g, b| Color::Rgb(r, g, b);
        Theme {
            name:         "Nord",
            black:        b(46, 52, 64),
            white:        b(236, 239, 244),
            accent:       b(136, 192, 208),
            yellow:       b(235, 203, 139),
            green:        b(163, 190, 140),
            light_green:  b(163, 190, 140),
            light_yellow: b(235, 203, 139),
            gray:         b(216, 222, 233),
            dark_gray:    b(76, 86, 106),
            blue:         b(129, 161, 193),
            magenta:      b(180, 142, 173),
            sel_bg:       b(60, 70, 90),
            hl_bg:        b(70, 82, 102),
            vis_low:      (143, 188, 187),
            vis_mid:      (136, 192, 208),
            vis_high:     (129, 161, 193),
        }
    }

    fn dracula() -> Self {
        let b = |r, g, b| Color::Rgb(r, g, b);
        Theme {
            name:         "Dracula",
            black:        b(40, 42, 54),
            white:        b(248, 248, 242),
            accent:       b(189, 147, 249),
            yellow:       b(241, 250, 140),
            green:        b(80, 250, 123),
            light_green:  b(80, 250, 123),
            light_yellow: b(241, 250, 140),
            gray:         b(200, 200, 200),
            dark_gray:    b(98, 114, 164),
            blue:         b(139, 233, 253),
            magenta:      b(255, 121, 198),
            sel_bg:       b(55, 58, 72),
            hl_bg:        b(68, 71, 90),
            vis_low:      (80,  250, 123),
            vis_mid:      (189, 147, 249),
            vis_high:     (255, 121, 198),
        }
    }

    fn catppuccin() -> Self {
        let b = |r, g, b| Color::Rgb(r, g, b);
        Theme {
            name:         "Catppuccin",
            black:        b(30, 30, 46),
            white:        b(205, 214, 244),
            accent:       b(137, 180, 250),
            yellow:       b(249, 226, 175),
            green:        b(166, 227, 161),
            light_green:  b(166, 227, 161),
            light_yellow: b(249, 226, 175),
            gray:         b(186, 194, 222),
            dark_gray:    b(108, 112, 134),
            blue:         b(116, 199, 236),
            magenta:      b(203, 166, 247),
            sel_bg:       b(45, 45, 65),
            hl_bg:        b(55, 55, 78),
            vis_low:      (166, 227, 161),
            vis_mid:      (249, 226, 175),
            vis_high:     (203, 166, 247),
        }
    }

    fn tokyo_night() -> Self {
        let b = |r, g, b| Color::Rgb(r, g, b);
        Theme {
            name:         "Tokyo Night",
            black:        b(26, 27, 38),
            white:        b(192, 197, 206),
            accent:       b(122, 162, 247),
            yellow:       b(224, 175, 104),
            green:        b(158, 206, 106),
            light_green:  b(158, 206, 106),
            light_yellow: b(224, 175, 104),
            gray:         b(169, 177, 187),
            dark_gray:    b(86, 95, 105),
            blue:         b(130, 170, 255),
            magenta:      b(187, 154, 247),
            sel_bg:       b(38, 40, 55),
            hl_bg:        b(48, 50, 68),
            vis_low:      (158, 206, 106),
            vis_mid:      (122, 162, 247),
            vis_high:     (187, 154, 247),
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Theme::default_theme()
    }
}
