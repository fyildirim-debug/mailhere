import { describe, expect, it } from 'vitest';
import { createDemoDataEn } from './demo-data.en';
import { createMockBackend } from './mock';

// İngilizce örnek veri (Mağaza ekran görüntüleri): tutarlı ve Türkçe sızıntısız.
describe('İngilizce örnek veri', () => {
  const now = new Date('2026-10-21T10:00:00');
  const data = createDemoDataEn(now);

  it('her posta var olan bir hesaba ve kutuya bağlıdır; kimlikler tekildir', () => {
    const accounts = new Set(data.accounts.map((a) => a.id));
    const boxes = new Set(data.mailboxes.map((b) => b.id));
    expect(data.messages.length).toBeGreaterThanOrEqual(15);
    for (const m of data.messages) {
      expect(accounts.has(m.accountId), m.subject).toBe(true);
      expect(boxes.has(m.mailboxId), m.subject).toBe(true);
      for (const t of m.tags) expect(data.tags.some((x) => x.id === t), m.subject).toBe(true);
    }
    expect(new Set(data.messages.map((m) => m.id)).size).toBe(data.messages.length);
    expect(new Set(data.mailboxes.map((b) => b.id)).size).toBe(data.mailboxes.length);
  });

  it('görünen metinlerde Türkçe yok', () => {
    const text = JSON.stringify({
      accounts: data.accounts.map((a) => [a.name, a.displayName, a.signatures]),
      boxes: data.mailboxes.map((b) => b.name),
      tags: data.tags.map((t) => t.name),
      mail: data.messages.map((m) => [m.from.name, m.subject, m.bodyText, m.bodyHtml, m.attachments.map((a) => a.name)]),
    });
    expect(text).not.toMatch(/[ğĞşŞıİçÇöÖüÜ]/);
    expect(text).not.toMatch(/\b(Gelen Kutusu|Merhaba|Selam|fatura)\b/i);
  });

  it('gelen kutusu güncel görünür: bugün gelen postalar, okunmamışlar, kod ve ek', () => {
    const inbox = data.messages.filter((m) => m.mailboxId.endsWith(':INBOX'));
    const today = inbox.filter((m) => new Date(m.date).toDateString() === now.toDateString());
    expect(today.length).toBeGreaterThanOrEqual(4);
    expect(inbox.some((m) => m.unread)).toBe(true);
    expect(inbox.some((m) => m.otp)).toBe(true);
    expect(inbox.some((m) => m.hasAttachments)).toBe(true);
    expect(inbox.every((m) => m.date <= now.getTime())).toBe(true);
  });

  it('sahte arka uç verilen örnek veriyle açılır', async () => {
    const mh = createMockBackend({ now, data });
    const accounts = await mh.call('accounts_list');
    expect(accounts.map((a) => a.name)).toEqual(['Work', 'Personal']);
    const boxes = await mh.call('mailboxes_list');
    expect(boxes.find((b) => b.id === 'demo-is:INBOX')?.name).toBe('Inbox');
    expect(mh.state.messages.some((m) => m.subject === 'Re: Q4 budget draft')).toBe(true);
    // Örnek kurallar Türkçe veriye bağlıdır; başka veriyle gelmez.
    expect(mh.state.rules).toEqual([]);
  });
});
