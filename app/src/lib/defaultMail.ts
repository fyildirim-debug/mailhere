// Varsayılan posta uygulaması (yalnız masaüstü): başka uygulamalardaki e-posta
// bağlantıları (`mailto:`) Mailhere'nin yazma penceresini açar. Komut yoksa
// (Android kabuğu, desteklenmeyen sistem) durum `null` sayılır ve satır gizlenir.

import { call, type DefaultMailState } from './api';

/** Mailhere varsayılan mı; komut yoksa ya da okunamazsa `null`. */
export async function defaultMail(): Promise<DefaultMailState | null> {
  try {
    return await call('default_mail_get');
  } catch {
    return null;
  }
}

/** Varsayılan yapar (Windows'ta sistem ayarlarını açar); son durumu döner. */
export function setDefaultMail(): Promise<DefaultMailState> {
  return call('default_mail_set');
}
