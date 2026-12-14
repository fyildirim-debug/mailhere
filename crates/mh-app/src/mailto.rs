//! `mailto:` adresinden yazma ekranının ön bilgisi (RFC 6068).
//!
//! İşletim sisteminin "e-posta gönder" bağlantısı (masaüstünde `mailhere
//! mailto:…` argümanı, Android'de `ACTION_VIEW` / `ACTION_SENDTO` niyeti)
//! Mailhere'nin yazma ekranını açar. Adres dış uygulamadan gelir, yani
//! **güvenilmez girdidir**: alıcılar doğrulanır ve sayıca sınırlanır, konu
//! tek satıra indirilir, gövde düz metin olarak ve boyca sınırlanarak alınır;
//! bozuk ya da düşmanca bir adres hiçbir yolda paniğe yol açmaz, yalnız daha
//! az dolu bir yazma ekranı açılır.
//!
//! Alınanlar: yol kısmındaki adresler (`mailto:a@x.com,b@y.com`) ve `to`,
//! `cc`, `bcc`, `subject`, `body` başlık alanları. Başka alan (`attach`,
//! `from`, `in-reply-to`, keyfi başlık) **okunmaz**: bağlantı ek iliştiremez,
//! göndereni ya da başlıkları belirleyemez. Adresler ve içerik günlüğe yazılmaz.

use mh_core::{Address, ComposeMode, ComposePrefill};

use crate::routes::MAX_PREFILL_TO;

/// Tek adresin en çok uzunluğu (RFC 5321: 254 bayt).
const ADDRESS_MAX: usize = 254;
/// Görünen adın en çok uzunluğu (karakter).
const NAME_MAX: usize = 100;

/// Konunun en çok uzunluğu (karakter).
pub const SUBJECT_MAX: usize = 255;
/// Gövde metninin en çok uzunluğu (karakter); yazma rotası adreste taşır.
pub const BODY_MAX: usize = 8000;

const SCHEME: &str = "mailto:";

/// Metin bir `mailto:` adresi mi (şema büyük-küçük harf ayrımsız).
pub fn is_mailto(text: &str) -> bool {
    text.trim()
        .get(..SCHEME.len())
        .is_some_and(|s| s.eq_ignore_ascii_case(SCHEME))
}

