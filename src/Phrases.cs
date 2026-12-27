using System;
using System.Globalization;
using System.Linq;
using System.Speech.Recognition;
using System.Text.RegularExpressions;

namespace Klaybou
{
    public class Phrases
    {
        public string Language;
        public string[] Goodbyes, HangUps, ItemOks, Fillers = { };

        static readonly Phrases French = new Phrases
        {
            Language = "fr",
            Goodbyes = new[] { "c'est bon", "c'est bon merci", "merci c'est bon", "ok c'est bon", "c'est bon pour moi" },
            HangUps = new[] { "c'est tout", "c'est tout merci", "raccroche", "tu peux raccrocher" },
            ItemOks = new[]
            {
                "l'image est bonne", "c'est bon l'image est bonne", "l'image est bonne c'est bon", "c'est bon pour l'image", "l'image est bonne merci",
                "ferme l'image", "tu peux fermer l'image", "enlève l'image", "tu peux enlever l'image", "c'est bon ferme l'image", "c'est bon tu peux fermer l'image",
                "c'est bon tu peux fermer", "tu peux fermer", "c'est bon j'ai vu", "j'ai vu", "j'ai vu l'image", "ferme le code", "tu peux fermer le code", "le code est bon", "c'est bon le code est bon"
            },
            Fillers = new[] { "bah", "ben", "bon", "ok", "ouais", "oui", "non", "voilà", "super", "parfait", "ah" }
        };

        static readonly Phrases English = new Phrases
        {
            Language = "en",
            Goodbyes = new[] { "that's it", "that's it thanks" },
            HangUps = new[] { "that's all", "that's all thanks", "i'm done", "we're done", "goodbye", "bye", "hang up", "you can hang up", "end the call" },
            ItemOks = new[]
            {
                "looks good", "that looks good", "it looks good", "looks good thanks", "the picture looks good", "the picture is good", "the image is good", "the code looks good",
                "close the picture", "close the image", "close the code", "you can close it", "close it", "got it", "got it thanks", "i've seen it"
            },
            Fillers = new[] { "ok", "okay", "yeah", "yes", "no", "well", "great", "perfect", "alright", "oh" }
        };

        static readonly Phrases[] Written =
        {
            French, English,
            new Phrases
            {
                Language = "de",
                Goodbyes = new[] { "das war's", "das wars", "danke das war's", "danke das wars" },
                HangUps = new[] { "das ist alles", "tschüss", "leg auf", "du kannst auflegen", "auflegen", "beende den anruf" },
                ItemOks = new[] { "passt", "passt so", "alles klar", "alles gut", "sieht gut aus", "das bild ist gut", "das bild passt", "schließ das bild", "schließe das bild", "mach das bild zu", "du kannst das bild schließen", "bild schließen", "schließ den code", "schließe den code" },
                Fillers = new[] { "ok", "okay", "ja", "nein", "gut", "super", "perfekt", "na", "also" }
            },
            new Phrases
            {
                Language = "es",
                Goodbyes = new[] { "ya está", "ya está gracias" },
                HangUps = new[] { "eso es todo", "eso es todo gracias", "es todo", "cuelga", "puedes colgar", "adiós", "termina la llamada" },
                ItemOks = new[] { "está bien", "se ve bien", "la imagen está bien", "cierra la imagen", "puedes cerrar la imagen", "puedes cerrarla", "quita la imagen", "cierra el código", "ya la vi", "ya la he visto" },
                Fillers = new[] { "ok", "vale", "sí", "no", "bueno", "bien", "perfecto", "genial" }
            },
            new Phrases
            {
                Language = "it",
                Goodbyes = new[] { "basta così", "basta così grazie" },
                HangUps = new[] { "è tutto", "è tutto grazie", "riattacca", "puoi riattaccare", "chiudi la chiamata" },
                ItemOks = new[] { "va bene", "va bene così", "l'immagine va bene", "chiudi l'immagine", "puoi chiudere l'immagine", "togli l'immagine", "puoi chiudere", "chiudi il codice", "ho visto" },
                Fillers = new[] { "ok", "sì", "no", "bene", "perfetto", "ecco", "beh" }
            },
            new Phrases
            {
                Language = "pt",
                Goodbyes = new[] { "é isso", "é isso obrigado", "é isso obrigada" },
                HangUps = new[] { "é só isso", "é só isso obrigado", "é só isso obrigada", "só isso", "pode desligar", "desliga", "tchau", "encerra a chamada" },
                ItemOks = new[] { "está bom", "tá bom", "ficou bom", "a imagem está boa", "a imagem ficou boa", "fecha a imagem", "pode fechar a imagem", "pode fechar", "tira a imagem", "fecha o código", "já vi" },
                Fillers = new[] { "ok", "sim", "não", "bom", "beleza", "perfeito", "ótimo" }
            },
            new Phrases
            {
                Language = "id",
                Goodbyes = new[] { "sudah cukup", "cukup" },
                HangUps = new[] { "itu saja", "itu saja terima kasih", "tutup telepon", "tutup teleponnya", "akhiri panggilan" },
                ItemOks = new[] { "sudah bagus", "gambarnya bagus", "gambarnya sudah bagus", "tutup gambar", "tutup gambarnya", "tutup kodenya", "sudah lihat" },
                Fillers = new[] { "ok", "oke", "ya", "nah", "sip" }
            },
            new Phrases
            {
                Language = "hi",
                Goodbyes = new[] { "बस हो गया" },
                HangUps = new[] { "बस इतना ही", "कॉल काट दो", "कॉल खत्म करो", "फोन रख दो" },
                ItemOks = new[] { "ठीक है", "तस्वीर ठीक है", "फोटो ठीक है", "तस्वीर बंद करो", "इमेज बंद करो", "फोटो बंद करो", "कोड बंद करो", "देख लिया" },
                Fillers = new[] { "हाँ", "हां", "अच्छा", "ओके" }
            },
            new Phrases
            {
                Language = "ja",
                Goodbyes = new[] { "もういいよ", "もういいです" },
                HangUps = new[] { "以上です", "それだけです", "終わりです", "電話を切って", "通話を終了して", "切っていいよ" },
                ItemOks = new[] { "いいね", "大丈夫です", "画像はいいです", "画像を閉じて", "画像を閉じてください", "閉じていいよ", "閉じて", "コードを閉じて", "見ました" },
                Fillers = new[] { "はい", "うん", "オーケー", "ok" }
            },
            new Phrases
            {
                Language = "ko",
                Goodbyes = new[] { "됐어", "됐어요", "이제 됐어", "이제 됐어요" },
                HangUps = new[] { "끝이에요", "전화 끊어", "전화 끊어줘", "통화 종료해줘", "끊어도 돼" },
                ItemOks = new[] { "좋아", "좋아요", "괜찮아요", "이미지 닫아", "이미지 닫아줘", "사진 닫아줘", "닫아줘", "닫아도 돼", "코드 닫아줘", "봤어요" },
                Fillers = new[] { "네", "응", "그래", "오케이", "ok" }
            },
            new Phrases
            {
                Language = "zh",
                Goodbyes = new[] { "好了", "可以了", "没事了", "沒事了" },
                HangUps = new[] { "就这样", "就这样吧", "就這樣", "就這樣吧", "挂断", "掛斷", "挂电话", "掛電話", "可以挂了", "可以掛了", "挂了吧", "掛了吧" },
                ItemOks = new[] { "图片可以了", "圖片可以了", "图片没问题", "圖片沒問題", "没问题", "沒問題", "关闭图片", "關閉圖片", "关掉图片", "關掉圖片", "把图片关掉", "把圖片關掉", "关闭代码", "關閉程式碼", "看到了" },
                Fillers = new[] { "好", "好的", "嗯", "ok" }
            }
        };

