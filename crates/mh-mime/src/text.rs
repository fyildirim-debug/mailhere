//! Düz metin yardımcıları: HTML → metin, önizleme, konu sadeleştirme.

use std::collections::HashSet;

use crate::prescan::{canonicalize, decode_entities_into, strip_tags};

/// Önizleme uzunluğu (karakter).
pub const SNIPPET_LEN: usize = 200;

/// Blok öğelerinin önüne satır sonu koyar; böylece etiketler silinince
/// paragraflar birbirine yapışmaz.
fn insert_breaks(html: &str) -> String {
    const BLOCKS: &[&str] = &[
        "br",
        "p",
        "/p",
        "div",
        "/div",
        "tr",
        "/tr",
        "li",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "/h1",
        "/h2",
        "/h3",
        "/h4",
        "/h5",
        "/h6",
        "table",
        "/table",
        "blockquote",
        "/blockquote",
        "hr",
        "ul",
        "/ul",
        "ol",
        "/ol",
        "pre",
        "/pre",
    ];
    let mut out = String::with_capacity(html.len() + html.len() / 16);
    let bytes = html.as_bytes();
    let mut last = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let rest = &html[i + 1..];
            let name_len = rest
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'/')
                .count();
            let name = &rest[..name_len];
            if BLOCKS.iter().any(|b| b.eq_ignore_ascii_case(name)) {
                out.push_str(&html[last..i]);
                out.push('\n');
                last = i;
            }
        }
        i += 1;
    }
    out.push_str(&html[last..]);
    out
}

/// html5ever'ın metin kaçışlarını geri çevirir.
fn unescape_serialized(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", "\u{a0}")
        .replace("&amp;", "&")
}

/// html5ever'la düz metne çevrilecek en büyük HTML (bayt). Önizleme ve arama
/// dizini için ilk ~64 bin karakter yeter; daha büyüğü doğrusal yedek yoldan
/// geçer.
pub const TEXT_HTML_LIMIT: usize = 256 * 1024;

/// HTML'i okunabilir düz metne çevirir (betik ve stil içeriği atılır).
///
/// Çok büyük ya da çok derin iç içe HTML html5ever'da karesel süre alır; o
/// durumda etiketler doğrusal olarak atılır.
pub fn html_to_text(html: &str) -> String {
    let canon = (html.len() <= TEXT_HTML_LIMIT)
        .then(|| canonicalize(&insert_breaks(html)))
        .flatten();
    let Some(canon) = canon else {
        return tidy_lines(&strip_tags(html));
    };
    let drop: HashSet<&str> = ["script", "style", "title", "noscript", "template", "head"]
        .into_iter()
        .collect();
    let cleaned = ammonia::Builder::empty()
        .clean_content_tags(drop)
        .clean(&canon)
        .to_string();
    tidy_lines(&unescape_serialized(&cleaned))
}

/// Satır sonlarını korur, satır içi boşlukları sadeleştirir, ardışık boş
/// satırları teke indirir.
pub fn tidy_lines(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut blank = 0;
    for line in text.lines() {
        let line = collapse_ws(line);
        if line.is_empty() {
            blank += 1;
            continue;
        }
        if !out.is_empty() {
            out.push_str(if blank > 0 { "\n\n" } else { "\n" });
        }
        blank = 0;
        out.push_str(&line);
    }
    out
}

