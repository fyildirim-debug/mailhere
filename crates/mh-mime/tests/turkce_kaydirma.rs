//! Çok baytlı harfler her konumda: ayrıştırma ve temizleme çökmez.
//!
//! Bayt sayarak yapılan kesimler (`&s[..n]`) Türkçe harfin ortasına denk
//! gelince panik olur; Android'de panik süreci sonlandırır. Burada aynı Türkçe
//! posta, harfleri her bayt konumuna kaydıran dolguyla baştan sona işlenir:
//! ayrıştırma, önizleme, HTML temizleme, düz metin, doğrulama kodu, gönderen
//! uyarısı ve abonelikten çıkma. Tek beklenti: hiçbir kaydırmada panik yok.

use std::collections::HashMap;

/// Kaydırılan konumlar: bayt pencereleri (12, 32, 256…) çevresini de kapsar.
const DOLGU_EN_COK: usize = 48;

fn posta(dolgu: &str) -> Vec<u8> {
    let govde = format!(
        r#"<html><head><title>{d}Değişim şartları</title>
<style>{d}.ş {{ color: red }}</style></head><body>
<p>{d}Merhaba Çağrı, siparişiniz yola çıktı &{d}şimdi izleyin.</p>
<p><a href="https://magaza.example/iade?a=1&{d}ş=2">{d}İade & Değişim</a></p>
<p><a href="https://kotu.example/x" title="&{d}ğ">banka.com.tr</a> &amp;{d}ş &#{d}ş; &#x{d}ş;</p>
<img src="https://iz.example/p.gif?u=&{d}ö" width="1" height="1" style="{d}görünmez:ş">
<img alt="&{d}ü" data-src="https://gorsel.example/a.png?ş=&{d}ı" src="data:image/gif;base64,R0lGODlhAQABAAAAACw=">
<p>Doğrulama kodunuz: {d}482913 — kimseyle paylaşmayın. [{d}şablon] &lt;{d}ğ&gt;</p>
<table><tr><td><a href="mailto:destek@magaza.example?subject={d}Şikâyet">{d}Müşteri & Hizmetleri</a></td></tr></table>
</body></html>"#,
        d = dolgu
    );
    format!(
        "From: \"{d}Çağrı Şahin\" <cagri@magaza.example>\r\n\
         To: furkan@ornek.example\r\n\
         Subject: {d}Re: Yanıt: İade & Değişim şartları güncellendi\r\n\
         Message-ID: <kaydirma-{n}@magaza.example>\r\n\
         List-Unsubscribe: <mailto:cik@magaza.example?subject={d}Çıkış>, <https://magaza.example/cik?{d}ş=1>\r\n\
         Authentication-Results: mx.ornek.example; spf=pass smtp.mailfrom=magaza.example; dkim=pass header.d={d}mağaza.example\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: text/html; charset=utf-8\r\n\
         Content-Transfer-Encoding: 8bit\r\n\
         \r\n\
         {govde}\r\n",
        d = dolgu,
        n = dolgu.len(),
    )
    .into_bytes()
}

#[test]
fn turkce_harf_her_bayt_konumunda_islenir() {
    for n in 0..=DOLGU_EN_COK {
        let dolgu = "a".repeat(n);
        let raw = posta(&dolgu);

        let parsed = mh_mime::parse(&raw, false).expect("posta ayrıştırılır");
        assert!(!parsed.subject.is_empty(), "dolgu {n}");
        let _ = mh_mime::parse(&raw, true);
        let _ = mh_mime::render(&raw, false);
        let _ = mh_mime::render(&raw, true);
        let _ = mh_mime::sender_warning(Some(&raw), &parsed.from);
        let _ = mh_mime::unsubscribe(&raw);
        let _ = mh_mime::visible_attachments(&raw);

        let html = String::from_utf8_lossy(&raw);
        let html = html.split("\r\n\r\n").nth(1).unwrap_or_default();
        for remote in [false, true] {
            let temiz = mh_mime::sanitize_html(html, remote, HashMap::new());
            let _ = mh_mime::remote_image_urls(&temiz.html);
            let _ = mh_mime::decode_entities(&temiz.html);
        }
        let _ = mh_mime::decode_entities(html);
        let metin = mh_mime::html_to_text(html);
        let _ = mh_mime::snippet(&metin);
        let _ = mh_mime::has_markup_leak(&metin);
        let _ = mh_mime::looks_like_html(html);
        let _ = mh_mime::find_otp(&parsed.subject, &metin);
        let _ = mh_mime::normalize_subject(&parsed.subject);
        let _ = mh_mime::clean_line(&parsed.subject);
        let _ = mh_mime::clean_display_name(parsed.from.name.as_deref().unwrap_or_default());
        let _ = mh_mime::fold_tr(&metin);
        let _ = mh_mime::collapse_ws(&metin);
        let _ = mh_mime::trust::lookalike_domain(&format!("{dolgu}şş.xn--zz.example"));
    }
}
