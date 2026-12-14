import { expect, test, type Page } from '@playwright/test';
import type { MockBackend } from '../src/lib/api/mock';

declare global {
  interface Window {
    __mh: MockBackend;
  }
}

// Mobil yazma ekranı (Pixel 7, `?kabuk=mobil`): yüzen düğme → yaz → gönder →
// geri alma toast'ı (taslak olarak yeniden açılır), yanıt ön dolgusu, iletme
// ekleri ve ek ekleme düğmesi, geri tuşunda taslak, Android `mh:navigate` rotası,
// son yazışılan kişi çipleri, Gönder'e uzun basışla "sonra gönder".

const list = (page: Page) => page.getByRole('region', { name: 'Posta listesi' });
const row = (page: Page, text: string) => list(page).getByText(text, { exact: true });
const bar = (page: Page) => page.getByRole('toolbar', { name: 'Posta eylemleri' });
const toast = (page: Page, text: string | RegExp) => page.getByRole('status').filter({ hasText: text });
const body = (page: Page) => page.getByRole('textbox', { name: 'Posta metni' });
const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name, exact: true });

/** Okuma şeridinin "Diğer eylemler" alt sayfasından bir eylem seçer (tümüne yanıtla, ilet). */
async function moreAction(page: Page, name: string) {
  await bar(page).getByRole('button', { name: 'Diğer eylemler' }).click();
  await page.getByRole('dialog', { name: 'Diğer eylemler' }).getByRole('menuitem', { name, exact: true }).click();
}

test.beforeEach(async ({ page }) => {
  await page.goto('#/main');
  await expect(heading(page, 'Gelen Kutusu')).toBeVisible();
});

test('yeni posta: yaz, gönder, listeye dön; geri al taslak olarak yeniden açar', async ({ page }) => {
  await page.getByRole('button', { name: 'Yeni posta' }).click();
  await expect(heading(page, 'Yeni posta')).toBeVisible();
  // Gönder uygulama çubuğunda, pencere düğmeleri yok.
  const send = page.getByRole('button', { name: 'Gönder', exact: true });
  await expect(send).toBeVisible();
  await expect(page.getByRole('button', { name: 'Kapat', exact: true })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Sonra gönder' })).toBeVisible();

  await send.click();
  await expect(page.getByRole('alert')).toContainText('En az bir alıcı');
  const to = page.locator('#compose-to');
  await to.fill('kerem.aydin@ornek.com.tr');
  await to.press('Enter');
  await expect(page.getByRole('button', { name: 'kerem.aydin@ornek.com.tr alıcısını kaldır' })).toBeVisible();
  await page.locator('#compose-subject').fill('Plan');
  await body(page).fill('Merhaba');
  await send.click();

  await expect(toast(page, 'Giden kutusunda')).toBeVisible();
  await expect(heading(page, 'Yeni posta')).toHaveCount(0);
  await expect(heading(page, 'Gelen Kutusu')).toBeVisible();

  await page.getByRole('button', { name: 'Geri al' }).click();
  await expect(heading(page, 'Taslak')).toBeVisible();
  await expect(page.locator('#compose-subject')).toHaveValue('Plan');
  await expect(body(page)).toHaveValue('Merhaba');
  await expect(page.getByRole('button', { name: 'Kerem Aydın alıcısını kaldır' }).or(page.getByRole('button', { name: 'kerem.aydin@ornek.com.tr alıcısını kaldır' }))).toBeVisible();
  await expect(toast(page, 'taslak olarak açıldı')).toBeVisible();
});

test('tümüne yanıt alıcıları ve alıntıyı doldurur; değişiklik yoksa kapatınca taslak oluşmaz', async ({ page }) => {
  await row(page, 'Re: Q4 bütçe taslağı').click();
  await moreAction(page, 'Tümünü yanıtla');
  await expect(heading(page, 'Yanıt')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Kerem Aydın alıcısını kaldır' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Ayşe Demir alıcısını kaldır' })).toBeVisible();
  await expect(page.locator('#compose-subject')).toHaveValue('Re: Q4 bütçe taslağı');
  await expect(body(page)).toHaveValue(/> Merhaba,/);

  await page.getByRole('button', { name: 'Yazmayı kapat' }).click();
  await expect(page.getByRole('heading', { level: 2, name: 'Re: Q4 bütçe taslağı' })).toBeVisible();
  const drafts = await page.evaluate(() => window.__mh.state.messages.filter((m) => m.subject === 'Re: Q4 bütçe taslağı').length);
  // Konuşmanın bu konulu iki iletisi; yeni taslak yok.
  expect(drafts).toBe(2);
});

