import { expect, test } from '@playwright/test';
import type { MockBackend } from '../src/lib/api/mock';

declare global {
  interface Window {
    __mh: MockBackend;
  }
}

test('Office 365: özel alan adıyla Microsoft onayı ve hesap ekleme', async ({ page }) => {
  await page.goto('/?bos#/main');
  await page.getByLabel('E-posta adresi').fill('ada@okul.edu.tr');
  await page.getByRole('button', { name: /Office 365/ }).click();
  const email = page.getByLabel('E-posta adresi (isteğe bağlı)');
  await expect(email).toHaveValue('ada@okul.edu.tr');
  await email.fill('eksik@');
  await email.press('Enter');
  await expect(page.getByRole('alert')).toBeVisible();
  await email.fill('ada@okul.edu.tr');
  await page.getByRole('button', { name: 'Microsoft ile devam et' }).click();
  await expect(page.getByRole('heading', { name: 'Office 365 girişi tamam' })).toBeVisible();
  await expect(page.getByText(/ada@okul.edu.tr/)).toBeVisible();
  await expect(page.locator('input[type=password]')).toHaveCount(0);
  await page.getByRole('button', { name: 'Hesabı ekle' }).click();
  await expect(page.getByRole('heading', { name: 'Hazırsın' })).toBeVisible();
  expect(await page.evaluate(() => window.__mh.state.accounts[0])).toMatchObject({
    auth: 'microsoft', email: 'ada@okul.edu.tr',
    imap: { host: 'outlook.office365.com', port: 993, security: 'tls' },
    smtp: { host: 'smtp.office365.com', port: 587, security: 'starttls' },
  });
});

test('onmicrosoft.com doğrudan iş hesabına gider, geri dönüş geç gelen izni yok sayar', async ({ page }) => {
  await page.goto('/?bos#/main');
  const email = page.locator('#onb-email');
  await email.fill('ada@okul.onmicrosoft.com');
  await email.press('Enter');
  await page.getByRole('button', { name: 'Microsoft ile devam et' }).click();
  await page.getByRole('button', { name: 'Geri' }).click();
  await page.getByRole('button', { name: 'Geri' }).click();
  await expect(email).toHaveValue('ada@okul.onmicrosoft.com');
  await page.getByRole('button', { name: 'Outlook.com' }).click();
  await expect(page.getByRole('heading', { name: 'Microsoft girişi tamam' })).toBeVisible();
});

test('istemci kimliği yoksa Office 365 parola istemez, tarayıcı açmaz', async ({ page }) => {
  await page.goto('/#/main');
  await page.waitForFunction(() => !!window.__mh);
  await page.evaluate(() => {
    const backend = window.__mh;
    const call = backend.call.bind(backend);
    backend.call = ((name, args) => name === 'oauth_providers' ? Promise.resolve([]) : call(name, args)) as MockBackend['call'];
  });
  await page.getByRole('button', { name: 'Hesap ekle' }).first().click();
  await page.getByRole('button', { name: /Office 365/ }).click();
  await expect(page.getByText(/Microsoft Entra/)).toBeVisible();
  await expect(page.locator('input')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Microsoft ile devam et' })).toHaveCount(0);
});

test('Microsoft izni reddedilirse iş hesabıyla yeniden denenebilir', async ({ page }) => {
  await page.goto('/?bos#/main');
  await page.getByRole('button', { name: /Office 365/ }).click();
  await page.evaluate(() => {
    const backend = window.__mh;
    const call = backend.call.bind(backend);
    let first = true;
    backend.call = (name, args) => {
      if (name === 'oauth_sign_in' && first) {
        first = false;
        return Promise.reject({ code: 'auth', message: 'Microsoft girişi onaylanmadı.' });
      }
      return call(name, args);
    };
  });
  await page.getByRole('button', { name: 'Microsoft ile devam et' }).click();
  await expect(page.getByRole('alert')).toHaveText('Microsoft girişi onaylanmadı.');
  await page.getByRole('button', { name: 'Yeniden dene' }).click();
  await expect(page.getByText(/furkan@ornek.com/)).toBeVisible();
});

test('beş giriş seçeneği aynı boyut ve görsel ağırlıkta', async ({ page }) => {
  await page.goto('/?bos#/main');
  const options = page.locator('.alts button');
  await expect(options).toHaveCount(5);
  await expect(options.first()).toBeEnabled();
  const styles = await options.evaluateAll(buttons => buttons.map(button => {
    const { width, height } = button.getBoundingClientRect();
    const { backgroundColor, border, color, fontSize, fontWeight } = getComputedStyle(button);
    const icon = getComputedStyle(button.querySelector('svg')!);
    return { width, height, backgroundColor, border, color, fontSize, fontWeight, icon: [icon.color, icon.width] };
  }));
  for (const style of styles) expect(style).toEqual(styles[0]);
});
