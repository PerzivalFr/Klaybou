type Names = (&'static str, &'static str, &'static str, &'static str, &'static str);

const NAMES: [Names; 11] = [
    ("en", "January|February|March|April|May|June|July|August|September|October|November|December", "Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec", "Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday", "Mon|Tue|Wed|Thu|Fri|Sat|Sun"),
    ("fr", "janvier|février|mars|avril|mai|juin|juillet|août|septembre|octobre|novembre|décembre", "janv.|févr.|mars|avr.|mai|juin|juil.|août|sept.|oct.|nov.|déc.", "lundi|mardi|mercredi|jeudi|vendredi|samedi|dimanche", "lun.|mar.|mer.|jeu.|ven.|sam.|dim."),
    ("de", "Januar|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember", "Jan|Feb|Mrz|Apr|Mai|Jun|Jul|Aug|Sep|Okt|Nov|Dez", "Montag|Dienstag|Mittwoch|Donnerstag|Freitag|Samstag|Sonntag", "Mo|Di|Mi|Do|Fr|Sa|So"),
    ("es", "enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre", "ene.|feb.|mar.|abr.|may.|jun.|jul.|ago.|sep.|oct.|nov.|dic.", "lunes|martes|miércoles|jueves|viernes|sábado|domingo", "lu.|ma.|mi.|ju.|vi.|sá.|do."),
    ("it", "gennaio|febbraio|marzo|aprile|maggio|giugno|luglio|agosto|settembre|ottobre|novembre|dicembre", "gen|feb|mar|apr|mag|giu|lug|ago|set|ott|nov|dic", "lunedì|martedì|mercoledì|giovedì|venerdì|sabato|domenica", "lun|mar|mer|gio|ven|sab|dom"),
    ("pt", "janeiro|fevereiro|março|abril|maio|junho|julho|agosto|setembro|outubro|novembro|dezembro", "jan|fev|mar|abr|mai|jun|jul|ago|set|out|nov|dez", "segunda-feira|terça-feira|quarta-feira|quinta-feira|sexta-feira|sábado|domingo", "seg|ter|qua|qui|sex|sáb|dom"),
    ("id", "Januari|Februari|Maret|April|Mei|Juni|Juli|Agustus|September|Oktober|November|Desember", "Jan|Feb|Mar|Apr|Mei|Jun|Jul|Agu|Sep|Okt|Nov|Des", "Senin|Selasa|Rabu|Kamis|Jumat|Sabtu|Minggu", "Sen|Sel|Rab|Kam|Jum|Sab|Min"),
    ("hi", "जनवरी|फरवरी|मार्च|अप्रैल|मई|जून|जुलाई|अगस्त|सितम्बर|अक्तूबर|नवम्बर|दिसम्बर", "जनवरी|फरवरी|मार्च|अप्रैल|मई|जून|जुलाई|अगस्त|सितम्बर|अक्तूबर|नवम्बर|दिसम्बर", "सोमवार|मंगलवार|बुधवार|गुरुवार|शुक्रवार|शनिवार|रविवार", "सोम.|मंगल.|बुध.|गुरु.|शुक्र.|शनि.|रवि."),
    ("ja", "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月", "1|2|3|4|5|6|7|8|9|10|11|12", "月曜日|火曜日|水曜日|木曜日|金曜日|土曜日|日曜日", "月|火|水|木|金|土|日"),
    ("ko", "1월|2월|3월|4월|5월|6월|7월|8월|9월|10월|11월|12월", "1|2|3|4|5|6|7|8|9|10|11|12", "월요일|화요일|수요일|목요일|금요일|토요일|일요일", "월|화|수|목|금|토|일"),
    ("zh", "一月|二月|三月|四月|五月|六月|七月|八月|九月|十月|十一月|十二月", "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月", "星期一|星期二|星期三|星期四|星期五|星期六|星期日", "周一|周二|周三|周四|周五|周六|周日"),
];

fn weekday(y: i32, m: u32, d: u32) -> usize { (crate::dates::day_of(y, m, d) + 2).rem_euclid(7) as usize }

pub fn written(y: i32, m: u32, d: u32, pattern: &str, tongue: &str) -> String {
    let (_, months, short_months, days, short_days) = NAMES.iter().find(|n| n.0 == tongue).unwrap_or(&NAMES[0]);
    let pick = |names: &str, i: usize| names.split('|').nth(i).unwrap_or("").to_string();
    let (month, day) = (m as usize - 1, weekday(y, m, d));
    let signs: Vec<char> = pattern.chars().collect();
    let (mut out, mut i, mut quoted) = (String::new(), 0, false);
    while i < signs.len() {
        let sign = signs[i];
        if sign == '\'' {
            let doubled = quoted && signs.get(i + 1) == Some(&'\'');
            if doubled { out.push(sign); i += 1; } else { quoted = !quoted; }
            i += 1;
            continue;
        }
        let run = if quoted { 1 } else { signs[i..].iter().take_while(|c| **c == sign).count() };
        match (quoted, sign, run) {
            (false, 'd', 1) => out += &d.to_string(),
            (false, 'd', 2) => out += &format!("{d:02}"),
            (false, 'd', 3) => out += &pick(short_days, day),
            (false, 'd', _) => out += &pick(days, day),
            (false, 'M', 1) => out += &m.to_string(),
            (false, 'M', 2) => out += &format!("{m:02}"),
            (false, 'M', 3) => out += &pick(short_months, month),
            (false, 'M', _) => out += &pick(months, month),
            (false, 'y', 1) => out += &(y % 100).to_string(),
            (false, 'y', 2) => out += &format!("{:02}", y % 100),
            (false, 'y', _) => out += &format!("{y:04}"),
            _ => out.extend(&signs[i..i + run]),
        }
        i += run;
    }
    out
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn writes_dates_like_windows() {
        let patterns = [
            "d MMMM yyyy", "d MMMM", "MMMM yyyy", "MMMM d", "MMMM d, yyyy", "d. MMMM", "d. MMMM yyyy", "d 'de' MMMM", "d 'de' MMMM 'de' yyyy", "MMMM 'de' yyyy",
            "M月d日", "yyyy年M月d日", "yyyy年M月", "M월 d일", "yyyy년 M월 d일", "yyyy년 M월", "ddd", "dddd", "ddd d MMM", "dd/MM/yy", "d 'o''clock' y", "yyyy-MM-dd",
        ];
        for (tongue, ..) in super::NAMES {
            for month in 1..=12 { for day in [1, 2, 3, 4, 5, 9, 10, 28] { for year in [2009, 2026] { for pattern in patterns {
                assert_eq!(super::written(year, month, day, pattern, tongue), crate::clock::written(year, month, day, pattern, tongue), "{tongue} {pattern} {year}-{month}-{day}");
            } } } }
        }
    }
}
