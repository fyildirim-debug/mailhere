// Mağaza ekran görüntülerini üretir (Microsoft Store girişi; docs/MAGAZA.md):
//   node scripts/magaza-ekran.mjs                 # İngilizce, docs/magaza/en
//   node scripts/magaza-ekran.mjs --dil tr        # Türkçe, docs/magaza/tr
//   node scripts/magaza-ekran.mjs --cikti <dizin>
//
// Arayüz tarayıcıda sahte arka uçla açılır (ağ, hesap, gerçek posta yok):
// İngilizce için `?ornek=en` örnek verisi (app/src/lib/api/demo-data.en.ts),
// Türkçe için varsayılan örnek veri. Görüntüler 1366×768 pencerenin iki kat
// yoğunluklu hâlidir (2732×1536 PNG; Mağaza en az 1366×768 ister, en çok
// 3840×2160 kabul eder). Çizim için Playwright'ın Chromium'u kullanılır
// (arayüz testleriyle aynı bağımlılık; ek paket yok).
//
// Görüntüler uygulamanın gerçek arayüzüdür; yalnız veri örnektir. Yazma
// penceresi ayrı bir penceredir: kendi boyutunda çekilir ve ana pencerenin
// üstüne, masaüstünde durduğu gibi yerleştirilir.

import { spawn } from 'node:child_process';
import { existsSync, mkdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const app = join(root, 'app');
const require = createRequire(join(app, 'package.json'));
const { chromium } = require('@playwright/test');

const args = process.argv.slice(2);
const arg = (name, fallback) => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 && args[i + 1] ? args[i + 1] : fallback;
};
const lang = arg('dil', 'en');
if (lang !== 'en' && lang !== 'tr') {
  console.error('--dil en ya da tr olmalı');
  process.exit(2);
}
const out = resolve(arg('cikti', join(root, 'docs', 'magaza', lang)));
const port = Number(arg('kapi', 5188));
const SIZE = { width: 1366, height: 768 };
// Kurulu Chromium (bulut ortamı) varsa o kullanılır (app/playwright.config.ts ile aynı).
const localChromium = '/opt/pw-browsers/chromium';
const executablePath = process.env.PW_CHROMIUM ?? (existsSync(localChromium) ? localChromium : undefined);
/** Yazma penceresinin masaüstündeki boyutu (src-tauri/src/windows.rs). */
const COMPOSE = { width: 820, height: 660 };

/** Dile göre arayüz metinleri (düğme ve başlık adları; i18n sözlükleriyle aynı). */
const T = {
  en: {
    opened: 'Re: Q4 budget draft', dark: 'Contract ready to sign', search: 'has:attachment', account: 'Personal', junk: 'Junk',
    suspicious: 'Your card has been temporarily blocked', settings: 'Settings',
    to: 'daniel.reed@example.com', subject: 'Notes from Thursday',
    body: 'Hi Daniel,\n\nThanks for the draft. Two notes before Thursday:\n\n1. Let’s move half of the server refresh into Q1.\n2. I’d keep the marketing line as it is.\n\nTalk soon,\nAlex',
  },
  tr: {
    opened: 'Re: Q4 bütçe taslağı', dark: 'Sözleşme imzaya hazır', search: 'has:attachment', account: 'Kişisel', junk: 'İstenmeyen',
    suspicious: 'Kartınız geçici olarak kapatıldı', settings: 'Ayarlar',
    to: 'kerem.aydin@ornek.com.tr', subject: 'Perşembe notları',
    body: 'Kerem selam,\n\nTaslak için teşekkürler. Perşembeden önce iki not:\n\n1. Sunucu yenilemenin yarısını ilk çeyreğe alalım.\n2. Pazarlama kalemi olduğu gibi kalsın.\n\nGörüşmek üzere,\nFurkan',
  },
}[lang];

const query = lang === 'en' ? '?ornek=en' : '';
const url = (hash) => `http://localhost:${port}/${query}#/${hash}`;

function startServer() {
  const child = spawn('pnpm', ['exec', 'vite', '--port', String(port), '--strictPort'], { cwd: app, stdio: 'ignore' });
  return child;
}

async function waitForServer() {
  for (let i = 0; i < 120; i++) {
    try {
      const r = await fetch(`http://localhost:${port}/`);
      if (r.ok) return;
    } catch {
      /* henüz açılmadı */
    }
    await new Promise((r) => setTimeout(r, 500));
  }
  throw new Error(`arayüz sunucusu ${port} kapısında açılmadı`);
}