/// Tüm boşluk dizilerini tek boşluğa indirir ve kırpar.
pub fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for word in s.split(|c: char| c.is_whitespace()) {
        if word.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// Yön değiştiren biçim karakterleri (U+202A–U+202E, U+2066–U+2069): adın
/// görünüşünü ters çevirip yanıltabilir.
fn is_bidi_control(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Görünen adı (ör. `"Ayşe Demir" <ayse@...>`) temizler: CR, LF, sekme ve
/// diğer denetim karakterleri ile yön değiştiren karakterler boşluğa çevrilir,
/// boşluklar sadeleşir. Kodlanmış sözcükten (`=?utf-8?b?...?=`) çözülen ad
/// satır sonu içerebilir; yanıtlarken başlığa olduğu gibi yazılamaz.
pub fn clean_display_name(s: &str) -> String {
    let spaced: String = s
        .chars()
        .map(|c| {
            if c.is_control() || is_bidi_control(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    collapse_ws(&spaced)
}

/// Metin aslında HTML kaynağı mı? Düz metin bölümüne HTML koyan göndericiler
/// için: baştaki boşluk ve BOM atıldıktan sonra `<` ile başlayan ve ilk
/// kilobaytında belge ya da yaygın blok etiketi geçen metin HTML sayılır.
/// `<ayse@ornek.com> yazdı:` gibi düz metinler HTML sayılmaz.
pub fn looks_like_html(text: &str) -> bool {
    let head = text.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if !head.starts_with('<') {
        return false;
    }
    let end = head.char_indices().nth(1024).map_or(head.len(), |(i, _)| i);
    let lower = head[..end].to_ascii_lowercase();
    const MARKERS: &[&str] = &[
        "<!doctype",
        "<html",
        "<head",
        "<body",
        "<meta ",
        "<table",
        "</div>",
        "</p>",
        "</td>",
        "<br>",
        "<br/>",
        "<br />",
    ];
    MARKERS.iter().any(|m| lower.contains(m))
}

/// Sızıntı aranan baş kısım (karakter): stil artığı ve ham etiketler metnin
/// başında durur.
const LEAK_SCAN: usize = 16 * 1024;
/// Bir stil kuralının en uzun gövdesi (karakter); daha uzunu kural sayılmaz.
const CSS_BLOCK_MAX: usize = 4000;
/// Baştaki stil kuralları arasındaki en uzun artık (başlık, Office ayarı).
const CSS_HEAD_GAP: usize = 160;

/// Metindeki stil kuralı: `seçici { özellik: değer; … }` (bayt aralığı ve
/// bildirim sayısı).
struct CssBlock {
    start: usize,
    end: usize,
    decls: usize,
}

/// `özellik: değer` biçiminde bir stil bildirimi mi. JSON (`"ad": 1`) ve
/// şablon değişkeni (`{{ad}}`) bildirim sayılmaz.
fn is_css_decl(part: &str) -> bool {
    let Some((prop, value)) = part.split_once(':') else {
        return false;
    };
    let prop = prop.trim();
    !prop.is_empty()
        && prop.len() <= 40
        && prop.chars().all(|c| c.is_ascii_alphabetic() || c == '-')
        && !value.trim().is_empty()
}

/// Metindeki stil kurallarını sırayla bulur. İç içe ayraç (`@media { … }`)
/// tek kural sayılır.
fn css_blocks(s: &str) -> Vec<CssBlock> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(open) = s[i..].find('{').map(|p| p + i) {
        let mut depth = 0usize;
        let mut close = None;
        for (k, &b) in bytes[open..].iter().enumerate().take(CSS_BLOCK_MAX) {
            match b {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(open + k);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(close) = close else {
            i = open + 1;
            continue;
        };
        let inner = &s[open + 1..close];
        let decls = inner
            .split([';', '{', '}'])
            .filter(|p| is_css_decl(p))
            .count();
        if decls > 0 {
            out.push(CssBlock {
                start: open,
                end: close + 1,
                decls,
            });
        }
        i = close + 1;
    }
    out
}

/// Metnin başına sızmış stil kurallarının bittiği yer (bayt). Birbirine yakın
/// en az iki kural ya da çok bildirimli tek kural artık sayılır; olağan metinde
/// geçen tek kısa kural (`body { margin: 0; }`) sayılmaz.
fn css_head_end(s: &str) -> Option<usize> {
    let blocks = css_blocks(s);
    let first = blocks.first()?;
    if first.start > CSS_HEAD_GAP {
        return None;
    }
    let mut end = first.end;
    let mut count = 1;
    let mut decls = first.decls;
    for b in &blocks[1..] {
        if b.start.saturating_sub(end) > CSS_HEAD_GAP {
            break;
        }
        end = b.end;
        count += 1;
        decls += b.decls;
    }
    (count >= 2 || decls >= 3).then_some(end)
}

/// Metnin ilk `max` karakteri (bayt sınırı karakter sınırına çekilir).
fn head_chars(s: &str, max: usize) -> &str {
    match s.char_indices().nth(max) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

/// Düz metne işaretleme sızmış mı: bazı göndericiler postanın düz metin
/// seçeneğini HTML'den özensizce üretir; başlık ve stil kuralları ya da ham
/// tablo etiketleri metnin içinde kalır. Böyle bir bölüm okunacak metin
/// değildir; HTML seçeneği varsa o kullanılır ([`crate::parse`]).
pub fn has_markup_leak(text: &str) -> bool {
    let head = head_chars(text, LEAK_SCAN);
    if css_head_end(head_chars(head, PREVIEW_SCAN)).is_some() {
        return true;
    }
    const TAGS: &[&str] = &[
        "<td", "</td>", "<tr", "</tr>", "<table", "</table>", "<div", "</div>", "<span", "<style",
        "<tbody", "<p ", "</p>",
    ];
    let lower = head.to_ascii_lowercase();
    TAGS.iter().map(|t| lower.matches(t).count()).sum::<usize>() >= 3
}

/// Liste satırında gösterilen önizleme: alıntı satırları atlanır, boşluklar
/// sadeleşir, ~200 karakterde kelime sınırından kesilir. HTML kaynağı verilirse
/// (ör. sunucunun hazırladığı önizleme) önce metne çevrilir; başa sızmış stil
/// kuralları atılır.
pub fn snippet(text: &str) -> String {
    if looks_like_html(text) {
        return snippet(&html_to_text(text));
    }
    // Başa sızmış stil kuralları (ve aralarındaki başlık artığı) okunmaz.
    let scan = head_chars(text, PREVIEW_SCAN);
    let text = match css_head_end(scan) {
        Some(end) => &text[end..],
        None => text,
    };
    let mut body: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('>'))
        .collect();
    cut_at_reply_header(&mut body);
    let flat = clean_preview(&body.join(" "));
    // Geriye yalnız noktalama kaldıysa (kesilmiş bağlantının ayracı) boş kalır.
    if !flat.chars().any(char::is_alphanumeric) {
        return String::new();
    }
    truncate_words(&flat, SNIPPET_LEN)
}

/// Alıntının üstündeki yanıt başlığı kaç satır tutuyor (0: başlık değil).
/// Tanınanlar: `On … wrote:` (uzun başlıkta `wrote:` alt satıra iner),
/// `… tarihinde şunu yazdı:` ve `-----Original Message-----` ayracı.
fn reply_header_len(lines: &[&str], i: usize) -> usize {
    let line = lines[i];
    let lower = line.to_lowercase();
    if line.starts_with("---")
        && (lower.contains("original message") || lower.contains("özgün ileti"))
    {
        return 1;
    }
    if lower.contains("tarihinde")
        && (lower.ends_with("şunu yazdı:") || lower.ends_with("tarihinde yazdı:"))
    {
        return 1;
    }
    if line.starts_with("On ") {
        if lower.ends_with("wrote:") {
            return 1;
        }
        if lines
            .get(i + 1)
            .is_some_and(|n| n.eq_ignore_ascii_case("wrote:"))
        {
            return 2;
        }
    }
    0
}

/// Önizleme yanıt başlığında biter: altı alıntıdır. Başlıktan önce metin
/// yoksa (alta yazılmış yanıt, yalnız iletilmiş posta) başlık satırı atılır,
/// devamı kalır.
fn cut_at_reply_header(lines: &mut Vec<&str>) {
    let Some((i, len)) = (0..lines.len()).find_map(|i| match reply_header_len(lines, i) {
        0 => None,
        len => Some((i, len)),
    }) else {
        return;
    };
    if lines[..i].iter().any(|l| !l.is_empty()) {
        lines.truncate(i);
    } else {
        lines.drain(i..i + len);
    }
}

/// Ayraç çizgisi: yalnız çizgi karakterlerinden oluşan, en az üç karakterlik
/// sözcük (`=====`, `-----`, `_____`, `***`).
fn is_separator(word: &str) -> bool {
    word.chars().count() >= 3
        && word
            .chars()
            .all(|c| matches!(c, '=' | '-' | '_' | '*' | '~' | '#' | '—' | '–' | '·' | '•'))
}

/// Düz metin seçeneğindeki görsel yer tutucularını atar: `[image: Logo]`,
/// `[cid:image001.png@…]`.
fn strip_image_marks(s: &str) -> String {
    const MAX: usize = 120;
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        let tail = &rest[i..];
        let head = head_chars(tail, 8).to_ascii_lowercase();
        let end = (head.starts_with("[image:") || head.starts_with("[cid:"))
            .then(|| tail.find(']'))
            .flatten()
            .filter(|&e| e <= MAX);
        match end {
            Some(e) => {
                out.push_str(&rest[..i]);
                rest = &tail[e + 1..];
            }
            None => {
                out.push_str(&rest[..=i]);
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Markdown bağlantısının yalnız metnini bırakır: `[metin](https://…)` → `metin`.
fn strip_markdown_links(s: &str) -> String {
    const MAX: usize = 300;
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(mid) = rest.find("](") {
        let target = &rest[mid + 2..];
        let open = rest[..mid].rfind('[');
        let close = target.find(')').filter(|&c| c <= 2000);
        match (open, close) {
            (Some(open), Some(close)) if mid - open <= MAX && is_link(target) => {
                out.push_str(&rest[..open]);
                out.push_str(&rest[open + 1..mid]);
                rest = &target[close + 1..];
            }
            _ => {
                out.push_str(&rest[..mid + 2]);
                rest = target;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Önizlemede okunmayan parçaları atar: sızmış HTML varlıkları, görsel yer
/// tutucuları, ayraç çizgileri, bültenlerin görünmez dolgu karakterleri, doldurulmamış şablon değişkenleri (`{PREHEADER}`,
/// `{{ad}}`, `*|MC_PREVIEW_TEXT|*`, `%%preheader%%`), bağlantılar ve
/// bağlantıdan geriye kalan boş ayraçlar. Boşluklar sadeleşir.
fn clean_preview(s: &str) -> String {
    // Önizleme en çok ~200 karakter; gövdenin başı yeter. Büyük gövdede
    // temizlik doğrusal kalsın.
    let scanned = head_chars(s, PREVIEW_SCAN);
    // Düz metin seçeneğine sızmış HTML varlıkları (`&nbsp;`, `&amp;`) çözülür.
    let decoded = if scanned.contains('&') {
        let mut d = String::with_capacity(scanned.len());
        decode_entities_into(&mut d, scanned);
        d
    } else {
        scanned.to_owned()
    };
    let visible: String = decoded.chars().filter(|&c| !is_invisible(c)).collect();
    let visible = strip_markdown_links(&strip_image_marks(&visible));
    let mut t = strip_between(&visible, "{{", "}}", |_| true);
    t = strip_between(&t, "{%", "%}", |_| true);
    // Birleştirme etiketleri tek sözcüktür: "CPU %%95, bellek %%80" gibi
    // metnin arası silinmesin.
    t = strip_between(&t, "*|", "|*", is_merge_tag);
    t = strip_between(&t, "%%", "%%", is_merge_tag);
    let words: Vec<&str> = t
        .split_whitespace()
        .filter(|w| !is_link(w) && !is_template_token(w) && !is_separator(w))
        .collect();
    // Bağlantı atılınca `( )`, `< >`, `[ ]` kalır; yalnız boş ayraç çiftleri gider.
    let mut kept: Vec<&str> = Vec::with_capacity(words.len());
    for w in words {
        if is_empty_brackets(w) {
            continue;
        }
        if let Some(&prev) = kept.last() {
            if closes(prev, w) {
                kept.pop();
                continue;
            }
        }
        kept.push(w);
    }
    // Atılan değişkenden sonra yalnız kalan noktalama öncekine yapışır ("Merhaba ,").
    let mut out = String::with_capacity(t.len());
    for w in kept {
        let punct = w
            .chars()
            .all(|c| matches!(c, ',' | '.' | ';' | ':' | '!' | '?'));
        if !out.is_empty() && !punct {
            out.push(' ');
        }
        out.push_str(w);
    }
    out
}

/// Görünmez biçim karakterleri: bülten önizleme dolgusu (U+034F, U+200C),
/// sıfır genişlikli boşluklar, yumuşak tire, BOM.
fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}' | '\u{034F}' | '\u{180E}' | '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}'
    )
}

/// Önizleme temizliğinde gövdenin en çok bu kadar karakterine bakılır.
const PREVIEW_SCAN: usize = 4096;
/// Şablon değişkeninin en uzun iç metni (karakter).
const TAG_MAX: usize = 60;

/// `*|MC_PREVIEW_TEXT|*`, `%%preheader%%`: boşluksuz tek sözcük.
fn is_merge_tag(inner: &str) -> bool {
    !inner.is_empty()
        && inner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':' | '.'))
}

/// `open … close` arasını (en çok `TAG_MAX` karakter, satır sonu yok, `valid`
/// kabul ederse) atar; kapanmayan açılış olduğu gibi kalır. Kapanış yalnız
/// kısa bir pencerede aranır: uzun metinde karesel tarama olmasın.
fn strip_between(s: &str, open: &str, close: &str, valid: fn(&str) -> bool) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find(open) {
        let after = &rest[i + open.len()..];
        let window_end = after
            .char_indices()
            .nth(TAG_MAX + close.chars().count())
            .map_or(after.len(), |(k, _)| k);
        match after[..window_end].find(close) {
            Some(j)
                if after[..j].chars().count() <= TAG_MAX
                    && !after[..j].contains('\n')
                    && valid(after[..j].trim()) =>
            {
                out.push_str(&rest[..i]);
                out.push(' ');
                rest = &after[j + close.len()..];
            }
            _ => {
                out.push_str(&rest[..i + open.len()]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Bağlantı sözcüğü mü (`https://…`, `www.…`, `mailto:…`; önündeki ayraçla)?
fn is_link(word: &str) -> bool {
    let w = word.trim_start_matches(['(', '<', '[', '"', '\'']);
    let head: String = w.chars().take(8).collect::<String>().to_ascii_lowercase();
    head.starts_with("http://")
        || head.starts_with("https://")
        || head.starts_with("www.")
        || head.starts_with("mailto:")
}

/// Doldurulmamış büyük harfli şablon değişkeni: `{PREHEADER}`, `{FIRST_NAME},`.
/// Küçük harfli `{ad}` gibi metinler sayılmaz.
fn is_template_token(word: &str) -> bool {
    let w = word.trim_end_matches(['.', ',', ':', ';', '!', '?']);
    let Some(inner) = w.strip_prefix('{').and_then(|r| r.strip_suffix('}')) else {
        return false;
    };
    (2..=40).contains(&inner.len())
        && inner.chars().any(|c| c.is_ascii_uppercase())
        && inner
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

fn is_empty_brackets(word: &str) -> bool {
    matches!(word, "()" | "[]" | "<>" | "{}" | "( )" | "[ ]" | "< >")
}

/// `prev` açılış, `w` eşi olan kapanış ayracı mı (arası boş kalmış)?
fn closes(prev: &str, w: &str) -> bool {
    let w = w.trim_end_matches(['.', ',', ':', ';']);
    matches!((prev, w), ("(", ")") | ("[", "]") | ("<", ">"))
}

fn truncate_words(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_owned();
    }
    let cut: String = s.chars().take(max).collect();
    match cut.rfind(' ') {
        Some(pos) if pos > max / 2 => cut[..pos].to_owned(),
        _ => cut,
    }
}

/// Türkçe büyük/küçük harf farkını gözeterek küçültür (İ/I/ı → i).
pub fn fold_tr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            // ASCII'de `I` da `i` olur.
            c if c.is_ascii() => out.push(c.to_ascii_lowercase()),
            'İ' | 'ı' => out.push('i'),
            c => out.extend(c.to_lowercase()),
        }
    }
    out
}

/// Konuşma kimliğinde kullanılan sadeleştirilmiş konunun üst sınırı (karakter).
const THREAD_SUBJECT_LIMIT: usize = 1000;

/// Konu satırından yanıt/iletme öneklerini atar ("Re:", "Fwd:", "YNT:",
/// "İLT:", "Cevap:" …, art arda olsa da). Sonuç Türkçe katlanmış küçük
/// harflidir (ı → i); konuşma kimliği için kullanılır.
///
/// Önekler dilimlenerek atılır (kopyalanmaz): binlerce `re:` içeren konu da
/// doğrusal sürede işlenir. Sonuç en çok 1000 karakterdir.
pub fn normalize_subject(subject: &str) -> String {
    const PREFIXES: &[&str] = &["re", "fwd", "fw", "ynt", "ilt", "cevap", "yanit", "ilet"];
    let folded = fold_tr(subject.trim());
    let mut s = folded.as_str();
    loop {
        let trimmed = s.trim_start();
        let mut stripped = None;
        for p in PREFIXES {
            if let Some(rest) = trimmed.strip_prefix(p) {
                // "Re[2]:" ya da "Re :" biçimlerini de kabul et.
                let mut rest = rest.trim_start();
                if let Some(r) = rest.strip_prefix('[') {
                    let digits = r.bytes().take_while(u8::is_ascii_digit).count();
                    if let Some(r) = r[digits..].strip_prefix(']') {
                        rest = r.trim_start();
                    }
                }
                if let Some(r) = rest.strip_prefix(':') {
                    stripped = Some(r);
                    break;
                }
            }
        }
        match stripped {
            Some(r) => s = r,
            None => break,
        }
    }
    let out = collapse_ws(s);
    match out.char_indices().nth(THREAD_SUBJECT_LIMIT) {
        Some((pos, _)) => out[..pos].trim_end().to_owned(),
        None => out,
    }
}

/// Tek satırlık görünen metni (konu, ek adı) temizler: yön değiştiren biçim
/// karakterleri (U+202A–U+202E, U+2066–U+2069) ve yön işaretleri (U+200E,
/// U+200F, U+061C) atılır; satır sonu ve sekme gibi boşluk denetimleri boşluğa,
/// diğer denetim karakterleri (C0, DEL, C1) hiçe çevrilir; baş ve son boşluk
/// kırpılır. `fatura\u{202E}fdp.exe` gibi adlar uzantıyı ters gösteremez.
pub fn clean_line(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if is_bidi_control(c) || matches!(c, '\u{200E}' | '\u{200F}' | '\u{061C}') {
            continue;
        }
        if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
            if c.is_whitespace() {
                out.push(' ');
            }
            continue;
        }
        out.push(c);
    }
    let trimmed = out.trim();
    if trimmed.len() == out.len() {
        out
    } else {
        trimmed.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Göndericinin düz metin bölümüne sızmış HTML başlığı: `<title>`, stil
    /// kuralları ve Office ayarından kalan sayı (gerçek bir sipariş postasının
    /// başı; sunucunun hazırladığı önizleme de aynı metindir).
    const STYLE_LEAK: &str = "\n\n\n\nyemeksepeti    * { font-family: Arial, Helvetica,\nsans-serif; }              96       body, table, td {font-family:\nArial, Helvetica, sans-serif;}\n\n\n";

    #[test]
    fn onizleme_stil_artigini_atar() {
        let text = format!(
            "{STYLE_LEAK}         (\nhttps://ornek.example/?s=hs&a=1 )\n Sipariş detayları:\n\n Satıcı:\n\nThe Bowl\n"
        );
        assert_eq!(snippet(&text), "Sipariş detayları: Satıcı: The Bowl");
    }

    #[test]
    fn onizleme_yalniz_stil_artigiysa_bos_kalir() {
        // Sunucu önizlemesi (ilk ~256 karakter) bağlantının ortasında kesilir:
        // okunacak metin yoktur, çöp göstermek yerine boş kalır.
        let preview = format!("{STYLE_LEAK}         (\nhttps://ornek.example/?s=hs&adjust_t=cnx3nv&adjust_campaign=crm_bra_mi...");
        assert_eq!(snippet(&preview), "");
    }

    #[test]
    fn onizleme_metindeki_tek_stil_ornegine_dokunmaz() {
        // CSS'ten söz eden olağan posta: tek kısa kural çöp sayılmaz.
        let text = "Şu kuralı ekleyip dener misin: body { margin: 0; } Sonra haber ver.";
        assert_eq!(snippet(text), text);
        // JSON ve şablon ayracı stil kuralı değildir.
        let json = "Yanıt şöyle geldi: {\"durum\": \"tamam\", \"adet\": 3} bakar mısın";
        assert_eq!(snippet(json), json);
    }

    #[test]
    fn isaretleme_sizintisi_taninir() {
        assert!(has_markup_leak(STYLE_LEAK));
        // Düz metin bölümünde ham tablo etiketleri.
        assert!(has_markup_leak(
            "Toplam\n<tr>\n<td colspan=\"3\" style=\"font-size: 14px;\">\n<table width=\"100%\"><tr><td>1</td></tr></table>"
        ));
        assert!(!has_markup_leak(
            "Selam!\n\nCumartesi kahvaltıya gidelim mi?\n> eski alıntı"
        ));
        assert!(!has_markup_leak(
            "Şu kuralı ekleyip dener misin: body { margin: 0; } Sonra haber ver."
        ));
        assert!(!has_markup_leak(
            "a < b ve b > c ise <ayse@ornek.com> yazdı"
        ));
    }

    #[test]
    fn onizleme_ayrac_cizgilerini_atar() {
        assert_eq!(
            snippet("==========================\nHAFTALIK BÜLTEN\n==========================\n\nMerhaba Furkan, üç yeni yazı var."),
            "HAFTALIK BÜLTEN Merhaba Furkan, üç yeni yazı var."
        );
        assert_eq!(
            snippet("----------------------------------------\nSipariş özeti\n________________________________\nToplam: 120 TL"),
            "Sipariş özeti Toplam: 120 TL"
        );
        assert_eq!(
            snippet("*** ÖNEMLİ DUYURU ***\n\nBakım cumartesi."),
            "ÖNEMLİ DUYURU Bakım cumartesi."
        );
        // Metnin içindeki kısa tire ve çarpı işaretine dokunulmaz.
        assert_eq!(
            snippet("Fiyat 10 - 20 TL arası, 3 * 4 = 12"),
            "Fiyat 10 - 20 TL arası, 3 * 4 = 12"
        );
    }

    #[test]
    fn onizleme_gorsel_yer_tutucusunu_atar() {
        assert_eq!(
            snippet("[image: Logo]\n\nMerhaba Furkan,\nToplantı yarın 10'da."),
            "Merhaba Furkan, Toplantı yarın 10'da."
        );
        assert_eq!(
            snippet("[cid:image001.png@01DB1234.ABCD]\n\nMerhaba, ekte rapor var."),
            "Merhaba, ekte rapor var."
        );
        // Olağan köşeli ayraç kalır.
        assert_eq!(
            snippet("[Acil] Sunucu yanıt vermiyor"),
            "[Acil] Sunucu yanıt vermiyor"
        );
    }

    #[test]
    fn onizleme_yanit_basliginda_biter() {
        assert_eq!(
            snippet("Tamamdır, görüşürüz.\n\nOn Mon, Dec 14, 2026 at 10:00 AM Ayşe Demir <ayse@ornek.com> wrote:\n> Yarın uygun musun?"),
            "Tamamdır, görüşürüz."
        );
        // Uzun başlık iki satıra bölünür.
        assert_eq!(
            snippet("Olur.\n\nOn Mon, Dec 14, 2026 at 10:00 AM Ayşe Demir <ayse@ornek.com>\nwrote:\n> Yarın?"),
            "Olur."
        );
        assert_eq!(
            snippet("Olur.\n\nAyşe Demir <ayse@ornek.com>, 14 Ara 2026 Pzt, 10:00 tarihinde şunu yazdı:\n> Yarın uygun musun?"),
            "Olur."
        );
        assert_eq!(
            snippet("Teşekkürler.\n\n-----Original Message-----\nFrom: Kerem <k@ornek.com>\nSubject: Rapor\n\nRapor ekte."),
            "Teşekkürler."
        );
        // Başlıktan önce metin yoksa (yalnız iletilmiş posta) içerik kalır.
        assert_eq!(
            snippet("-----Original Message-----\nFrom: Kerem\n\nRapor ekte."),
            "From: Kerem Rapor ekte."
        );
        // "yazdı:" ile biten olağan cümle yanıt başlığı değildir.
        assert_eq!(
            snippet("Kerem bana şunu yazdı: yarın gelemem.\nSen ne dersin?"),
            "Kerem bana şunu yazdı: yarın gelemem. Sen ne dersin?"
        );
    }

    #[test]
    fn onizleme_sizmis_varliklari_cozer() {
        assert_eq!(
            snippet("Merhaba&nbsp;Furkan, fiyat 100&nbsp;TL &amp; kargo dahil &#8211; iyi günler"),
            "Merhaba Furkan, fiyat 100 TL & kargo dahil – iyi günler"
        );
    }

    #[test]
    fn onizleme_markdown_baglantisinin_metnini_gosterir() {
        assert_eq!(
            snippet("Yeni yazı: [Sakin arayüzler](https://ornek.com/yazi) yayında."),
            "Yeni yazı: Sakin arayüzler yayında."
        );
    }

    #[test]
    fn html_basligindaki_stil_ve_office_ayari_metne_gecmez() {
        // Pazarlama postalarının başlığı: koşullu yorum içinde stil, Office
        // ayarı (`PixelsPerInch`), yazı tipi bağlantısı ve uzun stil bloğu.
        let html = "<!DOCTYPE html>\n<html lang=\"en\" xmlns:o=\"urn:schemas-microsoft-com:office:office\">\n<head>\n\
            <meta charset=\"utf-8\">\n<title>yemeksepeti</title>\n\
            <!--[if mso]>\n<style>\n* {\n font-family: Arial, Helvetica, sans-serif;\n}\n</style>\n<![endif]-->\n\
            <!--[if !mso]><!-->\n<link href=\"https://fonts.example/css?family=Roboto\" rel=\"stylesheet\">\n<!--<![endif]-->\n\
            <!--[if gte mso 9]><xml><o:OfficeDocumentSettings><o:AllowPNG/><o:PixelsPerInch>96</o:PixelsPerInch></o:OfficeDocumentSettings></xml><![endif]-->\n\
            <style>\n body, table, td {font-family: Arial, Helvetica, sans-serif;}\n @media screen { .a { color: red !important; } }\n</style>\n\
            </head>\n<body><table><tr><td><p>Merhaba Furkan,</p><p>Siparişiniz için teşekkürler!</p></td></tr></table></body></html>";
        assert_eq!(
            html_to_text(html),
            "Merhaba Furkan,\n\nSiparişiniz için teşekkürler!"
        );
        assert_eq!(
            snippet(html),
            "Merhaba Furkan, Siparişiniz için teşekkürler!"
        );
    }

    #[test]
    fn html_metne_paragraflari_ayirir() {
        let t = html_to_text(
            "<html><head><style>p{color:red}</style><title>Başlık</title></head>\
             <body><p>Merhaba&nbsp;dünya</p><p>İkinci &amp; son</p><script>alert(1)</script></body></html>",
        );
        assert_eq!(t, "Merhaba dünya\n\nİkinci & son");
    }

    #[test]
    fn onizleme_alintiyi_atar_ve_keser() {
        let s = snippet("Selam,\n\n> eski satır\nYeni   satır");
        assert_eq!(s, "Selam, Yeni satır");
        let long = "kelime ".repeat(100);
        let s = snippet(&long);
        assert!(s.chars().count() <= SNIPPET_LEN);
        assert!(s.ends_with("kelime"));
    }

    #[test]
    fn onizleme_sablon_artigini_ve_baglantilari_atar() {
        assert_eq!(
            snippet("{PREHEADER} E-Posta adresini doğrula"),
            "E-Posta adresini doğrula"
        );
        assert_eq!(
            snippet("( https://www-new.yemeksepeti.com/ )\nSiparişin yolda."),
            "Siparişin yolda."
        );
        assert_eq!(
            snippet("Merhaba {{ first_name }}, *|MC_PREVIEW_TEXT|* kampanya %%preheader%% başladı"),
            "Merhaba, kampanya başladı"
        );
        assert_eq!(
            snippet("LinkedIn <https://linkedin.com/x> Profilin 6 kez görüntülendi"),
            "LinkedIn Profilin 6 kez görüntülendi"
        );
        assert_eq!(
            snippet("Fatura hazır\u{034f}\u{200c} \u{034f}\u{200c} \u{00ad}Ödeme bağlantısı: www.ornek.com."),
            "Fatura hazır Ödeme bağlantısı:"
        );
        // Anlamlı metin korunur: küçük harfli süslü ayraç, parantez içi metin,
        // kapanmayan şablon açılışı.
        assert_eq!(
            snippet("Biçim {ad} soyad (yarın) {{ eksik"),
            "Biçim {ad} soyad (yarın) {{ eksik"
        );
        assert_eq!(snippet("Hata kodu {X}"), "Hata kodu {X}");
        // Yüzde işaretli gerçek metin silinmez; yalnız tek sözcüklü etiket gider.
        assert_eq!(snippet("CPU %%95, bellek %%80"), "CPU %%95, bellek %%80");
        assert_eq!(snippet("Kampanya *|FNAME|* başladı"), "Kampanya başladı");
    }

    #[test]
    fn onizleme_temizligi_buyuk_govdede_dogrusal() {
        // Kapanmayan açılışlarla dolu yüzlerce KB'lık gövde (önceden karesel).
        for open in ["{{ ", "*| ", "%% "] {
            let body = open.repeat(200_000);
            let t = std::time::Instant::now();
            let _ = snippet(&body);
            assert!(
                t.elapsed() < std::time::Duration::from_millis(500),
                "{open:?}: {:?}",
                t.elapsed()
            );
        }
    }

    #[test]
    fn html_kaynagi_onizlemede_metne_cevrilir() {
        let html = "<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>Doğrulama</title>\
                    <style>p{color:red}</style></head><body><p>Kurtarma e-postanı doğrula:</p>\
                    <p>Kod: 123456</p></body></html>";
        assert!(looks_like_html(html));
        assert_eq!(snippet(html), "Kurtarma e-postanı doğrula: Kod: 123456");
        // Düz metin HTML sayılmaz.
        assert!(!looks_like_html("<ayse@ornek.com> yazdı:\n> merhaba"));
        assert!(!looks_like_html("Merhaba <b> etiketi"));
        assert!(!looks_like_html(""));
        assert!(looks_like_html("\u{feff}  <div>Selam</div>"));
    }

    #[test]
    fn konu_onekleri_atilir() {
        assert_eq!(
            normalize_subject("Re: RE: Fwd: Sunucu taşıma planı"),
            "sunucu taşima plani"
        );
        assert_eq!(normalize_subject("YNT: İLT: Cevap: Bütçe"), "bütçe");
        assert_eq!(normalize_subject("Re[2]: Fw : Toplantı"), "toplanti");
        assert_eq!(normalize_subject("Rehber"), "rehber");
        assert_eq!(normalize_subject("  ISPARTA  gezisi "), "isparta gezisi");
        assert_eq!(normalize_subject("Re[]: Re[x]: a"), "re[x]: a");
    }

    #[test]
    fn uzun_onek_zinciri_dogrusal_islenir() {
        // 300 KB'lık `re:re:…` konusu (önceden önek başına kopya: karesel).
        let subject = format!("{}Toplantı", "re:".repeat(100_000));
        let t = std::time::Instant::now();
        assert_eq!(normalize_subject(&subject), "toplanti");
        // Karesel işlem saniyeler sürer; sınır yüklü makinede hata ayıklama
        // derlemesine de pay bırakır.
        assert!(
            t.elapsed() < std::time::Duration::from_millis(500),
            "{:?}",
            t.elapsed()
        );
        let subject = format!("{}x", "Re[1]: ".repeat(50_000));
        assert_eq!(normalize_subject(&subject), "x");
        // Sonuç sınırlı.
        let long = "a".repeat(5_000);
        assert_eq!(normalize_subject(&long).chars().count(), 1000);
    }

    #[test]
    fn derin_ic_ice_html_hizla_metne_doner() {
        // 50 bin: boyut sınırının altında, derinlik denetimine takılır;
        // 100 bin (500 KB): boyut sınırının üstünde.
        for n in [50_000, 100_000] {
            let html = format!("{}Merhaba{}", "<div>".repeat(n), "</div>".repeat(10));
            let t = std::time::Instant::now();
            assert_eq!(html_to_text(&html), "Merhaba");
            assert!(
                t.elapsed() < std::time::Duration::from_secs(1),
                "{n}: {:?}",
                t.elapsed()
            );
        }
        // Sınırın üstündeki büyük HTML doğrusal yoldan geçer.
        let big = format!(
            "<style>p{{}}</style>{}<p>son &amp; bitti</p>",
            "<p>satır</p>".repeat(30_000)
        );
        assert!(big.len() > TEXT_HTML_LIMIT);
        let text = html_to_text(&big);
        assert!(text.starts_with("satır\n\nsatır"), "{}", &text[..40]);
        assert!(text.ends_with("satır\n\nson & bitti"));
    }

    #[test]
    fn tek_satir_metin_temizlenir() {
        assert_eq!(clean_line("s\u{202E}fdp.exe"), "sfdp.exe");
        assert_eq!(clean_line("fatura\u{202E}fdp.exe"), "faturafdp.exe");
        assert_eq!(
            clean_line(" a\u{200E}b\u{200F}c\u{061C}\u{2066}d\u{2069} "),
            "abcd"
        );
        assert_eq!(
            clean_line("Satır\r\nİki\tÜç\u{0}\u{7f}\u{9b}"),
            "Satır  İki Üç"
        );
        assert_eq!(clean_line("Furkan Yıldırım"), "Furkan Yıldırım");
    }

    #[test]
    fn turkce_katlama() {
        assert_eq!(fold_tr("IŞIK İzmir"), "işik izmir");
    }

    #[test]
    fn gorunen_ad_temizlenir() {
        assert_eq!(
            clean_display_name("Evil\r\nX-Inject: 1"),
            "Evil X-Inject: 1"
        );
        assert_eq!(clean_display_name(" Ayşe\tDemir\u{0}\u{7f} "), "Ayşe Demir");
        assert_eq!(
            clean_display_name("fatura\u{202E}fdp.exe\u{2066}x\u{2069}"),
            "fatura fdp.exe x"
        );
        assert_eq!(clean_display_name("\u{85}\u{2028}"), "");
        assert_eq!(clean_display_name("Furkan Yıldırım"), "Furkan Yıldırım");
    }
}