test('iletme özgün ekleri taşır; ek ekleme düğmesi çalışır', async ({ page }) => {
  await row(page, 'Re: Q4 bütçe taslağı').click();
  await moreAction(page, 'İlet');
  await expect(heading(page, 'İlet')).toBeVisible();
  await expect(page.locator('#compose-subject')).toHaveValue('Fwd: Q4 bütçe taslağı');
  await expect(page.getByText('Butce_Q4_taslak.xlsx')).toBeVisible();
  await expect(page.getByText('Sunum_ozeti.pdf')).toBeVisible();
  const attach = page.getByRole('button', { name: 'Dosya ekle' });
  await expect(attach).toBeEnabled();
  // Sahte arka uçta seçici boş döner; hata gösterilmez.
  await attach.click();
  await expect(page.getByRole('alert')).toHaveCount(0);
  await expect(heading(page, 'İlet')).toBeVisible();
});

test('sonra gönder alt sayfada; zamanlanınca durum satırı gösterir', async ({ page }) => {
  await page.getByRole('button', { name: 'Yeni posta' }).click();
  await page.getByRole('button', { name: 'Sonra gönder' }).click();
  const sheet = page.getByRole('dialog', { name: 'Sonra gönder' });
  await expect(sheet).toBeVisible();
  await expect(sheet.getByRole('group', { name: 'Yanıt gelmezse hatırlat' })).toBeVisible();
  await sheet.getByRole('menuitem', { name: /Yarın sabah/ }).click();
  await expect(sheet).toBeHidden();
  await expect(page.getByText(/^Zamanlandı · /)).toBeVisible();
  await expect(page.getByRole('button', { name: 'Vazgeç' })).toBeVisible();
});

test('kapatınca alıcı alanında yazılı duran adres taslağa alıcı olarak yazılır; adres olmayan yazı toast ile söylenir', async ({ page }) => {
  const draftTo = (email: string) =>
    page.evaluate((e) => {
      const mh = window.__mh;
      const boxes = mh.state.mailboxes.filter((b) => b.role === 'drafts').map((b) => b.id);
      return mh.state.messages.filter((m) => boxes.includes(m.mailboxId) && m.to.some((a) => a.email === e)).map((m) => m.to.map((a) => a.email));
    }, email);
  // Kapat düğmesi: adres yazıldı, Enter'a basılmadı.
  await page.getByRole('button', { name: 'Yeni posta' }).click();
  await page.locator('#compose-to').fill('yeni.kisi@ornek.com.tr');
  await page.getByRole('button', { name: 'Yazmayı kapat' }).click();
  await expect(toast(page, 'Taslaklara kaydedildi')).toBeVisible();
  await expect(heading(page, 'Gelen Kutusu')).toBeVisible();
  await expect.poll(() => draftTo('yeni.kisi@ornek.com.tr')).toEqual([['yeni.kisi@ornek.com.tr']]);

  // Geri tuşu: geçerli adres taslağa girer; adres olmayan parça yazılamaz, sessizce de kaybolmaz.
  await page.getByRole('button', { name: 'Yeni posta' }).click();
  await page.locator('#compose-to').fill('ikinci@ornek.com.tr, ahmet@firma');
  await page.goBack();
  await expect(toast(page, 'Taslaklara kaydedildi. Kime alanındaki "ahmet@firma" geçerli bir adres olmadığı için alıcılara eklenmedi.')).toBeVisible();
  await expect.poll(() => draftTo('ikinci@ornek.com.tr')).toEqual([['ikinci@ornek.com.tr']]);

  // Yalnız adres olmayan yazı: taslak oluşmaz, yazının eklenmediği söylenir.
  const before = await page.evaluate(() => window.__mh.state.messages.length);
  await page.getByRole('button', { name: 'Yeni posta' }).click();
  await page.locator('#compose-to').fill('ahmet@firma');
  await page.goBack();
  await expect(toast(page, 'Kime alanındaki "ahmet@firma" geçerli bir adres olmadığı için alıcılara eklenmedi.')).toBeVisible();
  await expect(toast(page, 'Taslaklara kaydedildi')).toHaveCount(0);
  expect(await page.evaluate(() => window.__mh.state.messages.length)).toBe(before);
});

