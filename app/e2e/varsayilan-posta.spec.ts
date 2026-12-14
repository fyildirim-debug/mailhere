import { expect, test } from '@playwright/test';
import type { MockBackend } from '../src/lib/api/mock';

declare global {
  interface Window {
    __mh: MockBackend;
  }
}

// Ayarlar › Genel: Mailhere işletim sisteminin varsayılan posta uygulaması
// yapılabilir (başka uygulamalardaki e-posta bağlantıları yazma penceresini açar).

async function openGeneral(page: import('@playwright/test').Page, query = '') {
  await page.goto(`/${query}#/main`);
  await page.getByRole('button', { name: 'Ayarlar' }).click();
  await expect(page.getByRole('heading', { level: 2, name: 'Genel' })).toBeVisible();
}

test('Linux: Varsayılan yap doğrudan ayarlar ve durum güncellenir', async ({ page }) => {
  await openGeneral(page);
  await expect(page.getByRole('heading', { level: 3, name: 'E-posta bağlantıları' })).toBeVisible();
  await expect(page.getByText('Varsayılan posta uygulaması', { exact: false })).toBeVisible();
  await expect(page.getByText('e-posta bağlantısına tıklayınca', { exact: false })).toBeVisible();
  const make = page.getByRole('button', { name: 'Varsayılan yap' });
  // Düğme satırı doldurmaz; içeriği kadar yer tutar.
  expect((await make.boundingBox())!.width).toBeLessThan(220);
  await make.click();
  await expect(page.getByText('Mailhere varsayılan', { exact: true })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Varsayılan yap' })).toHaveCount(0);
  expect(await page.evaluate(() => window.__mh.state.defaultMail.isDefault)).toBe(true);
});

test('Windows: düğme sistem ayarlarını açar; seçim yapılıp dönünce durum yenilenir', async ({ page }) => {
  await openGeneral(page, '?varsayilan=ayar');
  const open = page.getByRole('button', { name: 'Windows ayarlarını aç' });
  await expect(open).toBeVisible();
  await expect(page.getByText('MAILTO', { exact: false })).toBeVisible();
  await open.click();
  // Varsayılanı uygulama değiştiremez: düğme durur.
  await expect(open).toBeVisible();
  expect(await page.evaluate(() => window.__mh.state.defaultMail.settingsOpened)).toBe(1);
  // Kullanıcı Windows ayarlarında Mailhere'yi seçip pencereye döner.
  await page.evaluate(() => {
    window.__mh.state.defaultMail.isDefault = true;
    window.dispatchEvent(new Event('focus'));
  });
  await expect(page.getByText('Mailhere varsayılan', { exact: true })).toBeVisible();
  await expect(open).toHaveCount(0);
});

test('zaten varsayılansa düğme yerine durum görünür', async ({ page }) => {
  await openGeneral(page, '?varsayilan=evet');
  await expect(page.getByText('Mailhere varsayılan', { exact: true })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Varsayılan yap' })).toHaveCount(0);
});
