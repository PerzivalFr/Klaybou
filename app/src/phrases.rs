pub struct Phrases { pub language: &'static str, pub pick_ups: &'static [&'static str], pub goodbyes: &'static [&'static str], pub hang_ups: &'static [&'static str], pub item_oks: &'static [&'static str], pub fillers: &'static [&'static str] }

pub static WRITTEN: [Phrases; 11] = [
    Phrases {
        language: "fr",
        pick_ups: &["décroche", "je décroche", "tu peux décrocher", "vas y décroche", "décroche le"],
        goodbyes: &["c'est bon", "c'est bon merci", "merci c'est bon", "ok c'est bon", "c'est bon pour moi"],
        hang_ups: &["c'est tout", "c'est tout merci", "raccroche", "tu peux raccrocher"],
        item_oks: &["l'image est bonne", "c'est bon l'image est bonne", "l'image est bonne c'est bon", "c'est bon pour l'image", "l'image est bonne merci", "ferme l'image", "tu peux fermer l'image", "enlève l'image", "tu peux enlever l'image", "c'est bon ferme l'image", "c'est bon tu peux fermer l'image", "c'est bon tu peux fermer", "tu peux fermer", "c'est bon j'ai vu", "j'ai vu", "j'ai vu l'image", "ferme le code", "tu peux fermer le code", "le code est bon", "c'est bon le code est bon"],
        fillers: &["bah", "ben", "bon", "ok", "ouais", "oui", "non", "voilà", "super", "parfait", "ah"],
    },
    Phrases {
        language: "en",
        pick_ups: &["pick up", "pick it up", "i'll pick up", "answer", "answer it", "answer the call"],
        goodbyes: &["that's it", "that's it thanks"],
        hang_ups: &["that's all", "that's all thanks", "i'm done", "we're done", "goodbye", "bye", "hang up", "you can hang up", "end the call"],
        item_oks: &["looks good", "that looks good", "it looks good", "looks good thanks", "the picture looks good", "the picture is good", "the image is good", "the code looks good", "close the picture", "close the image", "close the code", "you can close it", "close it", "got it", "got it thanks", "i've seen it"],
        fillers: &["ok", "okay", "yeah", "yes", "no", "well", "great", "perfect", "alright", "oh"],
    },
    Phrases {
        language: "de",
        pick_ups: &["geh ran", "nimm ab", "abnehmen", "annehmen", "ich gehe ran"],
        goodbyes: &["das war's", "das wars", "danke das war's", "danke das wars"],
        hang_ups: &["das ist alles", "tschüss", "leg auf", "du kannst auflegen", "auflegen", "beende den anruf"],
        item_oks: &["passt", "passt so", "alles klar", "alles gut", "sieht gut aus", "das bild ist gut", "das bild passt", "schließ das bild", "schließe das bild", "mach das bild zu", "du kannst das bild schließen", "bild schließen", "schließ den code", "schließe den code"],
        fillers: &["ok", "okay", "ja", "nein", "gut", "super", "perfekt", "na", "also"],
    },
    Phrases {
        language: "es",
        pick_ups: &["contesta", "descuelga", "responde", "contesta la llamada"],
        goodbyes: &["ya está", "ya está gracias"],
        hang_ups: &["eso es todo", "eso es todo gracias", "es todo", "cuelga", "puedes colgar", "adiós", "termina la llamada"],
        item_oks: &["está bien", "se ve bien", "la imagen está bien", "cierra la imagen", "puedes cerrar la imagen", "puedes cerrarla", "quita la imagen", "cierra el código", "ya la vi", "ya la he visto"],
        fillers: &["ok", "vale", "sí", "no", "bueno", "bien", "perfecto", "genial"],
    },
    Phrases {
        language: "it",
        pick_ups: &["rispondi", "rispondi alla chiamata", "accetta"],
        goodbyes: &["basta così", "basta così grazie"],
        hang_ups: &["è tutto", "è tutto grazie", "riattacca", "puoi riattaccare", "chiudi la chiamata"],
        item_oks: &["va bene", "va bene così", "l'immagine va bene", "chiudi l'immagine", "puoi chiudere l'immagine", "togli l'immagine", "puoi chiudere", "chiudi il codice", "ho visto"],
        fillers: &["ok", "sì", "no", "bene", "perfetto", "ecco", "beh"],
    },
    Phrases {
        language: "pt",
        pick_ups: &["atende", "pode atender", "atende a chamada"],
        goodbyes: &["é isso", "é isso obrigado", "é isso obrigada"],
        hang_ups: &["é só isso", "é só isso obrigado", "é só isso obrigada", "só isso", "pode desligar", "desliga", "tchau", "encerra a chamada"],
        item_oks: &["está bom", "tá bom", "ficou bom", "a imagem está boa", "a imagem ficou boa", "fecha a imagem", "pode fechar a imagem", "pode fechar", "tira a imagem", "fecha o código", "já vi"],
        fillers: &["ok", "sim", "não", "bom", "beleza", "perfeito", "ótimo"],
    },
    Phrases {
        language: "id",
        pick_ups: &["angkat", "angkat teleponnya", "jawab"],
        goodbyes: &["sudah cukup", "cukup"],
        hang_ups: &["itu saja", "itu saja terima kasih", "tutup telepon", "tutup teleponnya", "akhiri panggilan"],
        item_oks: &["sudah bagus", "gambarnya bagus", "gambarnya sudah bagus", "tutup gambar", "tutup gambarnya", "tutup kodenya", "sudah lihat"],
        fillers: &["ok", "oke", "ya", "nah", "sip"],
    },
    Phrases {
        language: "hi",
        pick_ups: &["फोन उठाओ", "कॉल उठाओ", "उठाओ"],
        goodbyes: &["बस हो गया"],
        hang_ups: &["बस इतना ही", "कॉल काट दो", "कॉल खत्म करो", "फोन रख दो"],
        item_oks: &["ठीक है", "तस्वीर ठीक है", "फोटो ठीक है", "तस्वीर बंद करो", "इमेज बंद करो", "फोटो बंद करो", "कोड बंद करो", "देख लिया"],
        fillers: &["हाँ", "हां", "अच्छा", "ओके"],
    },
    Phrases {
        language: "ja",
        pick_ups: &["電話に出て", "出て", "応答して"],
        goodbyes: &["もういいよ", "もういいです"],
        hang_ups: &["以上です", "それだけです", "終わりです", "電話を切って", "通話を終了して", "切っていいよ"],
        item_oks: &["いいね", "大丈夫です", "画像はいいです", "画像を閉じて", "画像を閉じてください", "閉じていいよ", "閉じて", "コードを閉じて", "見ました"],
        fillers: &["はい", "うん", "オーケー", "ok"],
    },
    Phrases {
        language: "ko",
        pick_ups: &["전화 받아", "전화 받아줘", "받아줘"],
        goodbyes: &["됐어", "됐어요", "이제 됐어", "이제 됐어요"],
        hang_ups: &["끝이에요", "전화 끊어", "전화 끊어줘", "통화 종료해줘", "끊어도 돼"],
        item_oks: &["좋아", "좋아요", "괜찮아요", "이미지 닫아", "이미지 닫아줘", "사진 닫아줘", "닫아줘", "닫아도 돼", "코드 닫아줘", "봤어요"],
        fillers: &["네", "응", "그래", "오케이", "ok"],
    },
    Phrases {
        language: "zh",
        pick_ups: &["接电话", "接電話", "接听", "接聽", "接吧"],
        goodbyes: &["好了", "可以了", "没事了", "沒事了"],
        hang_ups: &["就这样", "就这样吧", "就這樣", "就這樣吧", "挂断", "掛斷", "挂电话", "掛電話", "可以挂了", "可以掛了", "挂了吧", "掛了吧"],
        item_oks: &["图片可以了", "圖片可以了", "图片没问题", "圖片沒問題", "没问题", "沒問題", "关闭图片", "關閉圖片", "关掉图片", "關掉圖片", "把图片关掉", "把圖片關掉", "关闭代码", "關閉程式碼", "看到了"],
        fillers: &["好", "好的", "嗯", "ok"],
    },
];

const COURTESIES: &str = "merci beaucoup bien bonne soirée journée nuit salut ciao bye au revoir à plus tard toi demain thanks thank you very much goodbye see later good night danke schön vielen tschüss bis dann gracias muchas adiós hasta luego grazie mille arrivederci presto obrigado obrigada muito tchau até logo terima kasih banyak dadah धन्यवाद शुक्रिया बहुत ありがとう ありがとうございます 감사합니다 고마워요 고마워 谢谢 謝謝 再见 再見";

fn mark(c: char) -> bool { matches!(c as u32, 0x300..=0x36F | 0x900..=0x903 | 0x93A..=0x94F | 0x951..=0x957 | 0x962..=0x963 | 0x3099..=0x309A) }

fn words(heard: &str) -> Vec<String> {
    heard.to_lowercase().replace('\u{2019}', "'").split(|c: char| !(c.is_alphanumeric() || c == '\'' || mark(c))).filter(|w| !w.is_empty()).map(Into::into).collect()
}

pub fn spoken(tongue: &str) -> &'static Phrases { WRITTEN.iter().find(|p| p.language == tongue).unwrap_or(&WRITTEN[1]) }

pub fn is_request(heard: &str) -> bool {
    let kept: Vec<String> = words(heard).into_iter().filter(|w| !COURTESIES.split(' ').any(|c| c == w) && !WRITTEN.iter().any(|p| p.fillers.contains(&w.as_str()))).collect();
    let dense = |w: &String| w.chars().count() >= 5 && w.chars().any(|c| c > '\u{2E80}');
    !any_goodbye(heard) && !any_item_ok(heard) && (kept.len() > 1 || kept.len() == 1 && dense(&kept[0]))
}

pub fn any_goodbye(heard: &str) -> bool { WRITTEN.iter().any(|p| p.is_goodbye(heard)) }
pub fn any_hang_up(heard: &str) -> bool { WRITTEN.iter().any(|p| p.said(heard, &[p.hang_ups])) }
pub fn any_item_ok(heard: &str) -> bool { WRITTEN.iter().any(|p| p.is_item_ok(heard)) }

impl Phrases {
    pub fn is_goodbye(&self, heard: &str) -> bool { self.said(heard, &[self.goodbyes, self.hang_ups]) }
    pub fn is_item_ok(&self, heard: &str) -> bool { self.said(heard, &[self.item_oks, self.goodbyes]) }
    pub fn is_pick_up(&self, heard: &str) -> bool { self.said(heard, &[self.pick_ups]) }

    fn said(&self, heard: &str, phrases: &[&[&str]]) -> bool {
        let words = words(heard);
        for skipped in 0..words.len() {
            let rest = words[skipped..].concat();
            if phrases.iter().any(|all| all.iter().any(|p| p.replace(' ', "") == rest)) { return true; }
            if !self.fillers.contains(&words[skipped].as_str()) { return false; }
        }
        false
    }
}
