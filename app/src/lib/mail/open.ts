// Yazma ekranını açma. Masaüstünde arka uç ayrı pencere açar (`open_compose`);
// mobil kabuk açılışta kendi yığınını bağlar ve yazma ekranını iter (sahte
// arka uçta `open_compose` yeni sekme açar; mobilde kullanılmaz).
//
// Postadaki `mailto:` bağlantıları da buradan geçer: işletim sisteminin
// e-posta programı yerine Mailhere'nin yazma ekranı açılır (`openMailto`).

import { call, type Address, type ComposePrefill } from '../api';
import { MAX_PREFILL_TO, cleanBody, cleanSubject, parseAddress } from '../util/recipients';

let opener: ((prefill: ComposePrefill) => void) | null = null;

export function bindComposeOpener(fn: ((prefill: ComposePrefill) => void) | null) {
  opener = fn;
}

export function openCompose(prefill: ComposePrefill) {
  if (opener) opener(prefill);
  else void call('open_compose', { prefill });
}

let currentAccount: (() => string | null) | null = null;

/**
 * Bağlantıdan açılan yeni postanın gönderen hesabını veren işlev (ana pencere:
 * okunan postanın hesabı). Bağlı değilse ya da null dönerse ilk hesap kullanılır.
 */
export function bindComposeAccount(fn: (() => string | null) | null) {
  currentAccount = fn;
}

function decode(part: string): string {
  try {
    return decodeURIComponent(part);
  } catch {
    return part;
  }
}

/**
 * `mailto:` bağlantısından yeni posta ön dolgusu (RFC 6068); `mailto:` değilse null.
 *
 * Taşınanlar: alıcılar (adresin yol kısmı ve `to` alanları), `cc`, `bcc`,
 * `subject` ve `body`. Adres listeleri virgülle ayrılır, yüzde kodlu olabilir;
 * geçersiz ve yinelenen adresler atlanır (alan başına en çok `MAX_PREFILL_TO`,
 * aynı adres yalnız ilk geçtiği alanda: kime > bilgi > gizli). Konu tek satıra
 * iner, gövde düz metindir; ikisi de boyca sınırlıdır. `+` boşluk değildir.
 * Başka alan (`attach`, `from`, keyfi başlık) okunmaz. Arka uçtaki
 * `mh_app::mailto::prefill` ile aynı kurallar.
 */
export function mailtoPrefill(url: string, accountId: string | null = null): ComposePrefill | null {
  const m = url.trim().match(/^mailto:([^?#]*)(?:\?([^#]*))?/i);
  if (!m) return null;
  const lists: Record<'to' | 'cc' | 'bcc', string[]> = { to: m[1].split(',').map(decode), cc: [], bcc: [] };
  let subject = '';
  let body = '';
  for (const field of (m[2] ?? '').split('&')) {
    const eq = field.indexOf('=');
    const name = decode(eq < 0 ? field : field.slice(0, eq)).trim().toLowerCase();
    const value = decode(eq < 0 ? '' : field.slice(eq + 1));
    if (name === 'to' || name === 'cc' || name === 'bcc') lists[name].push(...value.split(','));
    else if (name === 'subject') subject ||= cleanSubject(value);
    else if (name === 'body') body ||= cleanBody(value);
  }
  const seen = new Set<string>();
  const pick = (parts: string[]): Address[] => {
    const out: Address[] = [];
    for (const part of parts) {
      const a = parseAddress(part);
      if (!a || out.length >= MAX_PREFILL_TO || seen.has(a.email.toLowerCase())) continue;
      seen.add(a.email.toLowerCase());
      out.push(a);
    }
    return out;
  };
  const prefill: ComposePrefill = { mode: 'new', messageId: null, to: pick(lists.to), accountId };
  const cc = pick(lists.cc);
  const bcc = pick(lists.bcc);
  if (cc.length) prefill.cc = cc;
  if (bcc.length) prefill.bcc = bcc;
  if (subject) prefill.subject = subject;
  if (body) prefill.body = body;
  return prefill;
}

/** `mailto:` bağlantısını Mailhere'nin yazma ekranında açar; `mailto:` değilse false. */
export function openMailto(url: string): boolean {
  const prefill = mailtoPrefill(url, currentAccount?.() ?? null);
  if (!prefill) return false;
  openCompose(prefill);
  return true;
}
