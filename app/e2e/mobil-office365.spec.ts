import { expect, test } from '@playwright/test';

test('Office 365: dar ekranda adres yazmadan iş hesabı seçilir', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await page.goto('/?kabuk=mobil&bos#/main');
  const office = page.getByRole('button', { name: /Office 365/ });
  await expect(office).toBeVisible();
  expect((await office.boundingBox())!.height).toBeGreaterThanOrEqual(44);
  await office.click();
  await expect(page.getByLabel('E-posta adresi (isteğe bağlı)')).toHaveValue('');
  await page.getByRole('button', { name: 'Microsoft ile devam et' }).click();
  await expect(page.getByText(/furkan@ornek.com/)).toBeVisible();
  expect(await page.locator('.form').evaluate(el => el.scrollWidth - el.clientWidth)).toBe(0);
  await page.getByRole('button', { name: 'Hesabı ekle' }).click();
  await expect(page.getByRole('heading', { name: 'Hazırsın' })).toBeVisible();
});
