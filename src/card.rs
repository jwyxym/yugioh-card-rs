use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CardKind {
    Yugioh,
    RushDuel,
    YugiohBack,
    FieldCenter,
    #[serde(rename = "yugioh-series-2")]
    YugiohSeries2,
}

impl CardKind {
    pub const ALL: [Self; 5] = [
        Self::Yugioh,
        Self::RushDuel,
        Self::YugiohBack,
        Self::FieldCenter,
        Self::YugiohSeries2,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Yugioh => "yugioh",
            Self::RushDuel => "rush-duel",
            Self::YugiohBack => "yugioh-back",
            Self::FieldCenter => "field-center",
            Self::YugiohSeries2 => "yugioh-series-2",
        }
    }

    pub fn dimensions(self) -> (u32, u32) {
        if self == Self::FieldCenter {
            (1488, 2079)
        } else {
            (1394, 2031)
        }
    }
}

impl fmt::Display for CardKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CardKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == value)
            .ok_or_else(|| format!("unknown card kind: {value}"))
    }
}

/// JSON fields use the original project's camelCase names. Missing fields inherit defaults.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CardData {
    pub language: String,
    pub text_style_preset: String,
    pub name: String,
    pub name_color: String,
    pub name_text_align: String,
    pub apply_name_gradient: bool,
    pub name_gradient_color1: String,
    pub name_gradient_color2: String,
    pub card_layout: String,
    pub attribute: String,
    pub spell_trap_icon: String,
    pub artwork: String,
    pub monster_frame: String,
    pub pendulum_frame: String,
    pub level: u32,
    pub rank: u32,
    pub pendulum_scale: i32,
    pub pendulum_effect: String,
    pub monster_type_line: String,
    pub show_battle_stats: bool,
    pub atk: i32,
    pub def: i32,
    pub maximum_atk: i32,
    pub link_arrows: Vec<i32>,
    pub card_text: String,
    pub compress_card_text_segments: Vec<usize>,
    pub card_text_align: String,
    pub body_text_font_size_scale: f32,
    pub body_text_line_height_scale: f32,
    pub body_text_letter_spacing: f32,
    pub body_text_offset_x: i32,
    pub body_text_offset_y: i32,
    pub body_text_stroke_width: f32,
    pub card_number: String,
    pub password: String,
    pub copyright_language: String,
    pub corner_mark: String,
    pub rarity: String,
    pub show_20th_anniversary_mark: bool,
    pub show_legend_mark: bool,
    pub round_corners: bool,
    pub render_scale: f32,
    pub back_design: String,
    pub game_logo: String,
    pub show_konami_logo: bool,
    pub show_registered_mark: bool,
    pub render_back_side: bool,
}

