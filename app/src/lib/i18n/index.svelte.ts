// Dil seçimi ve metin çevirisi.

import type { Language } from '../api/types';
import { fullTime } from '../util/format';
import { en } from './en';
import { tr, type MessageKey } from './tr';

const dictionaries: Record<Language, Record<MessageKey, string>> = { tr, en };

export const i18n = $state({ lang: 'tr' as Language });

export function setLanguage(lang: Language) {
  i18n.lang = lang;
  if (typeof document !== 'undefined') document.documentElement.lang = lang;
}

/** Sayıya göre seçilen biçim: `message[|s]`, `entr[y|ies]`. Sayı `n` ile verilir. */
const PLURAL = /\[([^\]|]*)\|([^\]|]*)\]/g;

/**
 * Metni çevirir; `{ad}` yer tutucularını doldurur. `[tekil|çoğul]` ayracı
 * `n` 1 ise tekil, değilse çoğul biçime döner (İngilizce için; Türkçede yok).
 */
export function t(key: MessageKey, params?: Record<string, string | number>): string {
  let text = dictionaries[i18n.lang][key] ?? tr[key] ?? key;
  if (text.includes('[')) {
    const one = params !== undefined && Number(params.n) === 1;
    text = text.replace(PLURAL, (_, single: string, many: string) => (one ? single : many));
  }
  if (!params) return text;
  return text.replace(/\{(\w+)\}/g, (_, k: string) => (k in params ? String(params[k]) : `{${k}}`));
}

export function locale(): string {
  return i18n.lang === 'tr' ? 'tr-TR' : 'en-GB';
}

/** Yerel dilde tam zaman ("Bugün 09:42", "Yarın 09:00"). */
export function when(ms: number, now = Date.now()): string {
  return fullTime(ms, now, locale(), { today: t('time.today'), yesterday: t('time.yesterday'), tomorrow: t('time.tomorrow') });
}

export type { MessageKey };
