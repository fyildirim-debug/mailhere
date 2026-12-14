// Arayüzün arka uca tek kapısı: Tauri içinde gerçek komutlar, tarayıcıda sahte arka uç.

import type { AppError, CommandArgs, CommandName, CommandResult, EventPayloads } from './types';
import type { MockBackend } from './mock';
import { openMailto } from '../mail/open';
import { isMobileShell } from '../shell';

export * from './types';

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

interface Backend {
  call<K extends CommandName>(name: K, args?: CommandArgs<K>): Promise<CommandResult<K>>;
  on<E extends keyof EventPayloads>(event: E, handler: (p: EventPayloads[E]) => void): Promise<() => void> | (() => void);
}

let current: Promise<Backend> | null = null;

async function tauriBackend(): Promise<Backend> {
  const [{ invoke }, { listen }] = await Promise.all([import('@tauri-apps/api/core'), import('@tauri-apps/api/event')]);
  return {
    call: (name, args) => invoke(name, (args ?? {}) as Record<string, unknown>),
    on: (event, handler) => listen(event, (e) => handler(e.payload as never)),
  };
}

async function mockBackend(): Promise<Backend> {
  const { createMockBackend } = await import('./mock');
  const params = new URLSearchParams(window.location.search);
  // `?ornek=en`: İngilizce örnek veri (Mağaza ekran görüntüleri; scripts/magaza-ekran.mjs).
  const data = params.get('ornek') === 'en' ? (await import('./demo-data.en')).createDemoDataEn() : undefined;
  const mock = createMockBackend({ empty: params.has('bos'), persist: true, data });
  // Testler ve geliştirme için sahte arka uca erişim.
  (window as unknown as { __mh?: MockBackend }).__mh = mock;
  return mock;
}

function backend(): Promise<Backend> {
  current ??= isTauri ? tauriBackend() : mockBackend();
  return current;
}

/** Testlerde belirli bir arka uç kullanmak için. */
export function useBackend(b: Backend) {
  current = Promise.resolve(b);
}

type NoArgs = Record<string, never>;

export async function call<K extends CommandName>(
  name: K,
  ...args: CommandArgs<K> extends NoArgs ? [] : [CommandArgs<K>]
): Promise<CommandResult<K>> {
  const b = await backend();
  return b.call(name, args[0]);
}

/** Olay dinler; dönen işlev aboneliği kaldırır. */
export function on<E extends keyof EventPayloads>(event: E, handler: (p: EventPayloads[E]) => void): () => void {
  let off: (() => void) | null = null;
  let cancelled = false;
  void backend().then(async (b) => {
    const unlisten = await b.on(event, handler);
    if (cancelled) unlisten();
    else off = unlisten;
  });
  return () => {
    cancelled = true;
    off?.();
  };
}

export function toAppError(e: unknown): AppError {
  if (e && typeof e === 'object' && 'code' in e && 'message' in e) return e as AppError;
  return { code: 'internal', message: e instanceof Error ? e.message : String(e) };
}

// ------------------------------------------------------------ pencere

async function currentWindow() {
  if (!isTauri) return null;
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  return getCurrentWindow();
}

export const appWindow = {
  async minimize() {
    await (await currentWindow())?.minimize();
  },
  async toggleMaximize() {
    await (await currentWindow())?.toggleMaximize();
  },
  /** Ana pencere tepsiye gizlenir; arka uç karar verir. */
  async close() {
    const w = await currentWindow();
    if (w) await w.close();
    else window.close();
  },
  async setAlwaysOnTop(on: boolean) {
    await (await currentWindow())?.setAlwaysOnTop(on);
  },
  /**
   * Pencerenin kapatma isteğini (başlık çubuğu, Alt F4, görev çubuğu) karşılar:
   * `mayClose` `true` dönerse pencere kapanır, `false` dönerse açık kalır.
   * Dinlemeyi bırakan işlevi döner. Tarayıcıda (testler) istek
   * `mh-close-requested` olayıyla taklit edilir.
   */
  async onCloseRequested(mayClose: () => Promise<boolean>): Promise<() => void> {
    const w = await currentWindow();
    if (w) {
      // Dinleyici varken Tauri pencereyi kendisi kapatmaz: engellenmezse
      // `destroy` çağırır (yetenek: `core:window:allow-destroy`).
      return w.onCloseRequested(async (event) => {
        if (!(await mayClose())) event.preventDefault();
      });
    }
    const handler = () => void mayClose().then((ok) => ok && window.close());
    window.addEventListener('mh-close-requested', handler);
    return () => window.removeEventListener('mh-close-requested', handler);
  },
};

/**
 * Bağlantıyı açar: web adresi varsayılan tarayıcıda, `mailto:` Mailhere'nin
 * kendi yazma ekranında (alıcı dolu; işletim sisteminin e-posta programına
 * gitmez). Başka şema açılmaz.
 */
export async function openExternal(url: string) {
  if (!/^(https?:|mailto:)/i.test(url)) return;
  if (/^mailto:/i.test(url)) {
    openMailto(url);
    return;
  }
  if (isTauri && !isMobileShell) {
    // Masaüstü: AppImage ortamını temizleyen açıcı (bkz. `src-tauri/src/links.rs`).
    await call('link_open', { url });
  } else if (isTauri) {
    const { openUrl } = await import('@tauri-apps/plugin-opener');
    await openUrl(url);
  } else {
    window.open(url, '_blank', 'noopener,noreferrer');
  }
}

/**
 * Dosya seçtirir (ek eklemek için). Pencereyi arka uç açar ve yalnız burada
 * seçilen dosyaları ek olarak kabul eder; arayüz kendi yol yazamaz.
 */
export async function pickFiles(): Promise<string[]> {
  return call('attachments_pick');
}
