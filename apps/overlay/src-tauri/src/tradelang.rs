// SPDX-License-Identifier: GPL-3.0-or-later
//! Ngôn ngữ của người đang trade và câu nhắn sẵn cho từng ngôn ngữ.
//! Chợ GGG viết whisper bằng ngôn ngữ tài khoản **người bán**, nên whisper mình gửi đi cho biết ngôn ngữ của họ.
//! Khách hỏi mua mình thì whisper theo ngôn ngữ của mình: chỉ đoán được qua chữ trong tên hoặc câu họ tự gõ.

use crate::config::TradeMessages;

pub const LANGS: [&str; 10] = ["en", "pt", "ru", "th", "de", "fr", "es", "ja", "ko", "zh"];

pub fn known(code: &str) -> Option<&'static str> {
    LANGS.into_iter().find(|l| *l == code)
}

/// Theo bộ chữ: chỉ cần một chữ riêng của ngôn ngữ đó. Kana xét trước Hán tự vì tiếng Nhật dùng cả hai.
pub fn by_script(s: &str) -> Option<&'static str> {
    let has = |f: fn(u32) -> bool| s.chars().any(|c| f(c as u32));
    if has(|c| matches!(c, 0xAC00..=0xD7A3 | 0x1100..=0x11FF | 0x3131..=0x318E)) {
        Some("ko")
    } else if has(|c| matches!(c, 0x3041..=0x30FA | 0x30FC..=0x30FF)) {
        Some("ja")
    } else if has(|c| matches!(c, 0x4E00..=0x9FFF | 0x3400..=0x4DBF)) {
        Some("zh")
    } else if has(|c| matches!(c, 0x0400..=0x04FF)) {
        Some("ru")
    } else if has(|c| matches!(c, 0x0E00..=0x0E7F)) {
        Some("th")
    } else {
        None
    }
}

/// Ngôn ngữ của một whisper hỏi mua: theo bộ chữ, chữ Latin thì theo từ mở đầu của câu.
pub fn of_whisper(msg: &str) -> Option<&'static str> {
    if let Some(l) = by_script(msg) {
        return Some(l);
    }
    let m = msg.to_lowercase();
    let any = |w: &[&str]| w.iter().any(|x| m.contains(x));
    if any(&["would like to buy", "i'd like to buy"]) {
        Some("en")
    } else if any(&["möchte", "kaufen"]) {
        Some("de")
    } else if any(&["bonjour", "souhaite", "acheter"]) {
        Some("fr")
    } else if any(&["gostaria", "olá"]) {
        Some("pt")
    } else if any(&["hola", "quisiera"]) {
        Some("es")
    } else {
        None
    }
}

/// Tên món trong whisper không phải tiếng Anh. Chỉ có mẫu đã thấy trong Client.txt thật (22/12/2026).
pub fn item_in(msg: &str) -> Option<&str> {
    let cut = |a: &str, b: &str| {
        let r = msg.split_once(a)?.1;
        let item = r.split_once(b)?.0.trim();
        (!item.is_empty() && item.chars().count() <= 120).then_some(item)
    };
    cut("我想購買 ", " 標價 ").or_else(|| cut("売っている、あなたの ", " を購入したい")).or_else(|| cut(" 리그의 ", "(을)를 구매"))
}

struct Script {
    lang: &'static str,
    wait: &'static str,
    thanks: &'static str,
    sold: &'static str,
    ask: &'static str,
    /// Thay `{item}` khi không biết tên món.
    it: &'static str,
}

