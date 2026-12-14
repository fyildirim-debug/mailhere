import { afterEach, describe, expect, it } from 'vitest';
import { en } from './en';
import { tr } from './tr';
import { setLanguage, t } from './index.svelte';

const holes = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

describe('dil sözlükleri', () => {
  it('aynı anahtarlar', () => {
    expect(Object.keys(en).sort()).toEqual(Object.keys(tr).sort());
  });

  it('aynı yer tutucular', () => {
    for (const k of Object.keys(tr) as (keyof typeof tr)[]) {
      expect(holes(en[k]), k).toEqual(holes(tr[k]));
    }
  });

  it('boş metin yok', () => {
    for (const [k, v] of Object.entries(tr)) expect(v.trim(), k).not.toBe('');
    for (const [k, v] of Object.entries(en)) expect(v.trim(), k).not.toBe('');
  });
});

describe('tekil ve çoğul', () => {
  afterEach(() => setLanguage('tr'));

  it('İngilizcede bir öğe tekil, ötekiler çoğul yazılır', () => {
    setLanguage('en');
    expect(t('read.attachments', { n: 1, size: '386 KB' })).toBe('1 attachment · 386 KB');
    expect(t('read.attachments', { n: 3, size: '2 MB' })).toBe('3 attachments · 2 MB');
    expect(t('read.thread', { n: 1 })).toBe('1 message');
    expect(t('read.thread', { n: 0 })).toBe('0 messages');
    expect(t('bulk.archived', { n: 1 })).toBe('1 message archived');
  });

  it('Türkçede sayı metni değiştirmez', () => {
    expect(t('read.attachments', { n: 1, size: '386 KB' })).toBe('1 ek · 386 KB');
    expect(t('read.attachments', { n: 3, size: '2 MB' })).toBe('3 ek · 2 MB');
  });

  it('sözlükte sayısı verilmeyen çoğul ayracı kalmaz', () => {
    for (const [k, v] of Object.entries(en)) {
      if (v.includes('[')) expect(v, k).toMatch(/\{n\}/);
    }
    for (const [k, v] of Object.entries(tr)) expect(v, k).not.toMatch(/\[[^\]]*\|[^\]]*\]/);
  });
});
