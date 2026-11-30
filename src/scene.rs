use crate::{Card, CardKind};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Align {
    Left,
    Center,
    Right,
    Justify,
}

impl Align {
    pub fn from_str(value: &str) -> Self {
        match value {
            "center" => Self::Center,
            "right" => Self::Right,
            "justify" => Self::Justify,
            _ => Self::Left,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Area {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Area {
    pub const fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }
}

pub(crate) enum Layer {
    Sprite {
        key: String,
        x: i32,
        y: i32,
        right: bool,
    },
    Artwork(Area),
    Text(Text),
    Label {
        text: Text,
        icon: Option<String>,
        suffix: &'static str,
    },
}

pub(crate) struct Text {
    pub value: String,
    pub area: Area,
    pub font: &'static str,
    pub fallback: &'static str,
    pub size: f32,
    pub line_height_scale: f32,
    pub line_height: Option<f32>,
    pub fit_horizontal: bool,
    pub small_font_size: Option<f32>,
    pub letter_spacing: f32,
    pub word_spacing: f32,
    pub legacy_spacing: bool,
    pub baseline_shift: f32,
    pub y_fraction: f32,
    pub height_fraction: f32,
    pub ruby: f32,
    pub ruby_font: &'static str,
    pub ruby_offset: f32,
    pub align: Align,
    pub fill: String,
    pub gradient: Option<String>,
    pub stroke: f32,
    pub stroke_color: String,
    pub wrap: bool,
    pub compress: Vec<usize>,
}

impl Text {
    fn new(value: impl Into<String>, font: &'static str, size: f32, area: Area) -> Self {
        Self {
            value: value.into(),
            area,
            font,
            fallback: "",
            size,
            line_height_scale: 1.0,
            line_height: None,
            fit_horizontal: false,
            small_font_size: None,
            letter_spacing: 0.0,
            word_spacing: 0.0,
            legacy_spacing: false,
            baseline_shift: 0.0,
            y_fraction: 0.0,
            height_fraction: 0.0,
            ruby: 0.0,
            ruby_font: if font.starts_with("rd-") { "rush-duel/font/rd-tip.ttf" } else { "yugioh/font/ygo-tip.ttf" },
            ruby_offset: 0.0,
            align: Align::Left,
            fill: "black".into(),
            gradient: None,
            stroke: 0.0,
            stroke_color: "black".into(),
            wrap: false,
            compress: Vec::new(),
        }
    }

    pub fn font_keys(&self) -> impl Iterator<Item = String> {
        [self.font, self.fallback]
            .into_iter()
            .filter(|font| !font.is_empty())
            .map(|font| {
                format!(
                    "{}/font/{font}.ttf",
                    if font.starts_with("rd-") {
                        "rush-duel"
                    } else {
                        "yugioh"
                    }
                )
            })
            .chain((self.ruby > 0.0 && self.value.contains('[')).then_some(self.ruby_font.to_owned()))
    }
}

struct Style {
    name: &'static str,
    label: &'static str,
    race: &'static str,
    body: &'static str,
    name_top: i32,
    name_size: f32,
    label_top: i32,
    label_size: f32,
    type_top: i32,
    type_size: f32,
    body_size: f32,
    pendulum_top: i32,
    pendulum_size: f32,
    ruby: bool,
}

struct BodyStyle {
    line_height: f32,
    type_line_height: f32,
    type_min_height: f32,
    letter_spacing: f32,
    word_spacing: f32,
    ruby_size: f32,
    ruby_offset: f32,
}

fn body_style(card: &Card) -> BodyStyle {
    use CardKind::*;
    let (line_height, type_line_height, type_min_height, letter_spacing, word_spacing, ruby_size, ruby_offset): (f32, f32, f32, f32, f32, f32, f32) = match (card.kind, card.data.text_style_preset.as_str(), card.language()) {
        (RushDuel, _, "jp") => (1.4, 1.15, 0.0, 0.0, 0.0, 13.0, -6.0),
        (RushDuel, _, _) => (1.39, 1.15, 0.0, 0.0, 0.0, 0.0, 0.0),
        (YugiohSeries2, "custom1", _) => (1.15, 1.15, 10.0, 0.0, 0.0, 13.0, -9.0),
        (YugiohSeries2, "custom2", _) => (1.2, 1.2, 10.0, 0.0, 0.0, 13.0, -9.0),
        (YugiohSeries2, _, _) => (1.2, 1.2, 10.0, 0.0, 0.0, 14.0, -6.0),
        (_, "custom1", _) => (1.15, 1.15, 10.0, 0.0, 0.0, 13.0, -9.0),
        (_, "custom2", _) => (1.2, 1.2, 10.0, 0.0, 0.0, 13.0, -9.0),
        (_, _, "jp") => (1.17, 1.17, 16.0, 0.0, 0.0, 13.0, -6.0),
        (_, _, "tc") => (1.2, 1.2, 10.0, 0.0, 0.0, 0.0, 0.0),
        (_, _, "kr") => (1.19, 1.19, 8.0, 0.0, 5.0, 0.0, 0.0),
        (_, _, "en") => (1.02, 1.02, 0.0, 0.0, 0.0, 0.0, 0.0),
        (_, _, "astral") => (1.04, 1.04, 0.0, 0.0, 0.0, 0.0, 0.0),
        _ => (1.2, 1.2, 0.0, 2.0, 0.0, 0.0, 0.0),
    };
    BodyStyle { line_height, type_line_height, type_min_height, letter_spacing, word_spacing, ruby_size, ruby_offset }
}

fn style(card: &Card) -> Style {
    use CardKind::*;
    let language = card.language();
    let preset = card.data.text_style_preset.as_str();
    let (
        name,
        label,
        race,
        body,
        name_top,
        name_size,
        label_top,
        label_size,
        type_top,
        type_size,
        body_size,
        pendulum_top,
        pendulum_size,
    ) = match (card.kind, preset, language) {
        (RushDuel, _, "jp") => (
            "rd-jp-name",
            "rd-jp-effect",
            "rd-jp-effect",
            "rd-jp",
            76,
            92,
            1478,
            46,
            1478,
            46,
            39,
            0,
            0,
        ),
        (RushDuel, _, _) => (
            "rd-sc-name",
            "rd-sc",
            "rd-sc",
            "rd-sc",
            71,
            92,
            1476,
            46,
            1476,
            46,
            39,
            0,
            0,
        ),
        (YugiohSeries2, "custom1", _) => (
            "custom1", "custom1", "custom1", "custom1", 128, 114, 308, 76, 1682, 50, 44, 0, 0,
        ),
        (YugiohSeries2, "custom2", _) => (
            "custom2", "custom2", "custom2", "custom2", 128, 114, 308, 76, 1682, 48, 42, 0, 0,
        ),
        (YugiohSeries2, _, _) => (
            "ygo-jp", "ygo-jp", "ygo-jp", "ygo-jp", 136, 114, 312, 80, 1685, 50, 44, 0, 0,
        ),
        (_, "custom1", _) => (
            "custom1", "custom1", "custom1", "custom1", 92, 108, 250, 76, 1525, 46, 38, 1279, 38,
        ),
        (_, "custom2", _) => (
            "custom2", "custom2", "custom2", "custom2", 92, 108, 250, 76, 1525, 44, 36, 1280, 36,
        ),
        (_, _, "jp") => (
            "ygo-jp", "ygo-jp", "ygo-jp", "ygo-jp", 108, 108, 253, 80, 1528, 46, 38, 1288, 36,
        ),
        (_, _, "tc") => (
            "ygo-tc", "ygo-tc", "ygo-tc", "ygo-tc", 91, 108, 250, 76, 1525, 44, 36, 1280, 36,
        ),
        (_, _, "kr") => (
            "ygo-kr-name",
            "ygo-kr-race",
            "ygo-kr-race",
            "ygo-kr",
            90,
            106,
            253,
            88,
            1526,
            48,
            36,
            1282,
            36,
        ),
        (_, _, "en") => (
            "ygo-en-name",
            "ygo-en-race",
            "ygo-en-race",
            "ygo-en",
            52,
            158,
            254,
            74,
            1527,
            56,
            42,
            1282,
            42,
        ),
        (_, _, "astral") => (
            "ygo-astral",
            "ygo-astral",
            "ygo-astral",
            "ygo-astral",
            107,
            103,
            258,
            76,
            1533,
            44,
            42,
            1284,
            42,
        ),
        _ => (
            "ygo-sc", "ygo-sc", "ygo-sc", "ygo-sc", 107, 108, 254, 76, 1528, 44, 36, 1282, 36,
        ),
    };
    Style {
        name,
        label,
        race,
        body,
        name_top,
        name_size: name_size as f32,
        label_top,
        label_size: label_size as f32,
        type_top,
        type_size: type_size as f32,
        body_size: body_size as f32,
        pendulum_top,
        pendulum_size: pendulum_size as f32,
        ruby: language == "jp",
    }
}

struct Scene<'a> {
    card: &'a Card,
    layers: Vec<Layer>,
}

impl<'a> Scene<'a> {
    fn asset(&self, file: &str) -> String {
        format!("{}/image/{file}.webp", self.card.kind)
    }

    fn sprite(&mut self, file: &str, x: i32, y: i32) {
        self.layers.push(Layer::Sprite {
            key: self.asset(file),
            x,
            y,
            right: false,
        });
    }

    fn sprite_right(&mut self, file: &str, x: i32, y: i32) {
        self.layers.push(Layer::Sprite {
            key: self.asset(file),
            x,
            y,
            right: true,
        });
    }

    fn art(&mut self, area: Area) {
        self.layers.push(Layer::Artwork(area));
    }

    fn text(&mut self, text: Text) {
        if !text.value.is_empty() {
            self.layers.push(Layer::Text(text));
        }
    }

    fn back(&mut self) {
        let d = &self.card.data;
        self.sprite(&format!("card-{}", d.back_design), 0, 0);
        if d.show_konami_logo {
            self.sprite("konami", 94, 95);
        }
        if d.show_registered_mark {
            self.sprite("register", 370, 114);
        }
        let (x, y) = match d.game_logo.as_str() {
            "ocg" => (878, 1722),
            "tcg" => (859, 1763),
            "rd" => (864, 1763),
            _ => return,
        };
        self.sprite(&format!("logo-{}", d.game_logo), x, y);
    }

    fn field_center(&mut self) {
        if self.card.data.render_back_side {
            self.sprite("card-back", 0, 0);
        } else {
            self.sprite("card-background", 0, 0);
            self.art(Area::new(90, 85, 1308, 1907));
            self.sprite("card-mask", 0, 0);
        }
    }

    fn front(&mut self) {
        use CardKind::*;
        let card = self.card;
        let d = &card.data;
        let language = card.language();
        let kind = card.kind;
        let style = style(card);
        let modern = kind == Yugioh;
        let rush = kind == RushDuel;
        let monster = d.card_layout == "monster";
        let pendulum = d.card_layout == "pendulum";
        let creature = monster || pendulum;
        let frame = match d.card_layout.as_str() {
            "monster" => &d.monster_frame,
            "pendulum" => &d.pendulum_frame,
            _ => &d.card_layout,
        };
        let xyz = matches!(frame.as_str(), "xyz" | "xyz-pendulum");
        let link = frame == "link";
        let attribute = if creature {
            &d.attribute
        } else {
            &d.card_layout
        };
        let attribute_suffix = match language {
            "en" => "-en",
            "jp" => "-jp",
            "kr" => "-kr",
            "astral" => "-astral",
            _ => "",
        };
        let (attribute_x, attribute_y, name_x, name_w, wide_name_w) = match kind {
            RushDuel => (1138, 68, 71, 1025, 1248),
            YugiohSeries2 => (1119, 128, 147, 953, 1104),
            _ => (1163, 96, 116, 1033, 1161),
        };
        self.sprite(&format!("card-{frame}"), 0, 0);
        let (artwork, mask, mask_x, mask_y) = match kind {
            RushDuel => (
                Area::new(70, 200, 1254, 1258),
                format!("card-mask-{frame}"),
                70,
                197,
            ),
            YugiohSeries2 => (Area::new(202, 468, 990, 1100), "card-mask".into(), 143, 414),
            _ if pendulum => (
                Area::new(94, 364, 1205, 1205),
                "card-mask-pendulum".into(),
                68,
                342,
            ),
            _ => (
                Area::new(170, 375, 1054, 1054),
                "card-mask".into(),
                117,
                322,
            ),
        };
        self.art(artwork);
        self.sprite(&mask, mask_x, mask_y);
        if modern && d.show_20th_anniversary_mark {
            self.sprite("twentieth", 472, 1532);
        }
        if !attribute.is_empty() {
            self.sprite(
                &format!("attribute-{attribute}{attribute_suffix}"),
                attribute_x,
                attribute_y,
            );
            if modern && matches!(d.rarity.as_str(), "hr" | "ser" | "gser" | "pser") {
                self.sprite("attribute-rare", attribute_x, attribute_y);
            }
        }
        let name_width = if attribute.is_empty() {
            wide_name_w
        } else {
            name_w
        };
        let mut name = Text::new(
            &d.name,
            style.name,
            style.name_size,
            Area::new(name_x, style.name_top, name_width, 200),
        );
        name.fallback = style.body;
        name.align = Align::from_str(&d.name_text_align);
        name.ruby = if style.ruby {
            if modern || rush { 20.0 } else { 26.0 }
        } else {
            0.0
        };
        if modern && style.ruby {
            name.ruby_offset = 7.0;
        }
        let default_name_color = if !rush && (!creature || xyz || link) {
            "white"
        } else {
            "black"
        };
        name.fill = if d.name_color.is_empty() {
            default_name_color.into()
        } else {
            d.name_color.clone()
        };
        if d.apply_name_gradient && !rush {
            name.fill.clone_from(&d.name_gradient_color1);
            name.gradient = Some(d.name_gradient_color2.clone());
            name.stroke = style.name_size * 0.05;
            name.stroke_color = "#00000099".into();
        }
        self.text(name);

        if creature {
            if rush {
                self.sprite("level", 80, 1216);
                self.number(
                    d.level,
                    "rd-atk-def",
                    116.0,
                    (191, 1291),
                    Align::Center,
                    ("white", 10.0, "#d3100d"),
                );
            } else if xyz {
                let rank = d.rank.min(13);
                let left = if rank == 13 { 101 } else { 147 };
                for i in 0..rank as i32 {
                    self.sprite("rank", left + i * 92, 247);
                }
            } else if !link {
                let (limit, right, edge, step, y) = if modern {
                    (13, 147, 101, 92, 247)
                } else {
                    (12, 172, 129, 95, 314)
                };
                let level = d.level.min(limit);
                let start = if level == limit { edge } else { right };
                for i in 0..level as i32 {
                    self.sprite_right("level", 1394 - start - i * step, y);
                }
            }
        } else {
            self.spell_trap_label(&style, rush);
        }
        if pendulum {
            let astral = language == "astral";
            let font = if astral { "ygo-astral" } else { "ygo-atk-def" };
            let y = if astral { 1389 } else { 1370 };
            for x in [145, 1249] {
                self.number(
                    d.pendulum_scale,
                    font,
                    if astral { 84.0 } else { 98.0 },
                    (x, y),
                    Align::Center,
                    ("black", 0.0, "black"),
                );
            }
            let mut effect = self.body(
                &d.pendulum_effect,
                style.body,
                style.pendulum_size,
                Area::new(221, style.pendulum_top, 950, 230),
                style.ruby,
            );
            effect.small_font_size = None;
            if style.ruby && d.text_style_preset.is_empty() {
                effect.ruby = 12.0 * d.body_text_font_size_scale;
                effect.ruby_offset = (12.0 * 0.84 - 5.0) * d.body_text_font_size_scale;
            }
            effect.compress.clear();
            self.text(effect);
        }

        self.body_and_details(&style, creature, frame);
        if !d.rarity.is_empty() {
            let suffix = if pendulum { "-pendulum" } else { "" };
            self.sprite(&format!("rare-{}{suffix}", d.rarity), 0, 0);
        }
        if !d.corner_mark.is_empty() {
            self.sprite(&d.corner_mark, 1276, 1913);
        }
        if link {
            self.arrows();
        }
    }

    fn spell_trap_label(&mut self, style: &Style, rush: bool) {
        let card = self.card;
        let d = &card.data;
        let spell = d.card_layout == "spell";
        let labels = match card.language() {
            "en" => ("Spell Card", "Trap Card"),
            "sc" => ("魔法卡", "陷阱卡"),
            "tc" => ("魔法卡", "陷阱卡"),
            "kr" => ("마법 카드", "함정 카드"),
            "astral" => ("マホウカード", "トラップカード"),
            _ => ("[魔(ま)][法(ほう)]カード", "[罠(トラップ)]カード"),
        };
        let label = if spell { labels.0 } else { labels.1 };
        let rush_subtype = if rush {
            match (card.language(), d.spell_trap_icon.as_str()) {
                ("jp", "equip") => "／[装(そう)][備(び)]",
                ("jp", "field") => "／フィールド",
                ("jp", "quick-play") => "／[速(そっ)][攻(こう)]",
                ("jp", "ritual") => "／[儀(ぎ)][式(しき)]",
                ("jp", "continuous") => "／[永(えい)][続(ぞく)]",
                ("jp", "counter") => "／カウンター",
                ("sc", "equip") => "/装备",
                ("sc", "field") => "/场地",
                ("sc", "quick-play") => "/速攻",
                ("sc", "ritual") => "/仪式",
                ("sc", "continuous") => "/永续",
                ("sc", "counter") => "/反击",
                _ => "",
            }
        } else {
            ""
        };
        let brackets = if matches!(card.language(), "en" | "kr") {
            ("[", "]")
        } else {
            ("【", "】")
        };
        let right = if card.kind == CardKind::YugiohSeries2 {
            1240
        } else {
            1279
        };
        let mut text = Text::new(
            format!("{}{label}{rush_subtype}", brackets.0),
            style.label,
            style.label_size,
            Area::new(99, style.label_top, right - 99, 130),
        );
        text.fallback = style.body;
        text.align = if rush { Align::Left } else { Align::Right };
        text.ruby = if style.ruby { 16.0 } else { 0.0 };
        let icon = (!d.spell_trap_icon.is_empty())
            .then(|| self.asset(&format!("icon-{}", d.spell_trap_icon)));
        self.layers.push(Layer::Label {
            text,
            icon,
            suffix: brackets.1,
        });
    }

    fn body(&self, value: &str, font: &'static str, size: f32, area: Area, ruby: bool) -> Text {
        let d = &self.card.data;
        let defaults: BodyStyle = body_style(self.card);
        let mut text = Text::new(value, font, size * d.body_text_font_size_scale, area);
        text.line_height_scale = d.body_text_line_height_scale;
        text.line_height = Some(defaults.line_height);
        text.fit_horizontal = true;
        if self.card.kind == CardKind::Yugioh && self.card.language() == "en" && d.text_style_preset.is_empty() && d.body_text_font_size_scale <= 1.0 {
            text.small_font_size = Some(36.0 * d.body_text_font_size_scale);
        }
        text.letter_spacing = defaults.letter_spacing + d.body_text_letter_spacing;
        text.word_spacing = defaults.word_spacing;
        text.legacy_spacing = self.card.kind == CardKind::Yugioh && self.card.language() == "jp" && d.text_style_preset.is_empty();
        if text.legacy_spacing {
            text.baseline_shift = text.size * 0.1;
        }
        text.ruby = if ruby {
            defaults.ruby_size * d.body_text_font_size_scale
        } else {
            0.0
        };
        text.ruby_offset = if ruby { (defaults.ruby_size * 0.84 + defaults.ruby_offset) * d.body_text_font_size_scale } else { 0.0 };
        text.stroke = d.body_text_stroke_width;
        text.wrap = true;
        text.align = Align::from_str(&d.card_text_align);
        text.compress.clone_from(&d.compress_card_text_segments);
        text
    }

    fn body_and_details(&mut self, style: &Style, creature: bool, frame: &str) {
        use CardKind::*;
        let card = self.card;
        let d = &card.data;
        let defaults: BodyStyle = body_style(card);
        let pendulum = d.card_layout == "pendulum";
        let show_type = creature && !d.monster_type_line.is_empty();
        let (x, width, top, height) = match card.kind {
            RushDuel => (99, 1196, if card.language() == "jp" { 1560 } else { 1561 }, 350),
            YugiohSeries2 => (
                149,
                if creature { 710 } else { 1095 },
                style.type_top,
                if creature { 170 } else { 240 },
            ),
            _ => (
                111,
                1172,
                style.type_top,
                if creature && d.show_battle_stats {
                    325
                } else {
                    385
                },
            ),
        };
        let type_height: f32 = if show_type && card.kind != RushDuel {
            style.type_size * defaults.type_line_height
        } else if card.kind != RushDuel {
            defaults.type_min_height
        } else {
            0.0
        };
        if show_type {
            let (left, right) = if matches!(card.language(), "en" | "kr") {
                ("[", "]")
            } else {
                ("【", "】")
            };
            let mut text = Text::new(
                format!("{left}{}{right}", d.monster_type_line),
                style.race,
                style.type_size,
                Area::new(x, style.type_top, width, 90),
            );
            text.fallback = style.body;
            text.stroke = d.body_text_stroke_width;
            text.ruby = if style.ruby { 14.0 } else { 0.0 };
            self.text(text);
        }
        let font = if card.kind == Yugioh
            && card.language() == "en"
            && d.text_style_preset.is_empty()
            && matches!(frame, "normal" | "normal-pendulum")
        {
            "ygo-en-italic"
        } else {
            style.body
        };
        let body_y: f32 = top as f32 + type_height + d.body_text_offset_y as f32;
        let body_height: f32 = if card.kind == YugiohSeries2 { height as f32 } else { (height as f32 - if show_type { type_height } else { 0.0 }).max(1.0) };
        let mut body = self.body(
            &d.card_text,
            font,
            style.body_size,
            Area::new(
                x + d.body_text_offset_x,
                body_y.floor() as i32,
                width,
                body_height.floor().max(1.0) as u32,
            ),
            style.ruby,
        );
        body.y_fraction = body_y.fract();
        body.height_fraction = body_height.fract();
        body.fallback = style.body;
        self.text(body);

        let white_footer = card.kind == RushDuel || frame == "xyz";
        let color = if white_footer { "white" } else { "black" };
        let (font, size, number_x, number_y, password_y) = match card.kind {
            RushDuel => ("rd-tip", 33.0, 1264, 1914, 0),
            YugiohSeries2 => ("ygo-tip", 33.0, 1224, 1601, 1940),
            _ if pendulum => ("ygo-password", 40.0, 116, 1859, 1932),
            _ => (
                "ygo-password",
                40.0,
                if frame == "link" { 1142 } else { 1246 },
                1455,
                1932,
            ),
        };
        self.number(
            &d.card_number,
            font,
            size,
            (number_x, number_y),
            if pendulum { Align::Left } else { Align::Right },
            (color, 0.0, color),
        );
        if card.kind != RushDuel {
            self.number(
                &d.password,
                font,
                size,
                (66, password_y),
                Align::Left,
                (color, 0.0, color),
            );
        }
        if !d.copyright_language.is_empty() {
            self.sprite_right(
                &format!("copyright-{}-{color}-vector", d.copyright_language),
                if card.kind == YugiohSeries2 {
                    1233
                } else {
                    1253
                },
                if card.kind == YugiohSeries2 {
                    1940
                } else {
                    1936
                },
            );
        }
        if card.kind == RushDuel && d.show_legend_mark {
            self.sprite("legend", 84, 210);
        }
        if creature && (card.kind != Yugioh || d.show_battle_stats) {
            self.stats(frame == "link");
        }
    }

    fn number(
        &mut self,
        value: impl ToString,
        font: &'static str,
        size: f32,
        (x, y): (i32, i32),
        align: Align,
        (fill, stroke, stroke_color): (&str, f32, &str),
    ) {
        let (left, width) = match align {
            Align::Right => (x - 700, 700),
            Align::Center => (x - 350, 700),
            _ => (x, 700),
        };
        let mut text = Text::new(
            value.to_string(),
            font,
            size,
            Area::new(left, y, width, 150),
        );
        text.align = align;
        text.fill = fill.into();
        text.stroke = stroke;
        text.stroke_color = stroke_color.into();
        self.text(text);
    }

    fn stats(&mut self, link: bool) {
        use CardKind::*;
        let card = self.card;
        let d = &card.data;
        let astral = card.language() == "astral";
        let stat = |item: i32| match (card.kind, item) {
            (RushDuel, i) if i < 0 => "?".into(),
            (YugiohSeries2, -1) => "????".into(),
            (YugiohSeries2, -2) => "X000".into(),
            (_, -1) => "?".into(),
            (_, -2) => "∞".into(),
            (_, i) if i < 0 => String::new(),
            (_, i) if astral => i
                .to_string()
                .chars()
                .map(|c| char::from_u32(u32::from(c) + 0xFEE0).unwrap())
                .collect(),
            (_, i) => i.to_string(),
        };
        match card.kind {
            RushDuel => {
                let colors = ("white", 3.0, "black");
                if d.maximum_atk != 0 {
                    self.sprite("maximum-atk", 191, 1253);
                    self.number(
                        d.maximum_atk,
                        "rd-atk-def",
                        97.0,
                        (1165, 1247),
                        Align::Right,
                        colors,
                    );
                }
                self.sprite("atk-def", 186, 1355);
                self.number(
                    stat(d.atk),
                    "rd-atk-def",
                    97.0,
                    (738, 1349),
                    Align::Right,
                    colors,
                );
                self.number(
                    stat(d.def),
                    "rd-atk-def",
                    97.0,
                    (1165, 1349),
                    Align::Right,
                    colors,
                );
            }
            YugiohSeries2 => {
                for (label, value, y) in [("攻", d.atk, 1688), ("守", d.def, 1795)] {
                    self.number(
                        label,
                        "ygo-jp",
                        84.0,
                        (950, y),
                        Align::Left,
                        ("black", 0.0, "black"),
                    );
                    let mut text =
                        Text::new(stat(value), "ygo-jp", 84.0, Area::new(1035, y, 203, 150));
                    text.align = Align::Right;
                    self.text(text);
                }
            }
            _ => {
                let variant = if link { "link" } else { "def" };
                let suffix = if astral { "-astral" } else { "" };
                self.sprite(&format!("atk-{variant}{suffix}-vector"), 109, 1844);
                let (font, size, x, y) = if astral {
                    ("ygo-astral", 49.0, 898, 1850)
                } else {
                    ("ygo-atk-def", 62.0, 999, 1839)
                };
                let colors = ("black", 0.0, "black");
                self.number(stat(d.atk), font, size, (x, y), Align::Right, colors);
                let value = if link {
                    link_rating(&d.link_arrows) as i32
                } else {
                    d.def
                };
                if link && !astral {
                    self.number(
                        stat(value),
                        "ygo-link",
                        44.0,
                        (1280, 1855),
                        Align::Right,
                        colors,
                    );
                } else {
                    self.number(stat(value), font, size, (1282, y), Align::Right, colors);
                }
            }
        }
    }

    fn arrows(&mut self) {
        for (index, (direction, x, y)) in [
            ("up", 555, 278),
            ("right-up", 1130, 299),
            ("right", 1223, 761),
            ("right-down", 1130, 1336),
            ("down", 555, 1428),
            ("left-down", 95, 1336),
            ("left", 71, 758),
            ("left-up", 95, 299),
        ]
        .into_iter()
        .enumerate()
        {
            let on = self.card.data.link_arrows.contains(&(index as i32 + 1));
            self.sprite(
                &format!("arrow-{direction}-{}", if on { "on" } else { "off" }),
                x,
                y,
            );
        }
    }
}

fn link_rating(arrows: &[i32]) -> usize {
    (1..=8)
        .filter(|direction| arrows.contains(direction))
        .count()
}

pub(crate) fn build(card: &Card) -> Vec<Layer> {
    let mut scene = Scene {
        card,
        layers: Vec::new(),
    };
    match card.kind {
        CardKind::YugiohBack => scene.back(),
        CardKind::FieldCenter => scene.field_center(),
        _ => scene.front(),
    }
    scene.layers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_rating_counts_unique_valid_arrows() {
        assert_eq!(link_rating(&[1, 4, 6, 6, -1, 0, 9]), 3);
    }
}
