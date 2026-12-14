import { describe, expect, it } from 'vitest';
import { BODY_MAX, MAX_PREFILL_TO, SUBJECT_MAX, parseAddress, parseFromAccount, parsePrefillText, parseRecipients } from './recipients';

describe('rota alıcıları', () => {
  it('ad ve adres çözülür', () => {
    expect(parseAddress('Ayşe Demir <ayse@ornek.com>')).toEqual({ name: 'Ayşe Demir', email: 'ayse@ornek.com' });
    expect(parseAddress('"Kerem" <kerem@ornek.com.tr>')).toEqual({ name: 'Kerem', email: 'kerem@ornek.com.tr' });
    expect(parseAddress(' murat@ornek.com.tr ')).toEqual({ name: null, email: 'murat@ornek.com.tr' });
    expect(parseAddress('bozuk adres')).toBeNull();
    expect(parseAddress('')).toBeNull();
  });

  it('sorgudaki to parametreleri okunur, bozuklar atlanır, sayı sınırlı', () => {
    const q = new URLSearchParams();
    q.append('to', 'Ayşe Demir <ayse@ornek.com>');
    q.append('to', 'yok');
    q.append('to', 'k@o.com');
    expect(parseRecipients(q.toString())).toEqual([
      { name: 'Ayşe Demir', email: 'ayse@ornek.com' },
      { name: null, email: 'k@o.com' },
    ]);
    expect(parseRecipients('')).toEqual([]);
    const many = new URLSearchParams();
    for (let i = 0; i < 40; i++) many.append('to', `k${i}@o.com`);
    expect(parseRecipients(many.toString())).toHaveLength(MAX_PREFILL_TO);
  });
});

describe('rota gönderen hesabı', () => {
  it('from parametresi yalnız güvenli kimlikse okunur', () => {
    expect(parseFromAccount('from=demo-is&to=a%40b.co')).toBe('demo-is');
    expect(parseFromAccount('to=a%40b.co')).toBeNull();
    expect(parseFromAccount('from=a%26to%3Dx')).toBeNull();
    expect(parseFromAccount('from=')).toBeNull();
  });
});

describe('rota bilgi alıcıları, konu ve gövde', () => {
  it('cc ve bcc parametreleri ayrı ayrı okunur', () => {
    const q = 'to=a%40o.com&cc=Ali+Kaya+%3Cali%40o.com%3E&cc=yok&bcc=g%40o.com';
    expect(parseRecipients(q, 'cc')).toEqual([{ name: 'Ali Kaya', email: 'ali@o.com' }]);
    expect(parseRecipients(q, 'bcc')).toEqual([{ name: null, email: 'g@o.com' }]);
    expect(parseRecipients(q)).toEqual([{ name: null, email: 'a@o.com' }]);
  });

  it('konu tek satır, gövde düz metin; ikisi de sınırlı', () => {
    const q = new URLSearchParams();
    q.append('subject', 'Toplantı\r\nnotu');
    q.append('body', 'Merhaba,\r\nyarın & sonra?\u0000');
    expect(parsePrefillText(q.toString())).toEqual({ subject: 'Toplantı notu', body: 'Merhaba,\nyarın & sonra?' });
    expect(parsePrefillText('to=a%40o.com')).toEqual({ subject: '', body: '' });
    const long = new URLSearchParams({ subject: 'k'.repeat(999), body: 'g'.repeat(20000) });
    const got = parsePrefillText(long.toString());
    expect(got.subject).toHaveLength(SUBJECT_MAX);
    expect(got.body).toHaveLength(BODY_MAX);
  });
});
