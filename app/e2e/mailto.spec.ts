import { expect, test } from '@playwright/test';
import type { MockBackend } from '../src/lib/api/mock';

declare global {
  interface Window {
    __mh: MockBackend;
  }
}

// Postadaki `mailto:` bağlantısı işletim sisteminin e-posta programına gitmez:
// Mailhere'nin yazma penceresi alıcısı dolu açılır (gönderen, okunan postanın hesabı).

test('postadaki mailto bağlantısı Mailhere yazma penceresini alıcıyla açar', async ({ page }) => {
  await page.goto('/#/main');
  await page.getByRole('region', { name: 'Posta listesi' }).getByText('Renk, ışık ve odak').click();
  const link = page.frameLocator('iframe[title="Posta içeriği"]').getByRole('link', { name: 'Ayrıl' });
  await expect(link).toHaveAttribute('href', /^mailto:ayril@tasarimnotlari\.co/);

  const popupPromise = page.waitForEvent('popup');
  await link.click();
  const popup = await popupPromise;
  await popup.waitForLoadState();

  // Yazma rotası: yeni posta, alıcı sorguda; dış program adresi (mailto:) açılmadı.
  expect(popup.url()).toContain('#/compose/new/0?');
  expect(new URL(popup.url().replace('/#/', '/')).searchParams.getAll('to')).toEqual(['ayril@tasarimnotlari.co']);
  await expect(popup.getByRole('button', { name: 'ayril@tasarimnotlari.co alıcısını kaldır' })).toBeVisible();
  // Gönderen: okunan postanın hesabı.
  const accountId = await page.evaluate(() => window.__mh.state.messages.find((m) => m.subject === 'Renk, ışık ve odak')!.accountId);
  expect(new URL(popup.url().replace('/#/', '/')).searchParams.get('from')).toBe(accountId);
  await expect(popup.locator('#compose-from')).toHaveValue(accountId);
  // Bağlantıdaki konu da taşınır (`?subject=ayril`).
  await expect(popup.locator('#compose-subject')).toHaveValue('ayril');
});

// İşletim sisteminin e-posta bağlantısı (`mailhere mailto:…`) yazma penceresini
// bu rotayla açar: bilgi, gizli, konu ve gövde dolu gelir.
test('yazma rotası bilgi ve gizli alıcıyı, konuyu ve gövdeyi doldurur', async ({ page }) => {
  const q = new URLSearchParams();
  q.append('to', 'Ayşe Demir <ayse@ornek.com>');
  q.append('cc', 'ali@ornek.org');
  q.append('bcc', 'gizli@ornek.com');
  q.append('subject', 'Toplantı notu');
  q.append('body', 'Merhaba,\nyarın görüşelim.');
  await page.goto(`/#/compose/new/0?${q}`);

  await expect(page.getByRole('button', { name: 'Ayşe Demir alıcısını kaldır' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'ali@ornek.org alıcısını kaldır' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'gizli@ornek.com alıcısını kaldır' })).toBeVisible();
  await expect(page.locator('#compose-subject')).toHaveValue('Toplantı notu');
  const body = page.getByRole('textbox', { name: 'Posta metni' });
  await expect(body).toHaveValue('Merhaba,\nyarın görüşelim.');
  // Alıcı dolu geldiğinden imleç gövdenin sonunda bekler.
  await expect(body).toBeFocused();
  expect(await body.evaluate((el: HTMLTextAreaElement) => el.selectionStart)).toBe('Merhaba,\nyarın görüşelim.'.length);

  // Hazır gelen içerik değişiklik sayılmaz: dokunmadan kapatınca taslak kalmaz.
  const drafts = () => page.evaluate(() => window.__mh.state.messages.filter((m) => m.subject === 'Toplantı notu').length);
  await page.evaluate(() => window.dispatchEvent(new Event('mh-close-requested')));
  await page.waitForTimeout(300);
  expect(await drafts()).toBe(0);
});