/// Yüzde kodlamasını çözer (`%40` → `@`). `+` olduğu gibi kalır: `mailto:`
/// adresinde boşluk değil, adresin parçasıdır (`ad+etiket@…`). Bozuk kaçış
/// (`%`, `%4`, `%zz`) olduğu gibi bırakılır; sonuç UTF-8 değilse `None`.
fn coz(s: &str) -> Option<String> {
    fn onaltilik(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let cift = (
                b.get(i + 1).copied().and_then(onaltilik),
                b.get(i + 2).copied().and_then(onaltilik),
            );
            if let (Some(ust), Some(alt)) = cift {
                out.push((ust << 4) | alt);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8(out).ok()
}

/// Adres listesini parçalar: virgül ve noktalı virgül ayırır; tırnak ve açılı
/// ayraç içindekiler ayırmaz (`"Demir, Ayşe" <ayse@ornek.com>`).
fn parcalar(liste: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut tirnak, mut ayrac, mut bas) = (false, false, 0);
    for (i, c) in liste.char_indices() {
        match c {
            '"' => tirnak = !tirnak,
            '<' if !tirnak => ayrac = true,
            '>' if !tirnak => ayrac = false,
            ',' | ';' if !tirnak && !ayrac => {
                out.push(&liste[bas..i]);
                bas = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&liste[bas..]);
    out
}

/// Adres yazılmaya değer mi: tek `@`, boş olmayan yerel kısım ve alan adı,
/// boşluk / denetim karakteri / ayraç yok, alan adı yalnız harf, rakam, `-`
/// ve `.` (boş etiket yok). Teslim edilebilirliği değil, biçimi denetler.
fn gecerli(eposta: &str) -> bool {
    if eposta.is_empty() || eposta.len() > ADDRESS_MAX {
        return false;
    }
    let Some((yerel, alan)) = eposta.rsplit_once('@') else {
        return false;
    };
    if yerel.is_empty() || yerel.contains('@') {
        return false;
    }
    let yasak = |c: char| {
        c.is_whitespace()
            || c.is_control()
            || matches!(
                c,
                '<' | '>' | ',' | ';' | ':' | '"' | '(' | ')' | '[' | ']' | '\\'
            )
    };
    if yerel.chars().any(yasak) {
        return false;
    }
    !alan.is_empty()
        && alan.split('.').all(|etiket| {
            !etiket.is_empty()
                && !etiket.starts_with('-')
                && !etiket.ends_with('-')
                && etiket.chars().all(|c| c.is_alphanumeric() || c == '-')
        })
}

/// Tek alıcı: `adres` ya da `Ad <adres>`; geçersizse `None`.
fn alici(parca: &str) -> Option<Address> {
    let p = parca.trim();
    let (ad, eposta) = match (p.rfind('<'), p.rfind('>')) {
        (Some(a), Some(k)) if a < k => (&p[..a], p[a + 1..k].trim()),
        _ => ("", p),
    };
    if !gecerli(eposta) {
        return None;
    }
    let ad = mh_mime::clean_display_name(ad.trim().trim_matches('"'));
    let ad: String = ad.trim().chars().take(NAME_MAX).collect();
    Some(Address::new(
        Some(ad.trim()).filter(|a| !a.is_empty() && *a != eposta),
        eposta,
    ))
}

/// Çözülmüş listedeki (`a@x, Ad <b@y>`) geçerli alıcıları ekler; aynı adres (büyük-küçük harf
/// ayrımsız) bir kez, toplam en çok [`MAX_PREFILL_TO`].
pub fn add_recipients(out: &mut Vec<Address>, liste: &str) {
    for parca in parcalar(liste) {
        if out.len() >= MAX_PREFILL_TO {
            return;
        }
        let Some(a) = alici(parca) else {
            continue;
        };
        let var = out
            .iter()
            .any(|o| o.email.to_lowercase() == a.email.to_lowercase());
        if !var {
            out.push(a);
        }
    }
}

/// `mailto:` adresinden yeni posta ön bilgisi. `mailto:` ile başlamayan ya da
/// bozuk adres boş (alıcısız, konusuz) ön bilgi verir.
pub fn prefill(url: &str) -> ComposePrefill {
    let mut out = ComposePrefill::new(ComposeMode::New, None);
    if !is_mailto(url) {
        return out;
    }
    let rest = &url.trim()[SCHEME.len()..];
    // Parça (`#…`) adresin parçası değildir.
    let rest = rest.split('#').next().unwrap_or_default();
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    if let Some(path) = coz(path) {
        add_recipients(&mut out.to, &path);
    }
    for field in query.split('&') {
        let (name, value) = field.split_once('=').unwrap_or((field, ""));
        let (Some(name), Some(value)) = (coz(name), coz(value)) else {
            continue;
        };
        match name.trim().to_ascii_lowercase().as_str() {
            "to" => add_recipients(&mut out.to, &value),
            "cc" => add_recipients(&mut out.cc, &value),
            "bcc" => add_recipients(&mut out.bcc, &value),
            "subject" if out.subject.is_none() => out.subject = clean_subject(&value),
            "body" if out.body.is_none() => out.body = clean_body(&value),
            _ => {}
        }
    }
    normalize(&mut out);
    out
}

/// Aynı adres yalnız ilk geçtiği alanda kalır: kime > bilgi > gizli. Alanlara
/// sonradan alıcı ekleyen kabuk (Android niyet ekleri) yeniden çağırır.
pub fn normalize(p: &mut ComposePrefill) {
    let same = |a: &Address, b: &Address| a.email.to_lowercase() == b.email.to_lowercase();
    p.cc.retain(|c| !p.to.iter().any(|t| same(t, c)));
    p.bcc
        .retain(|b| !p.to.iter().chain(&p.cc).any(|x| same(x, b)));
}

/// Konu: tek satır. Satır sonu, sekme ve denetim karakterleri boşluğa iner,
/// boşluk dizileri teke; en çok [`SUBJECT_MAX`] karakter. Boşsa `None`.
pub fn clean_subject(text: &str) -> Option<String> {
    let flat: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let subject: String = flat
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(SUBJECT_MAX)
        .collect();
    let subject = subject.trim_end();
    (!subject.is_empty()).then(|| subject.to_owned())
}

/// Gövde: düz metin. CRLF ve CR satır sonuna iner; sekme kalır, öteki denetim
/// karakterleri atılır; en çok [`BODY_MAX`] karakter. Yalnız boşluksa `None`.
pub fn clean_body(text: &str) -> Option<String> {
    let body: String = text
        .replace("\r\n", "\n")
        .chars()
        .map(|c| if c == '\r' { '\n' } else { c })
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .take(BODY_MAX)
        .collect();
    (!body.trim().is_empty()).then_some(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adresler(adres: &str) -> Vec<String> {
        prefill(adres).to.into_iter().map(|a| a.email).collect()
    }

    fn alicilar(adres: &str) -> Vec<Address> {
        prefill(adres).to
    }

    #[test]
    fn tek_ve_cok_alici_yol_ve_to_alani() {
        assert_eq!(adresler("mailto:ayse@ornek.com"), vec!["ayse@ornek.com"]);
        assert_eq!(
            adresler("mailto:ayse@ornek.com,ali@ornek.org"),
            vec!["ayse@ornek.com", "ali@ornek.org"]
        );
        assert_eq!(
            adresler("mailto:ayse@ornek.com?to=ali@ornek.org&subject=Selam&to=can%40ornek.net"),
            vec!["ayse@ornek.com", "ali@ornek.org", "can@ornek.net"]
        );
        // Yol boş, alıcı yalnız `to` alanında; alan adı büyük harfle de olur.
        assert_eq!(
            adresler("mailto:?TO=ayse@ornek.com"),
            vec!["ayse@ornek.com"]
        );
        // Şema büyük harfle, başta ve sonda boşluk.
        assert_eq!(
            adresler("  MAILTO:ayse@ornek.com \n"),
            vec!["ayse@ornek.com"]
        );
    }

    #[test]
    fn yuzde_kodlamasi_cozulur_arti_isareti_korunur() {
        assert_eq!(
            adresler("mailto:ay%C5%9Fe%40%C3%B6rnek.com"),
            vec!["ayşe@örnek.com"]
        );
        // `+` boşluk değildir (alt adres); kodlanmış virgül listeyi böler.
        assert_eq!(
            adresler("mailto:ayse+liste@ornek.com"),
            vec!["ayse+liste@ornek.com"]
        );
        assert_eq!(
            adresler("mailto:?to=a%40ornek.com%2Cb%40ornek.com"),
            vec!["a@ornek.com", "b@ornek.com"]
        );
        assert_eq!(coz("%"), Some("%".into()));
        assert_eq!(coz("a%4"), Some("a%4".into()));
        assert_eq!(coz("%zz%40"), Some("%zz@".into()));
        assert_eq!(coz("%ff"), None, "UTF-8 olmayan bayt");
    }

    #[test]
    fn gorunen_ad_alinir_ve_temizlenir() {
        let to = alicilar("mailto:%22Demir%2C%20Ay%C5%9Fe%22%20%3Cayse%40ornek.com%3E");
        assert_eq!(
            to,
            vec![Address::new(Some("Demir, Ayşe"), "ayse@ornek.com")]
        );
        // Satır sonu taşıyan ad başlık eklemeye kapı açmaz.
        let to = alicilar("mailto:Evil%0D%0ABcc%3A%20x%40y.z%20%3Ce%40ornek.com%3E");
        assert_eq!(to.len(), 1);
        assert_eq!(to[0].email, "e@ornek.com");
        let ad = to[0].name.as_deref().unwrap_or_default();
        assert!(!ad.contains('\r') && !ad.contains('\n'), "{ad:?}");
        // Adı adresle aynı olan alıcıda ad taşınmaz.
        let to = alicilar("mailto:ayse@ornek.com%20%3Cayse@ornek.com%3E");
        assert_eq!(to, vec![Address::new(None, "ayse@ornek.com")]);
    }

    #[test]
    fn bozuk_adres_bos_liste_verir_panik_yok() {
        for bozuk in [
            "",
            "mailto:",
            "mailto:?",
            "mailto:???&&&===",
            "mailto:%",
            "mailto:%%%%",
            "mailto:%ff%fe",
            "mailto:@",
            "mailto:@ornek.com",
            "mailto:ayse@",
            "mailto:ayse",
            "mailto:ayse@@ornek.com",
            "mailto:ayse@ornek..com",
            "mailto:ayse@.com",
            "mailto:ayse@-ornek.com",
            "mailto:ayse%20demir@ornek.com",
            "mailto:ayse@ornek.com%0D%0ABcc:x@y.z",
            "mailto:<>",
            "mailto:<<<>>>",
            "mailto:\"\"\"",
            "mailto:,,,;;;",
            "mailto:javascript:alert(1)",
            "http://ornek.com/?to=ayse@ornek.com",
            "tel:+905551112233",
            "mail",
            "mailtö:ayse@ornek.com",
            "ğğğğğğğ",
            "\u{0}\u{1}\u{2}",
        ] {
            assert!(alicilar(bozuk).is_empty(), "{bozuk:?}");
        }
        // Çok uzun adres ve çok uzun girdi.
        let uzun = format!("mailto:{}@ornek.com", "a".repeat(300));
        assert!(alicilar(&uzun).is_empty());
        let dev = format!("mailto:?body={}", "%41".repeat(200_000));
        assert!(alicilar(&dev).is_empty());
    }

    #[test]
    fn gecerli_olanlar_bozuklarin_arasindan_secilir() {
        assert_eq!(
            adresler("mailto:bozuk,ayse@ornek.com,,@x,ali@ornek.org;can@ornek.net"),
            vec!["ayse@ornek.com", "ali@ornek.org", "can@ornek.net"]
        );
        // Cc, bcc, konu ve gövde alıcılara karışmaz.
        assert_eq!(
            adresler("mailto:ayse@ornek.com?cc=ali@ornek.org&bcc=can@ornek.net&subject=to=x@y.z&body=to%3Dx%40y.z"),
            vec!["ayse@ornek.com"]
        );
        // Parça adrese girmez.
        assert_eq!(
            adresler("mailto:ayse@ornek.com#to=x@y.z"),
            vec!["ayse@ornek.com"]
        );
    }

    #[test]
    fn yinelenen_atilir_sayi_sinirlanir() {
        assert_eq!(
            adresler("mailto:Ayse@Ornek.com,ayse@ornek.com?to=AYSE@ORNEK.COM"),
            vec!["Ayse@Ornek.com"]
        );
        let cok = (0..50)
            .map(|i| format!("kisi{i}@ornek.com"))
            .collect::<Vec<_>>()
            .join(",");
        let to = alicilar(&format!("mailto:{cok}?to={cok}"));
        assert_eq!(to.len(), MAX_PREFILL_TO);
        assert_eq!(to[0].email, "kisi0@ornek.com");
    }

    #[test]
    fn konu_ve_govde_alinir() {
        let p = prefill("mailto:ayse@ornek.com?subject=Toplant%C4%B1%20notu&body=Merhaba%2C%0D%0Ayar%C4%B1n%20g%C3%B6r%C3%BC%C5%9Felim.");
        assert_eq!(p.subject.as_deref(), Some("Toplantı notu"));
        assert_eq!(p.body.as_deref(), Some("Merhaba,\nyarın görüşelim."));
        // Alan adı büyük harfle de olur; `+` boşluk değildir.
        let p = prefill("mailto:?SUBJECT=1+1&Body=a+b");
        assert_eq!(p.subject.as_deref(), Some("1+1"));
        assert_eq!(p.body.as_deref(), Some("a+b"));
        // İlk konu ve ilk gövde geçerlidir; boş olan yok sayılır.
        let p =
            prefill("mailto:?subject=&subject=%20%20&subject=Bir&subject=Iki&body=&body=x&body=y");
        assert_eq!(p.subject.as_deref(), Some("Bir"));
        assert_eq!(p.body.as_deref(), Some("x"));
        // Alan yoksa boş.
        let p = prefill("mailto:ayse@ornek.com");
        assert_eq!((p.subject, p.body), (None, None));
    }

    #[test]
    fn konu_tek_satir_ve_sinirli() {
        // Satır sonu ve denetim karakteri başlık eklemeye kapı açmaz.
        let p = prefill("mailto:?subject=Selam%0D%0ABcc%3A%20x%40y.z%09%00son");
        assert_eq!(p.subject.as_deref(), Some("Selam Bcc: x@y.z son"));
        let p = prefill(&format!("mailto:?subject={}", "ş".repeat(1000)));
        assert_eq!(p.subject.unwrap().chars().count(), SUBJECT_MAX);
    }

    #[test]
    fn govde_duz_metin_ve_sinirli() {
        // CR ve CRLF satır sonuna iner; sekme kalır, öteki denetim karakterleri atılır.
        let p = prefill("mailto:?body=a%0D%0Ab%0Dc%0Ad%09e%00%1B%7Ff");
        assert_eq!(p.body.as_deref(), Some("a\nb\nc\nd\tef"));
        // İşaretleme olduğu gibi metindir; yorumlanmaz.
        let p = prefill("mailto:?body=%3Cscript%3Ealert(1)%3C%2Fscript%3E");
        assert_eq!(p.body.as_deref(), Some("<script>alert(1)</script>"));
        let p = prefill(&format!("mailto:?body={}", "%41".repeat(200_000)));
        assert_eq!(p.body.unwrap().chars().count(), BODY_MAX);
        // Yalnız boşluktan oluşan gövde yok sayılır.
        assert_eq!(prefill("mailto:?body=%20%0A%20").body, None);
    }

    #[test]
    fn cc_ve_bcc_alinir_yinelenen_atilir() {
        let p = prefill("mailto:ayse@ornek.com?cc=ali@ornek.org,Can%20Kaya%20%3Ccan@ornek.net%3E&bcc=gizli@ornek.com&cc=bozuk&CC=dil@ornek.com");
        let e = |v: &[Address]| v.iter().map(|a| a.email.clone()).collect::<Vec<_>>();
        assert_eq!(e(&p.to), ["ayse@ornek.com"]);
        assert_eq!(
            e(&p.cc),
            ["ali@ornek.org", "can@ornek.net", "dil@ornek.com"]
        );
        assert_eq!(p.cc[1].name.as_deref(), Some("Can Kaya"));
        assert_eq!(e(&p.bcc), ["gizli@ornek.com"]);
        // Aynı adres yalnız ilk geçtiği alanda kalır: kime > bilgi > gizli.
        let p = prefill("mailto:a@x.com?bcc=A@x.com,c@x.com,b@x.com&cc=a@X.com,b@x.com");
        assert_eq!(e(&p.to), ["a@x.com"]);
        assert_eq!(e(&p.cc), ["b@x.com"]);
        assert_eq!(e(&p.bcc), ["c@x.com"]);
        // Her alan ayrı ayrı sınırlıdır.
        let cok = (0..50)
            .map(|i| format!("k{i}@ornek.com"))
            .collect::<Vec<_>>()
            .join(",");
        let p = prefill(&format!("mailto:?cc={cok}"));
        assert_eq!(p.cc.len(), MAX_PREFILL_TO);
    }

    #[test]
    fn baska_alanlar_okunmaz() {
        let p = prefill(
            "mailto:ayse@ornek.com?attach=/etc/passwd&from=x@y.z&in-reply-to=%3Cid%3E&x-baslik=1",
        );
        assert_eq!(p, {
            let mut beklenen = ComposePrefill::new(ComposeMode::New, None);
            beklenen.to = vec![Address::new(None, "ayse@ornek.com")];
            beklenen
        });
        assert!(is_mailto("  MailTo:x"));
        assert!(!is_mailto("http://ornek.com/mailto:"));
        assert!(!is_mailto("mailt"));
        // `mailto:` olmayan adres boş ön bilgi verir.
        assert_eq!(
            prefill("https://ornek.com/?subject=x&body=y"),
            ComposePrefill::new(ComposeMode::New, None)
        );
    }

    #[test]
    fn alanlar_arasi_yinelenen_ilk_alanda_kalir() {
        // Android niyet ekleri (EXTRA_CC vb.) bağlantıdan sonra eklenir; aynı
        // adres yine yalnız ilk alanda kalır: kime > bilgi > gizli.
        let mut p = prefill("mailto:ayse@ornek.com?cc=ali@ornek.org");
        add_recipients(&mut p.cc, "AYSE@ornek.com, can@ornek.net");
        add_recipients(&mut p.bcc, "ali@ornek.org, can@ornek.net, deniz@ornek.com");
        normalize(&mut p);
        let adres = |l: &[Address]| l.iter().map(|a| a.email.clone()).collect::<Vec<_>>();
        assert_eq!(adres(&p.to), vec!["ayse@ornek.com"]);
        assert_eq!(adres(&p.cc), vec!["ali@ornek.org", "can@ornek.net"]);
        assert_eq!(adres(&p.bcc), vec!["deniz@ornek.com"]);
    }
}