impl Default for CardData {
    fn default() -> Self {
        Self {
            language: String::new(),
            text_style_preset: String::new(),
            name: String::new(),
            name_color: String::new(),
            name_text_align: "left".into(),
            apply_name_gradient: false,
            name_gradient_color1: "#999999".into(),
            name_gradient_color2: "#ffffff".into(),
            card_layout: "monster".into(),
            attribute: "dark".into(),
            spell_trap_icon: String::new(),
            artwork: String::new(),
            monster_frame: "normal".into(),
            pendulum_frame: "normal-pendulum".into(),
            level: 0,
            rank: 0,
            pendulum_scale: 0,
            pendulum_effect: String::new(),
            monster_type_line: String::new(),
            show_battle_stats: true,
            atk: 0,
            def: 0,
            maximum_atk: 0,
            link_arrows: Vec::new(),
            card_text: String::new(),
            compress_card_text_segments: Vec::new(),
            card_text_align: "justify".into(),
            body_text_font_size_scale: 1.0,
            body_text_line_height_scale: 1.0,
            body_text_letter_spacing: 0.0,
            body_text_offset_x: 0,
            body_text_offset_y: 0,
            body_text_stroke_width: 0.0,
            card_number: String::new(),
            password: String::new(),
            copyright_language: String::new(),
            corner_mark: String::new(),
            rarity: String::new(),
            show_20th_anniversary_mark: false,
            show_legend_mark: false,
            round_corners: true,
            render_scale: 1.0,
            back_design: "normal".into(),
            game_logo: "ocg".into(),
            show_konami_logo: true,
            show_registered_mark: true,
            render_back_side: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Card {
    pub kind: CardKind,
    pub data: CardData,
}

impl Card {
    pub fn from_json(kind: CardKind, json: &str) -> Result<Self, String> {
        let data =
            serde_json::from_str(json).map_err(|error| format!("invalid card JSON: {error}"))?;
        let card = Self { kind, data };
        card.validate()?;
        Ok(card)
    }

    pub fn output_dimensions(&self) -> Result<(u32, u32), String> {
        let scale = self.data.render_scale;
        if !scale.is_finite() || scale <= 0.0 || scale > 4.0 {
            return Err("renderScale must be greater than 0 and at most 4".into());
        }
        let (width, height) = self.kind.dimensions();
        Ok((
            (width as f32 * scale).round().max(1.0) as u32,
            (height as f32 * scale).round().max(1.0) as u32,
        ))
    }

    pub(crate) fn language(&self) -> &str {
        match (self.kind, self.data.language.as_str()) {
            (CardKind::YugiohSeries2, "") => "jp",
            (_, "") => "sc",
            (_, language) => language,
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        use CardKind::*;
        self.output_dimensions()?;
        let d = &self.data;
        let check = |name, value: &str, allowed: &[&str]| {
            if allowed.contains(&value) {
                Ok(())
            } else {
                Err(format!("invalid {name}: {value:?}"))
            }
        };
        match self.kind {
            FieldCenter => return Ok(()),
            YugiohBack => {
                check(
                    "backDesign",
                    &d.back_design,
                    &["normal", "tormentor", "sky-dragon", "winged-dragon"],
                )?;
                return check("gameLogo", &d.game_logo, &["", "ocg", "tcg", "rd"]);
            }
            _ => {}
        }
        let (languages, frames, rarities, copyrights): (&[_], &[_], &[_], &[_]) = match self.kind {
            Yugioh => (
                &["sc", "tc", "jp", "kr", "en", "astral"],
                &[
                    "normal", "effect", "ritual", "fusion", "synchro", "xyz", "link", "token",
                ],
                &["", "dt", "ur", "gr", "hr", "ser", "gser", "pser"],
                &["", "sc", "jp", "en"],
            ),
            RushDuel => (
                &["sc", "jp"],
                &["normal", "effect", "ritual", "fusion"],
                &["", "sr", "rr", "pser"],
                &[""],
            ),
            YugiohSeries2 => (
                &["jp"],
                &[
                    "normal",
                    "effect",
                    "ritual",
                    "fusion",
                    "tormentor",
                    "sky-dragon",
                    "winged-dragon",
                ],
                &[""],
                &["", "jp"],
            ),
            _ => unreachable!(),
        };
        check("language", self.language(), languages)?;
        check(
            "cardLayout",
            &d.card_layout,
            if self.kind == Yugioh {
                &["monster", "spell", "trap", "pendulum"]
            } else {
                &["monster", "spell", "trap"]
            },
        )?;
        match d.card_layout.as_str() {
            "monster" => check("monsterFrame", &d.monster_frame, frames)?,
            "pendulum" => check(
                "pendulumFrame",
                &d.pendulum_frame,
                &[
                    "normal-pendulum",
                    "effect-pendulum",
                    "ritual-pendulum",
                    "fusion-pendulum",
                    "synchro-pendulum",
                    "xyz-pendulum",
                ],
            )?,
            _ => {}
        }
        check(
            "attribute",
            &d.attribute,
            &[
                "", "dark", "light", "earth", "water", "fire", "wind", "divine",
            ],
        )?;
        check(
            "spellTrapIcon",
            &d.spell_trap_icon,
            &[
                "",
                "equip",
                "field",
                "quick-play",
                "ritual",
                "continuous",
                "counter",
            ],
        )?;
        check("rarity", &d.rarity, rarities)?;
        check("copyrightLanguage", &d.copyright_language, copyrights)?;
        check(
            "cornerMark",
            &d.corner_mark,
            &["", "laser1", "laser2", "laser3", "laser4"],
        )?;
        check(
            "nameTextAlign",
            &d.name_text_align,
            &["left", "center", "right"],
        )?;
        check(
            "cardTextAlign",
            &d.card_text_align,
            &["left", "center", "right", "justify"],
        )?;
        check(
            "textStylePreset",
            &d.text_style_preset,
            &["", "custom1", "custom2"],
        )?;
        if !(0.05..=8.0).contains(&d.body_text_font_size_scale) {
            return Err("bodyTextFontSizeScale must be in 0.05..=8".into());
        }
        if !(0.5..=3.0).contains(&d.body_text_line_height_scale) {
            return Err("bodyTextLineHeightScale must be in 0.5..=3".into());
        }
        if !(-10.0..=20.0).contains(&d.body_text_letter_spacing) {
            return Err("bodyTextLetterSpacing must be in -10..=20".into());
        }
        if !(-200..=200).contains(&d.body_text_offset_x) || !(-200..=200).contains(&d.body_text_offset_y) {
            return Err("bodyTextOffsetX and bodyTextOffsetY must be in -200..=200".into());
        }
        if !(0.0..=40.0).contains(&d.body_text_stroke_width) {
            return Err("bodyTextStrokeWidth must be in 0..=40".into());
        }
        for value in [
            &d.name,
            &d.monster_type_line,
            &d.pendulum_effect,
            &d.card_text,
            &d.card_number,
            &d.password,
        ] {
            if value.len() > 32_768 {
                return Err("card text fields may contain at most 32768 UTF-8 bytes each".into());
            }
        }
        Ok(())
    }
}