test('geri tuşu: değişiklik taslağa yazılır; taslak listeden açılıp düzenlenir', async ({ page }) => {
  await page.getByRole('button', { name: 'Yeni posta' }).click();
  await page.locator('#compose-subject').fill('Taslak deneme');
  await body(page).fill('Yarın devam ederim.');
  await page.goBack();
  await expect(toast(page, 'Taslaklara kaydedildi')).toBeVisible();
  await expect(heading(page, 'Gelen Kutusu')).toBeVisible();
  await expect.poll(() => page.evaluate(() => window.__mh.state.messages.filter((m) => m.subject === 'Taslak deneme').length)).toBe(1);

  await page.getByRole('button', { name: 'Menü', exact: true }).click();
  await page.getByRole('dialog', { name: 'Kutular ve hesaplar' }).getByRole('button', { name: /Taslaklar/ }).click();
  await expect(heading(page, 'Taslaklar')).toBeVisible();
  await row(page, 'Taslak deneme').click();
  // Taslağın okuma ekranı: alt çubukta Düzenle ve Sil.
  await bar(page).getByRole('button', { name: 'Düzenle' }).click();
  await expect(heading(page, 'Taslak')).toBeVisible();
  await expect(page.locator('#compose-subject')).toHaveValue('Taslak deneme');
  await expect(body(page)).toHaveValue('Yarın devam ederim.');
});

test('mh:navigate olayı (Android open_compose) yazma rotasını açar', async ({ page }) => {
  await page.evaluate(() =>
    window.__mh.emit('mh:navigate', { route: 'compose/new/0?from=demo-is&to=Elif%20%C5%9Eahin%20%3Celif.sahin%40hukukbiz.com.tr%3E' }),
  );
  await expect(heading(page, 'Yeni posta')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Elif Şahin alıcısını kaldır' })).toBeVisible();
  await expect(page.locator('#compose-from')).toHaveValue('demo-is');

  // Yazma açıkken gelen istek ekranın yerine geçer; geri tek adımda listeye döner.
  await page.evaluate(() => window.__mh.emit('mh:navigate', { route: 'compose/forward/3' }));
  await expect(heading(page, 'İlet')).toBeVisible();
  await expect(page.locator('#compose-subject')).toHaveValue('Fwd: Q4 bütçe taslağı');
  await page.goBack();
  await expect(heading(page, 'Gelen Kutusu')).toBeVisible();
});

test('Kime boş ve odaktayken son yazışılan kişiler çip olarak gelir; dokununca alıcı olur', async ({ page }) => {
  await page.getByRole('button', { name: 'Yeni posta' }).click();
  await expect(heading(page, 'Yeni posta')).toBeVisible();
  const to = page.locator('#compose-to');
  await expect(to).toBeFocused();
  const recent = page.getByRole('group', { name: 'Son yazıştıkların' });
  await expect(recent).toBeVisible();
  // En çok 5 kişi; önce gönderilmiş postaların alıcıları, hesapların kendi adresleri yok.
  const chips = recent.getByRole('button');
  // Tanıtım verisinde dört kişi var (gönderilenlerin alıcıları önce); en çok beş gösterilir.
  await expect(chips).toHaveCount(4);
  await expect(chips.first()).toHaveText(/Kerem Aydın|Murat/);
  await expect(recent.getByRole('button', { name: 'Furkan' })).toHaveCount(0);
  for (const chip of await chips.all()) expect(Math.round((await chip.boundingBox())!.height)).toBeGreaterThanOrEqual(40);

  const first = (await chips.first().locator('.trunc').textContent())!.trim();
  await chips.first().click();
  await expect(page.getByRole('button', { name: `${first} alıcısını kaldır` })).toBeVisible();
  await expect(recent).toHaveCount(0);
  await expect(to).toBeFocused();
  // Alıcı kaldırılınca öneriler geri gelir; yazmaya başlayınca kalkar.
  await page.getByRole('button', { name: `${first} alıcısını kaldır` }).click();
  await to.focus();
  await expect(recent).toBeVisible();
  await to.fill('el');
  await expect(recent).toHaveCount(0);
  // Konuya geçince (odak gidince) öneriler görünmez.
  await to.fill('');
  await page.locator('#compose-subject').click();
  await expect(recent).toHaveCount(0);
});

test('Gönder’e uzun basış “sonra gönder” alt sayfasını açar, göndermez', async ({ page }) => {
  await page.getByRole('button', { name: 'Yeni posta' }).click();
  const send = page.getByRole('button', { name: 'Gönder', exact: true });
  await send.click({ delay: 650 });
  const sheet = page.getByRole('dialog', { name: 'Sonra gönder' });
  await expect(sheet).toBeVisible();
  // Uzun basış gönderim denemesi yapmaz (alıcı yok uyarısı çıkmaz) ve onay titreşimi ister.
  await expect(page.getByRole('alert')).toHaveCount(0);
  expect(await page.evaluate(() => window.__mh.state.haptics)).toContain('confirm');
  await sheet.getByRole('menuitem', { name: /Yarın sabah/ }).click();
  await expect(page.getByText(/^Zamanlandı · /)).toBeVisible();
  // Kısa dokunuş göndermeyi dener.
  await send.click();
  await expect(page.getByRole('alert')).toContainText('En az bir alıcı');
});
