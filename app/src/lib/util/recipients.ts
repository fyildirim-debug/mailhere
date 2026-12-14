// Yazma penceresi rotasındaki ön bilgi: alıcılar (`?to=Ad <adres>`, `cc`, `bcc`),
// konu ve gövde (`subject`, `body`).
// Arka uç (`windows.rs`) ve sahte arka uç aynı biçimi üretir.

import type { Address } from '../api/types';

/** En çok bu kadar alıcı okunur (arka uçla aynı). */
export const MAX_PREFILL_TO = 20;

const ADDRESS = /^(?:"?([^"<]*?)"?\s*<)?([^\s<>@]+@[^\s<>@]+\.[^\s<>@]+)>?$/;

/** `Ad <adres>` ya da `adres` metnini çözer; geçersizse null. */
export function parseAddress(text: string): Address | null {
  const m = text.trim().match(ADDRESS);
  if (!m) return null;
  return { name: m[1]?.trim() || null, email: m[2] };
}

/** Hesap kimliğinde izin verilen karakterler (arka uçla aynı). */
const ACCOUNT_ID = /^[A-Za-z0-9._:-]{1,64}$/;

/** Sorgu dizgisindeki `from` parametresi: gönderen hesap kimliği; yoksa ya da bozuksa null. */
export function parseFromAccount(query: string): string | null {
  let params: URLSearchParams;
  try {
    params = new URLSearchParams(query);
  } catch {
    return null;
  }
  const id = params.get('from');
  return id && ACCOUNT_ID.test(id) ? id : null;
}

/** Sorgu dizgisindeki `to` (ya da `cc` / `bcc`) parametrelerinden alıcılar; bozuk olanlar atlanır. */
export function parseRecipients(query: string, key: 'to' | 'cc' | 'bcc' = 'to'): Address[] {
  const out: Address[] = [];
  let params: URLSearchParams;
  try {
    params = new URLSearchParams(query);
  } catch {
    return out;
  }
  for (const v of params.getAll(key).slice(0, MAX_PREFILL_TO)) {
    const a = parseAddress(v);
    if (a) out.push(a);
  }
  return out;
}

/** Önceden doldurulan konunun ve gövdenin en çok uzunluğu (karakter; arka uçla aynı). */
export const SUBJECT_MAX = 255;
export const BODY_MAX = 8000;

const CONTROL = /[\u0000-\u001f\u007f-\u009f]/g;

/** Konu tek satırdır: satır sonu ve denetim karakterleri boşluğa iner, boşluk dizileri teke. */
export function cleanSubject(text: string): string {
  const flat = text.replace(CONTROL, ' ').split(/\s+/).filter(Boolean).join(' ');
  return Array.from(flat).slice(0, SUBJECT_MAX).join('').trimEnd();
}

/** Gövde düz metindir: CRLF ve CR satır sonuna iner; sekme kalır, öteki denetim karakterleri atılır. */
export function cleanBody(text: string): string {
  const plain = text
    .replace(/\r\n?/g, '\n')
    .replace(CONTROL, (c) => (c === '\n' || c === '\t' ? c : ''));
  const body = Array.from(plain).slice(0, BODY_MAX).join('');
  return body.trim() ? body : '';
}

/** Sorgu dizgisindeki `subject` ve `body` parametreleri; yoksa boş metin. */
export function parsePrefillText(query: string): { subject: string; body: string } {
  let params: URLSearchParams;
  try {
    params = new URLSearchParams(query);
  } catch {
    return { subject: '', body: '' };
  }
  return { subject: cleanSubject(params.get('subject') ?? ''), body: cleanBody(params.get('body') ?? '') };
}