/** Dil ve tema, sayfa açılmadan önce sahte arka ucun ayarına yazılır. */
async function newPage(browser, theme, viewport = SIZE) {
  const context = await browser.newContext({
    viewport,
    deviceScaleFactor: 2,
    locale: lang === 'en' ? 'en-US' : 'tr-TR',
    colorScheme: theme,
    reducedMotion: 'reduce',
  });
  await context.addInitScript(
    ([language, th]) => {
      localStorage.setItem('mailhere.mock.settings', JSON.stringify({ language, theme: th }));
      localStorage.setItem('mailhere.ui-hint', JSON.stringify({ language, theme: th }));
    },
    [lang, theme],
  );
  const page = await context.newPage();
  return page;
}

async function openMain(page) {
  await page.goto(url('main'));
  await page.getByText(T.opened, { exact: true }).first().waitFor();
  await page.evaluate(() => document.fonts.ready);
}

async function shot(page, name) {
  // Odak ve imleç görüntüye girmesin (odaktaki satır eylem düğmelerini gösterir); geçişler bitsin.
  await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined));
  await page.mouse.move(0, 0);
  await page.waitForTimeout(350);
  await page.screenshot({ path: join(out, name) });
  console.log(`  ${name}`);
}

async function main() {
  mkdirSync(out, { recursive: true });
  const server = startServer();
  let browser;
  try {
    await waitForServer();
    browser = await chromium.launch({ executablePath });

    // 1 · Gelen kutusu ve okuma (açık tema).
    let page = await newPage(browser, 'light');
    await openMain(page);
    await page.getByText(T.opened, { exact: true }).first().click();
    await shot(page, '01-gelen-kutusu.png');

    // 2 · Arama: ek taşıyan postalar.
    await page.keyboard.press('/');
    await page.keyboard.type(T.search);
    await page.keyboard.press('Enter');
    await page.waitForTimeout(400);
    await shot(page, '02-arama.png');
    await page.context().close();

    // 3 · Şüpheli posta uyarısı (İstenmeyen kutusu).
    page = await newPage(browser, 'light');
    await openMain(page);
    // İstenmeyen kutusu hesabın klasör ağacındadır: hesap açılır, kutu seçilir.
    await page.locator('.group-toggle', { hasText: T.account }).click();
    await page.locator('.folder', { hasText: T.junk }).getByRole('button').first().click();
    await page.getByText(T.suspicious, { exact: true }).first().click();
    await shot(page, '03-supheli-posta.png');
    await page.context().close();

    // 4 · Koyu tema.
    page = await newPage(browser, 'dark');
    await openMain(page);
    await page.getByText(T.dark, { exact: true }).first().click();
    await shot(page, '04-koyu-tema.png');
    await page.context().close();

    // 5 · Yazma penceresi, ana pencerenin üstünde.
    const compose = await newPage(browser, 'light', COMPOSE);
    const q = new URLSearchParams({ to: T.to, subject: T.subject, body: T.body });
    await compose.goto(url(`compose/new/0?${q}`));
    await compose.getByRole('textbox').first().waitFor();
    await compose.evaluate(() => document.fonts.ready);
    await compose.mouse.move(0, 0);
    await compose.waitForTimeout(350);
    const window = (await compose.screenshot()).toString('base64');
    await compose.context().close();

    page = await newPage(browser, 'light');
    await openMain(page);
    await page.getByText(T.opened, { exact: true }).first().click();
    await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined));
    await page.mouse.move(0, 0);
    await page.waitForTimeout(350);
    const back = (await page.screenshot()).toString('base64');
    // Birleştirme boş bir sayfada yapılır: arkada ana pencere, önde yazma penceresi (kenar ve gölgeyle).
    await page.goto('about:blank');
    await page.setContent(
      `<body style="margin:0;width:${SIZE.width}px;height:${SIZE.height}px;position:relative;overflow:hidden">
        <img src="data:image/png;base64,${back}" style="position:absolute;inset:0;width:100%;height:100%">
        <img src="data:image/png;base64,${window}" style="position:absolute;right:56px;bottom:40px;width:${COMPOSE.width}px;height:${COMPOSE.height}px;border-radius:10px;outline:1px solid rgba(15,17,21,.16);box-shadow:0 24px 48px -12px rgba(15,17,21,.35),0 4px 12px rgba(15,17,21,.18)">
      </body>`,
    );
    await page.waitForTimeout(200);
    await page.screenshot({ path: join(out, '05-yazma.png') });
    console.log('  05-yazma.png');
    await page.context().close();

    console.log(`Tamam: ${out}`);
  } finally {
    await browser?.close();
    server.kill('SIGTERM');
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
