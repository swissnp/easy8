//! English and Thai UI localization.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    Th,
}

impl Language {
    pub fn from_code(code: &str) -> Self {
        if code.eq_ignore_ascii_case("th") {
            Self::Th
        } else {
            Self::En
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Th => "th",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::En => Self::Th,
            Self::Th => Self::En,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::Th => "ไทย",
        }
    }

    pub fn pick<'a>(self, en: &'a str, th: &'a str) -> &'a str {
        match self {
            Self::En => en,
            Self::Th => th,
        }
    }
}

pub fn transport_badge(
    lang: Language,
    live: usize,
    allow_relay: bool,
    relay: bool,
    mixed: bool,
    has_transport: bool,
) -> String {
    if live == 0 {
        if allow_relay {
            lang.pick("RELAY ON", "เปิดรีเลย์").into()
        } else {
            lang.pick("DIRECT ONLY", "ตรงเท่านั้น").into()
        }
    } else if mixed {
        match lang {
            Language::En => format!("{live} MIXED"),
            Language::Th => format!("ผสม {live}"),
        }
    } else if relay {
        match lang {
            Language::En => format!("{live} RELAY"),
            Language::Th => format!("รีเลย์ {live}"),
        }
    } else if !has_transport {
        match lang {
            Language::En => format!("CONNECTING ({live})"),
            Language::Th => format!("กำลังเชื่อม ({live})"),
        }
    } else {
        match lang {
            Language::En => format!("{live} DIRECT"),
            Language::Th => format!("ตรง {live}"),
        }
    }
}

pub fn every_secs(lang: Language, sec: u32) -> String {
    match lang {
        Language::En => format!("Every {sec}s"),
        Language::Th => format!("ทุก {sec} วิ"),
    }
}

pub fn choose_cameras_label(lang: Language, count: usize) -> String {
    match lang {
        Language::En => format!("Choose cameras ({count})"),
        Language::Th => format!("เลือกกล้อง ({count})"),
    }
}

pub fn hidden_rotate_label(lang: Language, count: usize) -> String {
    match lang {
        Language::En => format!("Hidden from rotate ({count})"),
        Language::Th => format!("ซ่อนจากการหมุน ({count})"),
    }
}

pub fn assign_ch_label(lang: Language, ch: u16) -> String {
    match lang {
        Language::En => format!("Show Ch {ch:02} in selected tile"),
        Language::Th => format!("แสดงช่อง {ch:02} ในช่องที่เลือก"),
    }
}

pub fn include_ch_rotate(lang: Language, ch: u16) -> String {
    match lang {
        Language::En => format!("Include Ch {ch:02} in rotate"),
        Language::Th => format!("นำช่อง {ch:02} กลับมาหมุน"),
    }
}

pub fn hide_ch_rotate(lang: Language, ch: u16) -> String {
    match lang {
        Language::En => format!("Hide Ch {ch:02} from rotate"),
        Language::Th => format!("ซ่อนช่อง {ch:02} จากการหมุน"),
    }
}

pub fn rotate_view_label(lang: Language, deg: u16) -> String {
    match lang {
        Language::En => format!("Rotate 90° ({deg}°)"),
        Language::Th => format!("หมุนภาพ 90° ({deg}°)"),
    }
}

pub fn accounts_count_label(lang: Language, count: usize) -> String {
    match lang {
        Language::En => format!("Accounts ({count})"),
        Language::Th => format!("บัญชี ({count})"),
    }
}

pub fn color_name(lang: Language, idx: usize) -> &'static str {
    match (lang, idx) {
        (Language::En, 0) => "Mint",
        (Language::En, 1) => "Blue",
        (Language::En, 2) => "Amber",
        (Language::En, 3) => "Lilac",
        (Language::En, 4) => "Coral",
        (Language::En, 5) => "Cyan",
        (Language::En, 6) => "Pink",
        (Language::En, _) => "Lime",
        (Language::Th, 0) => "เขียวมินต์",
        (Language::Th, 1) => "ฟ้า",
        (Language::Th, 2) => "เหลืองอำพัน",
        (Language::Th, 3) => "ม่วงอ่อน",
        (Language::Th, 4) => "ส้มปะการัง",
        (Language::Th, 5) => "ฟ้าน้ำทะเล",
        (Language::Th, 6) => "ชมพู",
        (Language::Th, _) => "เขียวมะนาว",
    }
}

pub fn status_summary(lang: Language, tiles: usize, assigned: usize, live: usize) -> String {
    match lang {
        Language::En => format!("{assigned}/{tiles} tiles · {live} live"),
        Language::Th => format!("{assigned}/{tiles} ช่อง · สด {live}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_roundtrip_and_toggle() {
        assert_eq!(Language::from_code("en"), Language::En);
        assert_eq!(Language::from_code("th"), Language::Th);
        assert_eq!(Language::from_code("TH"), Language::Th);
        assert_eq!(Language::from_code("unknown"), Language::En);
        assert_eq!(Language::En.toggle(), Language::Th);
        assert_eq!(Language::Th.toggle(), Language::En);
        assert_eq!(Language::Th.code(), "th");
        assert!(!transport_badge(Language::Th, 2, false, false, false, true).is_empty());
        assert!(!status_summary(Language::Th, 9, 4, 1).is_empty());
    }
}