        public static Phrases Spoken { get { return Written.First(p => p.Language == Say.Language); } }

        static readonly string[] Courtesies = "merci beaucoup bien bonne soirée journée nuit salut ciao bye au revoir à plus tard toi demain thanks thank you very much goodbye see later good night danke schön vielen tschüss bis dann gracias muchas adiós hasta luego grazie mille arrivederci presto obrigado obrigada muito tchau até logo terima kasih banyak dadah धन्यवाद शुक्रिया बहुत ありがとう ありがとうございます 감사합니다 고마워요 고마워 谢谢 謝謝 再见 再見".Split(' ');
        const int UnspacedRequest = 5;

        // « C'est bon… vas-y, push » : une demande dite juste après annule l'au revoir, un simple merci non.
        public static bool IsRequest(string heard)
        {
            var words = Words(heard).Where(w => !Courtesies.Contains(w) && !Written.Any(p => p.Fillers.Contains(w))).ToArray();
            return !AnyGoodbye(heard) && !AnyItemOk(heard) && (words.Length > 1 || words.Length == 1 && words[0].Length >= UnspacedRequest && words[0].Any(c => c > '\u2E80'));
        }

        static string[] Words(string heard) { return Regex.Replace(heard.ToLowerInvariant().Replace('’', '\''), @"[^\p{L}\p{M}\p{N}']+", " ").Split(new[] { ' ' }, StringSplitOptions.RemoveEmptyEntries); }

        public static bool AnyGoodbye(string heard) { return Written.Any(p => p.IsGoodbye(heard)); }

        public static bool AnyHangUp(string heard) { return Written.Any(p => p.Said(heard, p.HangUps)); }

        public static bool AnyItemOk(string heard) { return Written.Any(p => p.IsItemOk(heard)); }

        public bool IsGoodbye(string heard) { return Said(heard, Goodbyes.Concat(HangUps).ToArray()); }

        public bool IsItemOk(string heard) { return Said(heard, ItemOks.Concat(Goodbyes).ToArray()); }

        bool Said(string heard, string[] phrases)
        {
            var words = Words(heard);
            for (var skipped = 0; skipped < words.Length; skipped++)
            {
                var rest = string.Concat(words.Skip(skipped));
                if (phrases.Any(p => p.Replace(" ", "") == rest)) return true;
                if (!Fillers.Contains(words[skipped])) return false;
            }
            return false;
        }

        public RecognizerInfo Recognizer()
        {
            return SpeechRecognitionEngine.InstalledRecognizers().FirstOrDefault(r => r.Culture.TwoLetterISOLanguageName == Language);
        }

        public GrammarBuilder Commands(CultureInfo culture)
        {
            var phrase = new GrammarBuilder { Culture = culture };
            phrase.Append(new Choices(Fillers), 0, 2);
            phrase.Append(new Choices(Goodbyes.Concat(HangUps).Concat(ItemOks).ToArray()));
            return phrase;
        }
    }
}