const SCRIPTS: [Script; 9] = [
    Script {
        lang: "pt",
        wait: "Olá, um momento por favor, estou em um mapa.",
        thanks: "Valeu pela troca, tenha um bom dia!",
        sold: "Desculpe, {item} já foi vendido.",
        ask: "Olá, tenho interesse em {item}. Ainda está disponível?",
        it: "esse item",
    },
    Script {
        lang: "ru",
        wait: "Здравствуйте, подождите минутку, пожалуйста, я на карте.",
        thanks: "Спасибо за сделку, хорошего дня!",
        sold: "Извините, {item} уже продано.",
        ask: "Здравствуйте, меня интересует {item}. Ещё продаётся?",
        it: "это",
    },
    Script {
        lang: "th",
        wait: "สวัสดี ขอเวลาสักครู่นะ กำลังเล่นแมพอยู่",
        thanks: "ขอบคุณสำหรับการเทรด ขอให้เป็นวันที่ดี!",
        sold: "ขอโทษด้วย {item} ขายไปแล้ว",
        ask: "สวัสดี สนใจ {item} ยังมีอยู่ไหม",
        it: "ไอเทมชิ้นนั้น",
    },
    Script {
        lang: "de",
        wait: "Hi, einen Moment bitte, ich bin gerade in einer Map.",
        thanks: "Danke für den Handel, schönen Tag noch!",
        sold: "Sorry, {item} ist leider schon verkauft.",
        ask: "Hi, ich interessiere mich für {item}. Ist es noch zu haben?",
        it: "das Item",
    },
    Script {
        lang: "fr",
        wait: "Bonjour, un instant s'il te plaît, je suis dans une map.",
        thanks: "Merci pour l'échange, bonne journée !",
        sold: "Pardon, {item} est déjà vendu.",
        ask: "Bonjour, {item} m'intéresse. C'est toujours disponible ?",
        it: "cet objet",
    },
    Script {
        lang: "es",
        wait: "Hola, un momento por favor, estoy en un mapa.",
        thanks: "¡Gracias por el intercambio, que tengas un buen día!",
        sold: "Lo siento, {item} ya está vendido.",
        ask: "Hola, me interesa {item}. ¿Sigue disponible?",
        it: "ese objeto",
    },
    Script {
        lang: "ja",
        wait: "こんにちは、今マップ中なので少々お待ちください。",
        thanks: "取引ありがとうございました。良い一日を！",
        sold: "すみません、{item} はもう売れてしまいました。",
        ask: "こんにちは、{item} に興味があります。まだ購入できますか？",
        it: "そのアイテム",
    },
    Script {
        lang: "ko",
        wait: "안녕하세요, 지금 맵을 돌고 있으니 잠시만 기다려 주세요.",
        thanks: "거래 감사합니다. 좋은 하루 되세요!",
        sold: "죄송합니다, {item}은(는) 이미 판매되었습니다.",
        ask: "안녕하세요, {item} 아직 판매 중인가요? 구매하고 싶습니다.",
        it: "그 아이템",
    },
    Script {
        lang: "zh",
        wait: "你好，我正在打地圖，請稍等一下。",
        thanks: "謝謝你的交易，祝你有美好的一天！",
        sold: "抱歉，{item} 已經賣掉了。",
        ask: "你好，我想買你的 {item}，請問還在嗎？",
        it: "那件物品",
    },
];

/// (câu mẫu, chữ thay cho món chưa biết tên). Tiếng Anh lấy câu người dùng sửa trong Cài đặt.
pub fn template<'a>(action: &str, lang: &str, english: &'a TradeMessages) -> Option<(&'a str, &'static str)> {
    let s = SCRIPTS.iter().find(|s| s.lang == lang);
    let text = match (action, s) {
        ("wait", Some(s)) => s.wait,
        ("thanks", Some(s)) => s.thanks,
        ("sold", Some(s)) => s.sold,
        ("ask", Some(s)) => s.ask,
        ("wait", None) => &english.wait,
        ("thanks", None) => &english.thanks,
        ("sold", None) => &english.sold,
        ("ask", None) => &english.ask,
        _ => return None,
    };
    Some((text, s.map_or("that item", |s| s.it)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whisper_language() {
        for (msg, want) in [
            ("Hi, I would like to buy your Gold Ring listed for 5 exalted in Standard", Some("en")),
            ("你好，我想購買 Gold Ring 標價 5 exalted 在 Standard", Some("zh")),
            ("こんにちは、Standard リーグで 5 exalted で売っている、あなたの Gold Ring を購入したいです", Some("ja")),
            ("안녕하세요, 5 regal(으)로 올려놓은 Standard 리그의 Gold Ring(을)를 구매하고 싶습니다", Some("ko")),
            ("Здравствуйте, хочу купить у вас Gold Ring за 5 exalted в лиге Standard", Some("ru")),
            ("Bonjour, je souhaiterais t'acheter Gold Ring pour 5 exalted dans la ligue Standard", Some("fr")),
            ("thx", None),
        ] {
            assert_eq!(of_whisper(msg), want, "{msg}");
        }
        assert_eq!(by_script("Người_Việt"), None);
        assert_eq!(by_script("홍길동"), Some("ko"));
    }

    #[test]
    fn item_from_foreign_whisper() {
        for msg in [
            "你好，我想購買 Dread Band, Gold Ring 標價 5 exalted 在 Standard (倉庫頁 \"a\"; 位置: 左 1, 上 2)",
            "こんにちは、Standard リーグで 5 exalted で売っている、あなたの Dread Band, Gold Ring を購入したいです",
            "안녕하세요, 5 regal(으)로 올려놓은 Standard 리그의 Dread Band, Gold Ring(을)를 구매하고 싶습니다",
        ] {
            assert_eq!(item_in(msg), Some("Dread Band, Gold Ring"), "{msg}");
        }
        assert_eq!(item_in("Здравствуйте"), None);
    }

    #[test]
    fn every_language_has_every_sentence() {
        let en = TradeMessages::default();
        for l in LANGS {
            assert!(l == "en" || SCRIPTS.iter().any(|s| s.lang == l), "{l}");
            for a in ["wait", "thanks", "sold", "ask"] {
                let (t, it) = template(a, l, &en).unwrap();
                assert_eq!(t.contains("{item}"), a == "sold" || a == "ask", "{l} {a}");
                assert!(!it.is_empty() && !crate::chat::has_control(t) && t.chars().count() <= 200, "{l} {a}");
            }
        }
        assert!(template("invite", "en", &en).is_none());
    }
}
