// Arka uçla sözleşme. `crates/mh-core/src/lib.rs` ile birebir aynı tutulur:
// bir alan değişirse iki dosya aynı committe güncellenir.

export type AccountId = string;
export type MessageId = number;
/** Unix zaman damgası, milisaniye. */
export type Millis = number;

// ---------------------------------------------------------------- hesaplar

export type Security = 'tls' | 'starttls' | 'none';

export interface ServerConfig {
  host: string;
  port: number;
  security: Security;
  username: string;
}

export type AccountKind = 'imap' | 'jmap';
export type AuthKind = 'password' | 'google' | 'microsoft';

export interface Account {
  id: AccountId;
  name: string;
  email: string;
  displayName: string;
  color: string;
  kind: AccountKind;
  imap: ServerConfig | null;
  smtp: ServerConfig | null;
  jmapUrl: string | null;
  /** Hesabın imzaları (düz metin). */
  signatures: Signature[];
  /** Yeni postada kullanılan imzanın kimliği; null: imzasız. */
  signatureNew: string | null;
  /** Yanıt ve iletmede kullanılan imzanın kimliği; null: imzasız. */
  signatureReply: string | null;
  createdAt: Millis;
  auth: AuthKind;
  /** Bu hesabın yeni postaları için kart ve bildirim gösterilir. */
  notify: boolean;
}

export interface NewAccount {
  name: string;
  email: string;
  displayName: string;
  color: string | null;
  imap: ServerConfig;
  smtp: ServerConfig;
  password: string;
}

export interface NewJmapAccount {
  name: string;
  email: string;
  displayName: string;
  color: string | null;
  sessionUrl: string;
  username: string;
  password: string;
}

export interface OAuthGrant {
  grantId: string;
  provider: AuthKind;
  email: string;
  displayName: string | null;
}

export interface NewOAuthAccount {
  grantId: string;
  name: string;
  displayName: string;
  color: string | null;
}

export interface Signature {
  /** Yeni imzada boş bırakılır; arka uç kimlik verir. */
  id: string;
  name: string;
  body: string;
}

export interface AccountUpdate {
  name: string;
  displayName: string;
  color: string;
  notify: boolean;
  signatures: Signature[];
  signatureNew: string | null;
  signatureReply: string | null;
}

/** Parolalı IMAP hesabının sunucu ayarları. */
export interface ServerUpdate {
  imap: ServerConfig;
  smtp: ServerConfig;
  /**
   * Sunucu adı, kapı ya da kullanıcı adı değişiyorsa zorunlu: kayıtlı parola
   * yeni bir sunucuya kendiliğinden gönderilmez. Boşsa kayıtlı parola denenir.
   */
  password: string | null;
}

export type DiscoverySource = 'autoconfig' | 'srv' | 'guess' | 'builtin';

export interface DiscoveredConfig {
  domain: string;
  imap: ServerConfig;
  smtp: ServerConfig;
  source: DiscoverySource;
  /** Doğrulanmamış kaynaktan (DNS SRV, tahmin) gelen sunucu e-posta alan adının dışında. */
  otherDomain?: boolean;
}

// ------------------------------------------------------------------- kutular

export type MailboxRole = 'inbox' | 'sent' | 'drafts' | 'archive' | 'trash' | 'junk' | 'other';

/** Bir klasöre elle atanabilen görev. */
export type SpecialRole = Exclude<MailboxRole, 'inbox' | 'other'>;

export interface Mailbox {
  id: string;
  accountId: AccountId;
  path: string;
  name: string;
  role: MailboxRole;
  unread: number;
  total: number;
  /** Üst klasörün kimliği; kökteyse (ya da üstü seçilemeyen bir düğümse) null. */
  parentId: string | null;
  /** Kenar çubuğunda gizli. Gizli özel klasör eşitlenmez; rol klasörü eşitlenmeye devam eder. */
  hidden: boolean;
}

// -------------------------------------------------------------------- postalar

export type Category = 'people' | 'notifications' | 'newsletters';

export interface Address {
  name: string | null;
  email: string;
}

export interface MessageSummary {
  id: MessageId;
  accountId: AccountId;
  mailboxId: string;
  threadId: string;
  from: Address;
  to: Address[];
  subject: string;
  snippet: string;
  date: Millis;
  unread: boolean;
  starred: boolean;
  hasAttachments: boolean;
  category: Category;
  snoozedUntil: Millis | null;
  /**
   * Gönderilmiş postada açık yanıt hatırlatmasının anı; yoksa null. Süresi
   * geçmişse (followUp <= şimdi) posta "Yanıt bekleniyor" işaretiyle gelen
   * kutusunun üstünde görünür.
   */
  followUp: Millis | null;
  /** Kullanıcı listede en üste sabitledi. Yalnız yerelde tutulur; sunucuya yazılmaz. */
  pinned: boolean;
  /** Postanın etiketlerinin kimlikleri (`Tag.id`). Yalnız yereldir. */
  tags: string[];
  /** Postadaki doğrulama kodu (boşluksuz); yoksa null. Kendi postamızda (gönderilmiş, taslak) hep null. */
  otp: string | null;
  /** Posta şüpheli: istenmeyen puanı SPAM_THRESHOLD ve üstü. Nedenler `MessageDetail.spamVerdict` içindedir. */
  spam: boolean;
}

/** Kullanıcının yerel, renkli etiketi. Sunucuya yazılmaz; hesaplar arası ortaktır. */
export interface Tag {
  /** Yeni etikette boş; arka uç kimlik verir. */
  id: string;
  /** En çok TAG_NAME_CHARS karakter; etiketler arasında tek. */
  name: string;
  /** TAG_COLORS paletinden bir renk (#RRGGBB). */
  color: string;
}

/** Etiket renk paleti (hesap renkleri gibi kullanıcı verisi; jeton değil). Arka uçtaki `TAG_COLORS` ile birebir aynı. */
export const TAG_COLORS = ['#4C6FD8', '#2E9A61', '#D08A1E', '#9A5BD6', '#D0566E', '#2A9BA8', '#B3882A', '#6B7280'] as const;
export const TAG_NAME_CHARS = 40;
export const TAGS_MAX = 50;

export interface Attachment {
  index: number;
  name: string;
  mime: string;
  size: number;
}

export interface ThreadEntry {
  id: MessageId;
  from: Address;
  date: Millis;
  snippet: string;
}

export interface MessageDetail extends MessageSummary {
  cc: Address[];
  /** Yalnız taslaklarda dolu (gönderilmiş postada Bcc başlığı yoktur). */
  bcc: Address[];
  replyTo: Address[];
  messageIdHeader: string | null;
  references: string[];
  bodyText: string | null;
  bodyHtml: string | null;
  hasRemoteContent: boolean;
  remoteAllowed: boolean;
  attachments: Attachment[];
  thread: ThreadEntry[];
  /** List-Unsubscribe başlığı varsa abonelikten çıkma yolları. */
  unsubscribe: Unsubscribe | null;
  /** Postadaki takvim daveti (text/calendar, METHOD:REQUEST ya da CANCEL). */
  invite: Invite | null;
  /** HTML gövdeden atılan izleyici (izleme pikseli) sayısı; izin olsa da yüklenmez. */
  trackers: number;
  /** İzleme parametreleri (utm_*, fbclid …) sökülen bağlantı sayısı. */
  cleanedLinks: number;
  /** Gönderenin kimliğinden kuşku duyduran işaret. */
  senderWarning: SenderWarning | null;
  /**
   * Postanın neden şüpheli sayıldığı; yalnız puan SPAM_THRESHOLD ve üstüyse (ya da gönderen
   * engelliyse) dolu, kendi postamızda null. Doluysa arayüz `senderWarning` yerine bunu gösterir.
   * Doğrulama kodu (`otp`) ve şüpheli işareti (`spam`) özetten gelir.
   */
  spamVerdict: SpamVerdict | null;
}

/**
 * Gönderen güveni uyarısı: görünen adda başka bir adres, benzetilmiş alan adı
 * (punycode ya da karışık alfabe), alıcı sunucuda kimlik doğrulama başarısız.
 */
export type SenderWarning = 'nameHasOtherAddress' | 'lookalikeDomain' | 'authFailed';

/**
 * Postanın neden şüpheli sayıldığı (okuma alanında neden satırları): alıcı sunucu işaretlemiş,
 * kimlik doğrulama başarısız, benzetilmiş alan adı, görünen adda başka adres, yanıt adresi başka
 * alan adında, çalıştırılabilir ya da çift uzantılı ek, gönderen engellenenler listesinde.
 */
export type SpamReason =
  | 'serverFlagged'
  | 'authFailed'
  | 'lookalikeDomain'
  | 'nameHasOtherAddress'
  | 'replyToMismatch'
  | 'riskyAttachment'
  | 'blocked';

/** İstenmeyen puanı (0–100) ve nedenleri (en ağırı önce, yinelenmeden). */
export interface SpamVerdict {
  score: number;
  reasons: SpamReason[];
}

/** Bu puan ve üstü "şüpheli" (arka uçla aynı). */
export const SPAM_THRESHOLD = 50;

/**
 * Şüpheli postaya ne yapılır. `off`: puan hesaplanır ama uyarı ve taşıma yok (engellenenler yine
 * çalışır). `warn`: posta gelen kutusunda kalır, satırda ve okumada uyarı, kart ve bildirim yok.
 * `move`: İstenmeyen'e taşınır (kutu yoksa `warn` gibi), bildirim yok.
 */
export type SpamFilter = 'off' | 'warn' | 'move';

/** `sender_block` sonucu. */
export interface BlockResult {
  /** Engellenenler listesine yazılan adres (küçük harf). */
  address: string;
  /** Gelen kutusundan İstenmeyen'e (kutu yoksa Çöp'e) taşınan posta sayısı. */
  moved: number;
  /** Taşınan postaların kimlikleri ("Geri al" bunları gelen kutusuna döndürür). */
  ids: MessageId[];
}

/** `messages_older` sonucu. */
export interface OlderResult {
  /** Bu çağrıda sunucudan indirilen posta sayısı. */
  fetched: number;
  /** Görünümün kutularından en az birinde hâlâ daha eski posta var mı. */
  more: boolean;
}

/** Engellenenler listesinin üst sınırı (arka uçla aynı). */
export const BLOCKED_MAX = 500;

const BAD_ADDRESS_CHAR = /[\s\p{Cc}@,;<>]/u;

function blockableDomain(d: string): boolean {
  return d.includes('.') && d.split('.').every((p) => p.length > 0) && !BAD_ADDRESS_CHAR.test(d);
}

function blockableAddress(e: string): boolean {
  const at = e.lastIndexOf('@');
  if (at < 0) return false;
  const local = e.slice(0, at);
  return local.length > 0 && !BAD_ADDRESS_CHAR.test(local) && blockableDomain(e.slice(at + 1));
}

/**
 * Engellenenler listesinin tek öğesini sadeleştirir (arka uçtaki `normalize_blocked_entry`):
 * kırpılır, küçültülür; tam adres (`a@b.com`) ya da alan adı (`@b.com`) değilse null.
 */
export function normalizeBlockedEntry(entry: string): string | null {
  const e = entry.trim().toLowerCase();
  const ok = e.startsWith('@') ? blockableDomain(e.slice(1)) : blockableAddress(e);
  return ok ? e : null;
}

/**
 * Engellenenler listesini sadeleştirir (arka uçtaki `normalize_blocked`): geçersizler ve
 * yinelenenler atılır (ilk gelen kalır, sıra korunur), en çok BLOCKED_MAX öğe.
 */
export function normalizeBlocked(list: string[]): string[] {
  const out: string[] = [];
  for (const entry of list) {
    const e = normalizeBlockedEntry(entry);
    if (e && !out.includes(e)) out.push(e);
    if (out.length === BLOCKED_MAX) break;
  }
  return out;
}

/**
 * Gönderen engellenenler listesinde mi (arka uçtaki `is_blocked`)? Alan adı girdisi (`@b.com`)
 * alt alan adlarını da kapsar; bozuk adresli gönderen hiçbir öğeyle eşleşmez.
 */
export function isBlocked(list: string[], email: string): boolean {
  const e = email.trim().toLowerCase();
  if (!list.length || !blockableAddress(e)) return false;
  const domain = e.slice(e.lastIndexOf('@') + 1);
  return list.some((entry) => (entry.startsWith('@') ? domain === entry.slice(1) || domain.endsWith(`.${entry.slice(1)}`) : entry === e));
}

/** Takvim davetinin amacı (iTIP METHOD). */
export type InviteMethod = 'request' | 'cancel';

export interface Invite {
  /** Etkinliğin kalıcı kimliği; yanıtta aynen döner. */
  uid: string;
  summary: string;
  /** Başlangıç (UTC ms; tüm gün etkinlikte günün UTC 00:00'ı). */
  start: Millis;
  /** Bitiş; tüm gün etkinlikte dışlayıcı (ertesi günün 00:00'ı). */
  end: Millis | null;
  allDay: boolean;
  location: string | null;
  /** Düzenleyen; yanıt bu adrese gider. */
  organizer: Address | null;
  attendees: number;
  method: InviteMethod;
  sequence: number;
}

/** Davete verilen yanıt (iTIP PARTSTAT). */
export type InviteResponse = 'accepted' | 'tentative' | 'declined';

/** Bir kişiyle yazışmanın özeti (kişi kartı). */
export interface ContactInfo {
  email: string;
  name: string | null;
  /** Bu kişiden gelen ve ona giden toplam posta. */
  total: number;
  lastDate: Millis | null;
  /** Son konuşmalar (her konuşmanın en yeni iletisi, yeniden eskiye). */
  recent: MessageSummary[];
}

export interface Unsubscribe {
  /** https (ya da http) adresi. */
  url: string | null;
  /** mailto adresi. */
  mailto: string | null;
  /** RFC 8058: List-Unsubscribe-Post ile tek tıkla çıkılabilir. */
  oneClick: boolean;
}

/** `done`: arka uç çıkışı yaptı; `browser`: arayüz `url`yi tarayıcıda açmalı. */
export type UnsubscribeResult = 'done' | 'browser';

/** `remote_images` sonucu: postadaki adres ve `img.src`'ye yazılacak `data:` adresi. */
export interface RemoteImage {
  url: string;
  data: string;
}

export type View =
  | { kind: 'inbox' }
  | { kind: 'snoozed' }
  | { kind: 'starred' }
  | { kind: 'drafts' }
  | { kind: 'sent' }
  | { kind: 'archive' }
  | { kind: 'trash' }
  | { kind: 'mailbox'; id: string }
  /** Yanıt hatırlatması kurulmuş gönderilmiş postalar. */
  | { kind: 'followups' }
  /** Elekte bekleyen, ilk kez yazan göndericilerin postaları. */
  | { kind: 'screener' }
  /** Bu etiketi taşıyan postalar (çöp ve istenmeyen hariç). */
  | { kind: 'tag'; id: string };

/** Listede hızlı süzgeç. */
export type ListOnly = 'unread' | 'starred' | 'attachments';

export interface ListQuery {
  view: View;
  accountId: AccountId | null;
  category: Category | null;
  only?: ListOnly | null;
  cursor: string | null;
  limit: number;
}

export interface Page<T> {
  items: T[];
  nextCursor: string | null;
}

export interface Counts {
  inboxUnread: number;
  snoozed: number;
  drafts: number;
  /** Giden kutusunda bekleyen (planlanmış) gönderimler. */
  scheduled: number;
  perAccountUnread: Record<AccountId, number>;
  /** Açık yanıt hatırlatmaları (süresi gelen ve gelmeyen). */
  followUps: number;
  /** Elekte bekleyen postalar. */
  screener: number;
}

export type MoveTarget = 'inbox' | 'archive' | 'trash';

// ------------------------------------------------------------------- gönderim

export interface OutgoingMessage {
  accountId: AccountId;
  to: Address[];
  cc: Address[];
  bcc: Address[];
  subject: string;
  bodyText: string;
  inReplyTo: MessageId | null;
  attachments: string[];
  sendAt: Millis | null;
  /** İletilen posta: ekleri bu postadan kopyalanır. */
  forwardFrom?: MessageId | null;
  /** Gönderilince silinecek ya da kaydederken yerine yazılacak taslak. */
  draftId?: MessageId | null;
  /** Yanıt gelmezse bu anda hatırlat; gönderim tamamlanınca Gönderilenler'deki kopyaya kurulur. */
  followUpAt?: Millis | null;
}

/** Gönderilmiş bir postaya kurulu yanıt hatırlatması. */
export interface FollowUp {
  /** Gönderilmiş postanın yerel kimliği. */
  id: MessageId;
  accountId: AccountId;
  /** Hatırlatma anı. */
  at: Millis;
  createdAt: Millis;
  subject: string;
  to: Address[];
}

/** Elekte bekleyen bir gönderici (hesap başına). */
export interface ScreenedSender {
  accountId: AccountId;
  /** Küçük harfli adres. */
  email: string;
  /** En son postadaki görünen ad. */
  name: string | null;
  /** Elekteki posta sayısı. */
  count: number;
  /** En son postanın tarihi. */
  latest: Millis;
  /** En son postanın konusu. */
  subject: string;
}

export interface OutboxItem {
  id: string;
  sendAt: Millis;
}

/** Giden kutusundaki planlanmış gönderim. */
export interface ScheduledItem {
  id: string;
  accountId: AccountId;
  sendAt: Millis;
  to: Address[];
  subject: string;
  /** Son denemenin hatası (gönderilemediyse). */
  error: string | null;
}

// ------------------------------------------------------------------ kurallar

export type RuleText = 'from' | 'to' | 'subject' | 'body';
export type RuleOp = 'contains' | 'notContains' | 'is';

export type RuleCondition =
  | { kind: RuleText; op: RuleOp; value: string }
  | { kind: 'hasAttachment' }
  | { kind: 'category'; value: Category };

export type RuleAction =
  | { kind: 'move'; mailboxId: string }
  | { kind: 'archive' }
  | { kind: 'trash' }
  | { kind: 'markRead' }
  | { kind: 'star' }
  /** Kart ve bildirim gösterilmez. */
  | { kind: 'mute' }
  | { kind: 'forward'; to: string }
  /** Postaya yerel etiket ekler. */
  | { kind: 'tag'; tagId: string };

/** Gelen kutusuna yeni düşen postaya sırayla uygulanan kural. */
export interface Rule {
  /** Yeni kuralda boş; arka uç kimlik verir. */
  id: string;
  name: string;
  enabled: boolean;
  /** null: tüm hesaplar (klasöre taşıma için hesap zorunlu). */
  accountId: AccountId | null;
  match: 'all' | 'any';
  conditions: RuleCondition[];
  actions: RuleAction[];
  /** Eşleşirse sonraki kurallar denenmez. */
  stop: boolean;
}

// -------------------------------------------------------------- otomatik yanıt

/** Sunucu tarafı otomatik yanıt (JMAP VacationResponse). */
export interface Vacation {
  enabled: boolean;
  fromDate: Millis | null;
  toDate: Millis | null;
  subject: string;
  body: string;
}

/** Yazma penceresine eklenen hazır metin. */
export interface Template {
  /** Yeni şablonda boş; arka uç kimlik verir. */
  id: string;
  name: string;
  subject: string;
  body: string;
}

export type ComposeMode = 'new' | 'reply' | 'replyAll' | 'forward' | 'draft';

export interface ComposePrefill {
  mode: ComposeMode;
  messageId: MessageId | null;
  /** Yeni postada önceden doldurulan alıcılar (ör. kişi kartından). */
  to?: Address[];
  /** Yeni postanın gönderileceği hesap (ör. kişi kartının postasının hesabı); yoksa ilk hesap. */
  accountId?: AccountId | null;
  /** Yeni postada önceden doldurulan bilgi ve gizli alıcılar (`mailto:` bağlantısı). */
  cc?: Address[];
  bcc?: Address[];
  /** Yeni postanın konusu (tek satır) ve düz metin gövdesi (`mailto:` bağlantısı). */
  subject?: string | null;
  body?: string | null;
}

// ------------------------------------------------------------------ eşitleme

export type SyncState =
  | { state: 'online' }
  | { state: 'syncing'; done: number; total: number }
  | { state: 'offline' }
  | { state: 'error'; message: string }
  | { state: 'untrusted'; host: string; port: number };

export type SyncStatus = { accountId: AccountId } & SyncState;

// -------------------------------------------------------------------- ayarlar

export type Theme = 'system' | 'light' | 'dark';
export type Language = 'tr' | 'en';
export type NotifyMode = 'people' | 'all' | 'vip' | 'off';
export type CardPosition = 'bottomRight' | 'topRight' | 'bottomLeft' | 'topLeft';
export type Density = 'comfortable' | 'compact';

/** Mobil okuma: arşivleyip silince açılacak yer (listeye dön, bir alttaki ya da bir üstteki posta). */
export type AfterRemove = 'list' | 'next' | 'previous';

/**
 * Mobil liste: satırı yana kaydırınca yapılan iş; `spam` hesabın İstenmeyen
 * (`junk`) kutusuna taşır, `move` klasör seçiciyi açar, `none` o yönü kapatır.
 */
export type SwipeAction = 'archive' | 'trash' | 'spam' | 'move' | 'snooze' | 'toggleRead' | 'pin' | 'none';

/**
 * Bildirim düğmesi (masaüstü köşe kartı ve Android bildirimi): `reply` satır
 * içi yanıt, `spam` hesabın İstenmeyen (`junk`) kutusuna taşır.
 */
export type NotifyAction = 'reply' | 'markRead' | 'archive' | 'trash' | 'spam';

/** Bildirimde en çok bu kadar düğme (Android en çok üç gösterir). */
export const NOTIFY_ACTIONS_MAX = 3;

/** Android titreşimi: eşik geçişi, onay (uzun basış) ya da ret. */
export type HapticKind = 'tick' | 'confirm' | 'reject';

export interface Settings {
  theme: Theme;
  language: Language;
  notify: NotifyMode;
  vip: string[];
  quietStart: string | null;
  quietEnd: string | null;
  cardSeconds: number;
  cardPosition: CardPosition;
  nativeNotifications: boolean;
  undoSendSeconds: number;
  density: Density;
  remoteAllow: string[];
  autoUpdate: boolean;
  trustedCerts: TrustedCert[];
  /** Hızlı yanıt düğmeleri; null ise dile göre varsayılanlar. */
  quickReplies: string[] | null;
  /** Koyu temada kendi zemini olmayan postalar koyu zeminde gösterilir. */
  darkMail: boolean;
  templates: Template[];
  /** Okuma alanında konuşmanın tüm iletileri alt alta gösterilir. */
  conversationView: boolean;
  /** Yeni gönderici eleği: ilk kez yazanların postası gelen kutusu yerine elekte bekler. */
  screener: boolean;
  /** Kenar çubuğundan tek tıkla çalıştırılan aramalar (en çok SAVED_SEARCHES_MAX). */
  savedSearches: SavedSearch[];
  /** Mobil okuma: arşivleyip silince açılacak yer. */
  afterRemove: AfterRemove;
  /** Mobil liste: sola kaydırma (varsayılan arşivle). */
  swipeLeft: SwipeAction;
  /** Mobil liste: sağa kaydırma (varsayılan yarına ertele). */
  swipeRight: SwipeAction;
  /** Bildirim düğmeleri (köşe kartı ve Android bildirimi), en çok üç, sıra korunur. */
  notifyActions: NotifyAction[];
  /**
   * Engellenen göndericiler: tam adres (`a@b.com`) ya da alan adı (`@b.com`), küçük harf, en çok
   * BLOCKED_MAX (`normalizeBlocked`). Engellenenin yeni postası İstenmeyen'e (kutu yoksa Çöp'e) gider.
   */
  blocked: string[];
  /** Şüpheli postaya ne yapılır (varsayılan: uyar). */
  spamFilter: SpamFilter;
  /** Kod içeren yeni posta gelince kod panoya kendiliğinden kopyalanır. */
  otpAutoCopy: boolean;
  /** Kod kopyalanınca (kart, okuma, satır çipi, kendiliğinden) posta okundu sayılır. */
  otpMarkRead: boolean;
  /**
   * 0 kapalı. >0: kod içeren, gelen kutusunda duran ve bu kadar saatten eski postalar Çöp'e
   * taşınır (saatte bir ve açılışta; yıldızlı ve sabitlenmiş postalar hariç). Arayüz 0 / 1 / 24 sunar.
   */
  otpExpireHours: number;
}

/** Kayıtlı arama: ad ve arama sorgusu (işleçler dahil). */
export interface SavedSearch {
  /** Yeni kayıtta boş; arka uç kimlik verir. */
  id: string;
  name: string;
  query: string;
}

/** Kayıtlı arama sınırları (arka uçla aynı). */
export const SAVED_SEARCHES_MAX = 30;
export const SAVED_SEARCH_NAME_CHARS = 60;
export const SAVED_SEARCH_QUERY_CHARS = 300;

/** Hızlı yanıt sınırları (arka uçla aynı). */
export const QUICK_REPLIES_MAX = 8;
export const QUICK_REPLY_CHARS = 120;

export interface TrustedCert {
  host: string;
  port: number;
  sha256: string;
}

export interface CertInfo {
  host: string;
  port: number;
  sha256: string;
  subject: string;
  issuer: string;
  notBefore: Millis | null;
  notAfter: Millis | null;
  names: string[];
  /** Neden güvenilmedi (Türkçe, kısa). */
  problem: string;
}

export interface UpdateInfo {
  version: string;
  notes: string | null;
  date: string | null;
}

/**
 * Güncellemeyi kimin kurduğu (yalnız masaüstü). `store`: Microsoft Store kurulumu (MSIX);
 * uygulama içi denetim ve kurulum kapalıdır, güncellemeyi Store kurar.
 */
export type UpdateSource = 'app' | 'store';

/** Mailhere işletim sisteminin varsayılan posta uygulaması mı (`default_mail_get`; yalnız masaüstü). */
export interface DefaultMailState {
  /** `mailto:` bağlantılarını Mailhere açıyor. */
  isDefault: boolean;
  /** Varsayılanı uygulama değiştiremez (Windows): düğme sistemin ayar sayfasını açar, seçimi kullanıcı yapar. */
  viaSettings: boolean;
}

// --------------------------------------------------------- parola kilidi

/**
 * Parola kilidinin durumu (`lock_status`; `mh:lock` olayı aynı yapıyı taşır).
 * `enabled`: anahtar parolayla sarılı. `locked`: çekirdek kapalı, parola bekleniyor
 * (`lock_*` dışındaki komutlar `locked` hatası döner). `uiLocked`: çekirdek çalışıyor,
 * yalnız arayüz kilitli (bildirimler sürer). `relockOnOpen`: pencere yeniden açılınca /
 * uygulama arka plandan dönünce yeniden kilitle. `retryAfterMs`: yanlış denemelerden
 * sonra bekleme; 0 ise denenebilir.
 */
export interface LockStatus {
  enabled: boolean;
  locked: boolean;
  uiLocked: boolean;
  relockOnOpen: boolean;
  retryAfterMs: number;
}

/** Parolanın en az uzunluğu (karakter); arka uç aynı sınırı uygular. */
export const LOCK_PASSWORD_MIN = 8;

// ------------------------------------------------------- aktarım (QR ile)

/**
 * QR kodun modül matrisi: `rows` tam `size` satır, her satır `size` karakterlik
 * '1'/'0' dizgisi ('1' koyu modül). Sessiz bölge dahil değildir; arayüz kenar
 * boşluğunu kendisi bırakır ve her '1' için bir `rect` çizer.
 */
export interface QrMatrix {
  size: number;
  rows: string[];
}

/** Bilgisayarın açtığı aktarım teklifi. `text` anahtarı içerir; günlüğe yazılmaz. */
export interface TransferOffer {
  /** `mailhere://aktar?v=1&h=…&p=…&t=…&k=…` (QR'ın içeriği). */
  text: string;
  qr: QrMatrix;
  /** Kodda duyurulan yerel adresler (bilgi amaçlı; en çok 6). */
  hosts: string[];
  port: number;
  /** Teklifin düştüğü an (geri sayım için). */
  expiresAt: Millis;
}

/** Telefonun aldığı paketin özeti; uygulanmadan önce kullanıcı seçer. */
export interface TransferPreview {
  /** Bellekte bekleyen paketin kimliği (`transfer_apply` ile verilir; 5 dk). */
  previewId: string;
  /** Paketi hazırlayan Mailhere sürümü ("0.4.0"). */
  fromVersion: string;
  /** Paketi hazırlayan platform ("windows", "linux", "android"). */
  fromPlatform: string;
  createdAt: Millis;
  accounts: TransferPreviewAccount[];
  /** Paketteki kural sayısı. */
  rules: number;
  /** Paketteki etiket sayısı. */
  tags: number;
  /** Pakette ayarlar var mı. */
  settings: boolean;
}

export interface TransferPreviewAccount {
  id: AccountId;
  name: string;
  email: string;
  kind: AccountKind;
  auth: AuthKind;
  /** Parola ya da yenileme jetonu pakette var. */
  hasSecret: boolean;
  /** Aynı kimlikli hesap bu cihazda zaten var (uygulanırsa güncellenir). */
  exists: boolean;
}

/** Kullanıcının uygulama seçimi (`transfer_apply` girdisi). */
export interface TransferChoice {
  /** Uygulanacak hesapların kimlikleri (önizlemedeki `id`). */
  accounts: AccountId[];
  rules: boolean;
  tags: boolean;
  settings: boolean;
}

/** Uygulama sonucu (`transfer_apply` dönüşü). */
export interface TransferReport {
  accountsAdded: number;
  accountsUpdated: number;
  /** Gizli değeri olmayan hesapların e-posta adresleri; parola yeniden istenir. */
  accountsWithoutSecret: string[];
  rules: number;
  /** Hesabı bu cihazda olmadığı için atlanan kurallar. */
  rulesSkipped: number;
  tags: number;
  settings: boolean;
}

/**
 * Teklif durumu (bilgisayar tarafı): waiting → connected → delivered → applied;
 * failed / expired / cancelled bitiştir.
 */
export type TransferStateKind =
  | 'waiting'
  | 'connected'
  | 'delivered'
  | 'applied'
  | 'failed'
  | 'expired'
  | 'cancelled';

export interface TransferState {
  state: TransferStateKind;
  /** Kullanıcıya gösterilebilir açıklama (gizli değer içermez). */
  message: string | null;
}

export const defaultSettings: Settings = {
  theme: 'system',
  language: 'tr',
  notify: 'all',
  vip: [],
  quietStart: '22:00',
  quietEnd: '08:00',
  cardSeconds: 8,
  cardPosition: 'bottomRight',
  nativeNotifications: false,
  undoSendSeconds: 10,
  density: 'comfortable',
  remoteAllow: [],
  autoUpdate: true,
  trustedCerts: [],
  quickReplies: null,
  darkMail: true,
  templates: [],
  conversationView: true,
  screener: false,
  savedSearches: [],
  afterRemove: 'list',
  swipeLeft: 'archive',
  swipeRight: 'snooze',
  notifyActions: ['reply', 'trash', 'spam'],
  blocked: [],
  spamFilter: 'warn',
  otpAutoCopy: false,
  otpMarkRead: true,
  otpExpireHours: 0,
};

// ------------------------------------------------------------------- olaylar

export const EVENTS = {
  notify: 'mh:notify',
  sync: 'mh:sync',
  changed: 'mh:changed',
  outbox: 'mh:outbox',
  settings: 'mh:settings',
  open: 'mh:open',
  update: 'mh:update',
  transfer: 'mh:transfer',
  navigate: 'mh:navigate',
  lock: 'mh:lock',
  link: 'mh:link',
} as const;

export interface NotifyEvent {
  message: MessageSummary;
  accountName: string;
  accountColor: string;
  /** Postadaki doğrulama kodu ("Kodu kopyala"). */
  otp: string | null;
  /** Kod bu bildirimden önce kendiliğinden panoya kopyalandı (`otpAutoCopy` açık ve pano yazıldı). */
  otpCopied: boolean;
}

/** Ana pencere bu postayı açmalı (karttan ya da hızlı okumadan). */
export interface OpenEvent {
  id: MessageId;
}

/**
 * Posta çerçevesinde tıklanan bağlantı: pencere motoru yeni pencere isteği
 * olarak bildirdi (Linux WebKitGTK betiksiz çerçevede tıklama dinleyicisini
 * çalıştırmaz). Aldatıcı bağlantı onayı arayüzde uygulanır.
 */
export interface LinkEvent {
  url: string;
}

export interface ChangedEvent {
  mailboxIds: string[];
}

/**
 * Mobil kabuk bu rotayı açmalı (Android `Platform::open_compose`, yeni pencere
 * yerine). Biçim yazma penceresi rotasıyla aynı, karma işareti olmadan:
 * `compose/<kip>/<id>?from=<hesap>&to=<Ad <adres>>&cc=…&bcc=…&subject=…&body=…`
 * (`route.svelte.ts` çözer).
 */
export interface NavigateEvent {
  route: string;
}

export interface OutboxEvent {
  id: string;
  ok: boolean;
  error: string | null;
}

export interface EventPayloads {
  'mh:notify': NotifyEvent;
  'mh:sync': SyncStatus;
  'mh:changed': ChangedEvent;
  'mh:outbox': OutboxEvent;
  'mh:settings': Settings;
  'mh:open': OpenEvent;
  'mh:update': UpdateInfo;
  'mh:transfer': TransferState;
  'mh:navigate': NavigateEvent;
  'mh:lock': LockStatus;
  'mh:link': LinkEvent;
}

// -------------------------------------------------------------------- hatalar

export type ErrorCode =
  | 'notFound'
  | 'auth'
  | 'network'
  | 'tls'
  | 'untrusted'
  | 'discovery'
  | 'keyring'
  | 'storage'
  | 'invalid'
  | 'internal'
  /** Parola kilidi: çekirdek parola girilene kadar kapalı ya da arayüz kilitli; `lock_unlock` açar. */
  | 'locked';

export interface AppError {
  code: ErrorCode;
  message: string;
}

// ------------------------------------------------------------------- komutlar

/** Tauri komutları: ad → [argümanlar, dönüş]. */
export interface Commands {
  accounts_list: [Record<string, never>, Account[]];
  account_discover: [{ email: string }, DiscoveredConfig];
  account_add: [{ input: NewAccount }, Account];
  account_remove: [{ id: AccountId }, null];
  mailboxes_list: [Record<string, never>, Mailbox[]];
  counts: [Record<string, never>, Counts];
  messages_list: [{ query: ListQuery }, Page<MessageSummary>];
  message_get: [{ id: MessageId }, MessageDetail];
  messages_flag: [{ ids: MessageId[]; unread: boolean | null; starred: boolean | null }, null];
  messages_move: [{ ids: MessageId[]; target: MoveTarget }, null];
  /** Postaları kendi hesabının herhangi bir klasörüne taşır. */
  messages_move_to: [{ ids: MessageId[]; mailboxId: string }, null];
  messages_snooze: [{ ids: MessageId[]; until: Millis | null }, null];
  /**
   * Tam metin arama. `accountIds` verilirse (`hesap:` işleci) yalnız o hesaplar aranır; süzme
   * sınırdan önce uygulanır. `null` ya da yok: tüm hesaplar; boş dizi: sonuç yok.
   */
  search: [{ q: string; limit: number; accountIds?: AccountId[] | null }, MessageSummary[]];
  remote_allow: [{ id: MessageId }, MessageDetail];
  /**
   * Çerçevenin yükleyemediği (ör. `Cross-Origin-Resource-Policy` başlıklı) izinli uzak görselleri
   * arka uç indirir ve `data:` adresi olarak döner. Yalnız gönderici izinliyse ve adres postanın
   * temizlenmiş HTML'inde geçiyorsa; inmeyen görsel listede yer almaz.
   */
  remote_images: [{ id: MessageId; urls: string[] }, RemoteImage[]];
  /** Eki geçici klasöre yazar, varsayılan uygulamayla açar; dosya yolunu döner. */
  attachment_open: [{ id: MessageId; index: number }, string];
  send: [{ msg: OutgoingMessage }, OutboxItem];
  send_cancel: [{ id: string }, boolean];
  settings_get: [Record<string, never>, Settings];
  settings_set: [{ settings: Settings }, Settings];
  sync_now: [Record<string, never>, null];
  /** Bağlantıları baştan kurar (arka plandan dönüş, ağ değişimi); sık çağrılırsa yalnız eşitler. */
  sync_reconnect: [Record<string, never>, null];
  open_main: [{ id: MessageId | null }, null];
  open_quick: [{ id: MessageId }, null];
  open_compose: [{ prefill: ComposePrefill }, null];
  notify_layout: [{ height: number }, null];
  notify_hide: [Record<string, never>, null];
  /** Bildirim penceresi açılırken kuyrukta bekleyen kartlar (açılış yarışında kaybolmasınlar). */
  notify_pending: [Record<string, never>, NotifyEvent[]];
  notify_snooze: [{ minutes: number }, null];
  /** Bildirim düğmesi (yanıt hariç): okundu, arşivle, sil, istenmeyen. */
  notify_action: [{ id: MessageId; action: NotifyAction }, null];
  /** Bildirimden satır içi yanıt: giden kutusuna girer, okundu sayar; `send_cancel` ile geri alınır. */
  notify_reply: [{ id: MessageId; text: string }, OutboxItem];
  /** Masaüstü: kart penceresine klavye odağı (yanıt alanı açılınca; pencere odak çalmadan açılır). */
  notify_focus: [Record<string, never>, null];
  demo_notify: [Record<string, never>, null];

  // JMAP (Stalwart vb.)
  /** Adresin alan adında JMAP oturum adresini arar (/.well-known/jmap). */
  jmap_discover: [{ email: string }, string];
  account_add_jmap: [{ input: NewJmapAccount }, Account];

  // Google / Microsoft OAuth 2
  /** Bu derlemede istemci kimliği tanımlı sağlayıcılar. */
  oauth_providers: [Record<string, never>, AuthKind[]];
  /** Tarayıcıda girişi başlatır, dönüşü bekler; jetonlar arka uçta kalır. */
  oauth_sign_in: [{ provider: AuthKind; email: string | null; office365?: boolean }, OAuthGrant];
  account_add_oauth: [{ input: NewOAuthAccount }, Account];

  account_update: [{ id: AccountId; update: AccountUpdate }, Account];
  /** Parolalı IMAP hesabının sunucularını değiştirir; önce bağlantıyı dener. */
  account_update_server: [{ id: AccountId; update: ServerUpdate }, Account];
  /** Parolayı (ya da uygulama parolasını) değiştirir; önce girişi dener. */
  account_set_password: [{ id: AccountId; password: string }, null];
  /** Yalnız hızlı yanıtları yazar (hızlı okuma penceresi ayarların geri kalanına erişemez). */
  quick_replies_set: [{ replies: string[] | null }, Settings];

  // Kurallar
  rules_list: [Record<string, never>, Rule[]];
  /** Kaydeder (id boşsa yeni); doğrulanmış kuralı döner. */
  rule_save: [{ rule: Rule }, Rule];
  rule_delete: [{ id: string }, null];
  rules_reorder: [{ ids: string[] }, null];
  /** Kuralı gelen kutusundaki mevcut postalara uygular (iletme hariç); eşleşen posta sayısı. */
  rule_run: [{ id: string }, number];

  // Planlanan gönderimler
  outbox_list: [Record<string, never>, ScheduledItem[]];
  outbox_send_now: [{ id: string }, null];
  /** Gönderimi iptal edip taslağa çevirir; taslağın kimliği. */
  outbox_to_draft: [{ id: string }, MessageId];

  // Abonelik ve otomatik yanıt
  unsubscribe: [{ id: MessageId }, UnsubscribeResult];
  /** Desteklenmiyorsa (IMAP) null. */
  vacation_get: [{ accountId: AccountId }, Vacation | null];
  vacation_set: [{ accountId: AccountId; vacation: Vacation }, Vacation];

  // Klasörler
  /** Kenar çubuğunda gösterir ya da gizler (gelen kutusu gizlenemez). */
  mailbox_set_hidden: [{ id: string; hidden: boolean }, null];
  /** Klasörü Gönderilenler, Taslaklar, Arşiv, Çöp ya da Gereksiz yapar; rolün önceki sahibi sıradan klasöre döner. */
  mailbox_set_role: [{ id: string; role: SpecialRole }, null];
  /** Hesabın elle atanan klasör görevlerini kaldırır; roller yeniden sunucudan bulunur. */
  mailbox_roles_reset: [{ accountId: AccountId }, null];

  // Sertifika onayı
  cert_inspect: [{ host: string; port: number; security: Security }, CertInfo];
  cert_trust: [{ host: string; port: number; sha256: string }, null];

  // Taslaklar
  /** Taslağı kaydeder (msg.draftId varsa yerine yazar); taslağın kimliğini döner. */
  draft_save: [{ msg: OutgoingMessage }, MessageId];
  draft_delete: [{ id: MessageId }, null];
  /** İşletim sisteminin dosya penceresini açar; seçilen dosyaların yolları. */
  attachments_pick: [Record<string, never>, string[]];

  // Güncelleme
  /** Güncellemelerin kaynağı; `store` ise `update_check` hep null döner, `update_install` reddeder. */
  update_source: [Record<string, never>, UpdateSource];
  update_check: [Record<string, never>, UpdateInfo | null];
  /** İndirir, kurar ve uygulamayı yeniden başlatır. */
  update_install: [Record<string, never>, null];

  // Okuma: konuşma, kişi kartı, yazdırma / kaydetme, takvim daveti
  /** Postanın konuşmasındaki tüm iletiler (aynı hesap, eskiden yeniye, en çok 100). Gövdesi yerelde olmayan ileti gövdesiz gelir; açılınca `message_get` indirir. */
  thread_get: [{ id: MessageId }, MessageDetail[]];
  contact_get: [{ email: string }, ContactInfo];
  /** Ham postayı işletim sisteminin kaydet penceresiyle .eml olarak yazar; vazgeçilirse null. */
  message_save_eml: [{ id: MessageId }, string | null];
  /** Davete yanıt: düzenleyene iMIP REPLY postası gider (postayı alan hesaptan). */
  invite_reply: [{ id: MessageId; response: InviteResponse }, null];
  /** Davetin .ics dosyasını geçici klasöre yazar ve varsayılan takvimle açar; dosya yolu. */
  invite_open: [{ id: MessageId }, string];
  // Yanıt hatırlatmaları
  /** Gönderilmiş postaya hatırlatma kurar (`at`) ya da kaldırır (null). */
  followup_set: [{ id: MessageId; at: Millis | null }, null];
  followups_list: [Record<string, never>, FollowUp[]];

  // Yeni gönderici eleği
  screener_list: [Record<string, never>, ScreenedSender[]];
  /** Kabul: gönderici bilinir, postaları gelen kutusuna döner. Engelle: elekteki postalar çöpe gider. */
  screener_decide: [{ email: string; accountId: AccountId; allow: boolean }, null];

  // İstenmeyen koruması
  /**
   * Postanın göndericisini engeller: adres `Settings.blocked` listesine girer (zaten varsa
   * yinelenmez), bu hesabın gelen kutusundaki o göndericiden gelen postalar İstenmeyen'e (kutu
   * yoksa Çöp'e) taşınır. `mh:settings` ve `mh:changed` yayar. Kendi adresimiz ya da bozuk adres
   * engellenemez (`invalid`). Engeli kaldırmak `settings_set` ile yapılır.
   */
  sender_block: [{ id: MessageId }, BlockResult];
  /**
   * "Güvenli / İstenmeyen değil": gönderici bu hesapta kabul edilmiş sayılır (sonraki postaları
   * puan almaz, alan adı engelinden muaftır), postalarındaki şüpheli işareti kalkar, adresi
   * `Settings.blocked` listesinden çıkar (alan adı girdisine dokunulmaz); posta İstenmeyen
   * kutusundaysa gelen kutusuna döner. `mh:settings` ve `mh:changed` yayar.
   */
  spam_trust: [{ id: MessageId }, null];

  // Daha eski postalar, kalıcı silme
  /**
   * İlk eşitleme kutu başına en yeni 300 postayı indirir. Bu komut görünümün karşılık geldiği
   * sunucu kutularında (gelen kutusu: seçili hesabın ya da tüm hesapların gelen kutuları;
   * `trash`, `sent`, `archive`, `drafts`: o roldeki kutular; `mailbox`: o kutu) sunucuda olup
   * yerelde bulunmayan postaların en yeni bir sonraki partisini (kutu başına 300) indirir,
   * `mh:changed` yayar. Kutu henüz eşitlenmediyse `{ fetched: 0, more: true }` dönebilir.
   * Diğer görünümlerde `{ fetched: 0, more: false }`. Çevrimdışıysa `network`.
   */
  messages_older: [{ view: View; accountId: AccountId | null }, OlderResult];
  /**
   * Postaları kalıcı siler (sunucuda da); geri alınamaz. Yalnız Çöp ya da İstenmeyen kutusundaki
   * postalar için: başka kutudan bir kimlik varsa hiçbirine dokunulmaz, `invalid` döner.
   */
  messages_delete: [{ ids: MessageId[] }, null];
  /**
   * Hesabın (null: tüm hesapların) Çöp ya da İstenmeyen kutusundaki bütün postaları kalıcı siler
   * (sunucuda henüz indirilmemiş olanlar dahil); yerelde görünen silinmiş posta sayısını döndürür.
   * Geri alınamaz.
   */
  mailbox_empty: [{ accountId: AccountId | null; role: 'trash' | 'junk' }, number];

  // Liste: göndericiye göre seçim, sabitleme, etiketler (hepsi yerel)
  /**
   * Gönderenin kapsamdaki postaları, yeniden eskiye. Kapsam: `view` klasör ya da
   * etiket görünümüyse o, yoksa gelen kutusu; `accountId` verilirse yalnız o hesap.
   */
  messages_by_sender: [{ accountId: AccountId | null; email: string; view: View | null }, MessageId[]];
  /** Sabitler ya da sabitlemeyi kaldırır; sunucuya yazılmaz. */
  messages_pin: [{ ids: MessageId[]; pinned: boolean }, null];
  tags_list: [Record<string, never>, Tag[]];
  /** Kaydeder (id boşsa yeni); sadeleştirilmiş etiketi döner. */
  tag_save: [{ tag: Tag }, Tag];
  /** Etiketi siler; postalardan da kalkar. */
  tag_delete: [{ id: string }, null];
  /** Etiketi postalara ekler (`on`) ya da kaldırır. */
  messages_tag: [{ ids: MessageId[]; tagId: string; on: boolean }, null];

  // Cihazlar arası aktarım (tek QR, yalnız yerel ağ)
  /**
   * Bu bilgisayarda aktarım teklifi açar: paket hazırlanır, yerel kapı dinlenir; QR, metin kodu ve
   * süre döner. Durumlar `mh:transfer` olayıyla gelir. Açık bir teklif varsa sessizce kapanır.
   * `includeSecrets`: parolalar ve OAuth yenileme jetonları da pakete girer.
   */
  transfer_begin: [{ includeSecrets: boolean }, TransferOffer];
  /** Açık teklifi kapatır (`cancelled` olayı gelir); teklif yoksa sessizce geçer. */
  transfer_cancel: [Record<string, never>, null];
  /** QR'dan okunan ya da yapıştırılan kodla bilgisayardan paketi alır; özet 5 dk bellekte bekler. */
  transfer_receive: [{ code: string }, TransferPreview];
  /** Bekleyen paketi seçime göre uygular, sonucu bilgisayara bildirir ve raporu döner. */
  transfer_apply: [{ previewId: string; choice: TransferChoice }, TransferReport];

  // Parola kilidi (isteğe bağlı; varsayılan kapalı). Bu komutlar çekirdek kapalıyken de çalışır.
  lock_status: [Record<string, never>, LockStatus];
  /** Kilidi kurar: veritabanı anahtarı parolayla sarılır (Argon2id + AES-256-GCM), düz anahtar silinir. */
  lock_enable: [{ password: string }, LockStatus];
  /** Kilidi kaldırır; mevcut parola gerekir. */
  lock_disable: [{ password: string }, LockStatus];
  /** Parolayı değiştirir; mevcut parola gerekir. */
  lock_change: [{ current: string; next: string }, LockStatus];
  /**
   * Kilidi açar: doğru parolada çekirdek kapalıysa başlar, arayüz kilidi kalkar. Yanlış parola
   * `auth` hatası; beş hatadan sonra üstel bekleme (`locked` hatası + `retryAfterMs`).
   */
  lock_unlock: [{ password: string }, LockStatus];
  /** Yalnız arayüzü kilitler (telefon arka plandan 1 dk'dan uzun sürede döndü); çekirdek sürer. */
  lock_ui_lock: [Record<string, never>, LockStatus];
  /** "Pencereyi her açışta parola sor" tercihi. */
  lock_set_relock: [{ on: boolean }, LockStatus];
  /**
   * Parola unutuldu: yerel veritabanı, kilit kaydı ve hesapların parolaları silinir; uygulama ilk
   * açılış ekranına döner (çekirdek açıkken uygulama yeniden başlar). Sunucudaki postalar kalır.
   */
  lock_reset_local: [Record<string, never>, LockStatus];

  // İki kabukta aynı adla, kabuğa özgü gövdeyle (ortak listede değil)
  /**
   * Açılışta başlama açık mı. Masaüstü: oturum açılınca Mailhere pencere açmadan tepside başlar
   * (Windows `Run` kaydı, Linux XDG autostart); sistemin başlangıç ayarlarından kapatılmışsa `false`.
   * Android: telefon açılınca arka plan hizmeti başlar. Kullanıcı hiç seçmediyse açık.
   */
  autostart_get: [Record<string, never>, boolean];
  /** Açılışta başlamayı açar ya da kapatır; seçim kaydedilir (kapalıysa bir daha kendiliğinden açılmaz). Son durumu döner. */
  autostart_set: [{ on: boolean }, boolean];
  /**
   * Yalnız masaüstü: dış bağlantıyı (http, https) varsayılan uygulamayla açar. Postadaki
   * `mailto:` bağlantısı buraya gelmez; arayüz yazma ekranını açar (`lib/mail/open.ts`).
   * AppImage'da açıcı paketin ortam değişkenlerinden arındırılır (yoksa tarayıcı açılmaz).
   */
  link_open: [{ url: string }, null];
  /**
   * Yalnız masaüstü: Mailhere varsayılan posta uygulaması mı (başka uygulamalardaki `mailto:`
   * bağlantıları Mailhere'nin yazma penceresini açar). Linux `mimeapps.list`, Windows kullanıcı seçimi.
   */
  default_mail_get: [Record<string, never>, DefaultMailState];
  /**
   * Mailhere'yi varsayılan yapar ve son durumu döner. Linux'ta doğrudan; Windows'ta
   * (`viaSettings`) sistemin "Varsayılan uygulamalar" sayfasını açar, durum değişmeden döner.
   */
  default_mail_set: [Record<string, never>, DefaultMailState];

  // Yalnız mobil kabuk (Android; masaüstü kabukta tanımlı değil)
  /**
   * Android: pil kısıtlaması. `unrestricted` pil optimizasyonundan muaf; `optimized` varsayılan
   * (Android arka plandaki uygulamayı uyutabilir); `restricted` kullanıcı "Kısıtlı" seçmiş.
   */
  battery_status: [Record<string, never>, 'unrestricted' | 'optimized' | 'restricted'];
  /**
   * Android: kısıtlamayı kaldırma. Optimizasyondaysa sistemin "pil optimizasyonunu yok say" isteği,
   * "Kısıtlı"ysa uygulamanın ayar sayfası açılır; kullanıcı dönünce biter, durum yeniden okunur.
   */
  battery_settings: [Record<string, never>, null];
  /** Android: "Anlık bildirim" (sürekli bağlantı, sessiz ön plan hizmeti) açık mı. */
  background_mode_get: [Record<string, never>, boolean];
  /** Android: anlık bildirimi açar ya da kapatır; son durumu döner. Açılış uygulama ekrandayken yapılır. */
  background_mode_set: [{ on: boolean }, boolean];
  /** Kamerayla QR okutur; okunan metin, vazgeçilirse null. */
  qr_scan: [Record<string, never>, string | null];
  /** Bildirim izni ister; sonuç "granted" | "denied" | "prompt" (Android 13 öncesi hep "granted"). */
  notification_permission: [Record<string, never>, string];
  /** Android: bildirim izni durumu, sormadan (`granted` | `denied` | `prompt` | `promptWithRationale`). */
  notification_status: [Record<string, never>, string];
  /** Android: uygulamanın sistem bildirim ayarlarını açar (izin kalıcı reddedildiyse). */
  notification_settings: [Record<string, never>, null];
  /**
   * Android: durum ve gezinme çubuğu simgelerini uygulamanın temasına uydurur. `theme`
   * (seçilen tema) ve `black` (AMOLED siyah tercihi) verilirse kabuk sonraki açılışın
   * açılış ekranını ve pencere zeminini de buna göre çizer.
   */
  system_bars: [{ dark: boolean; theme?: Theme; black?: boolean }, null];
  /** Android: kısa titreşim (kaydırma eşiği, uzun basış onayı, ret); sistemin dokunma geri bildirimi ayarına uyar. */
  haptic: [{ kind: HapticKind }, null];
  /**
   * Android: eki kullanıcının seçtiği yere kaydeder (sistemin belge oluşturucusu). Seçilen
   * yerin adresi; kullanıcı vazgeçerse null.
   */
  attachment_save: [{ id: MessageId; index: number }, string | null];
  /** Android: eki sistemin paylaşım sayfasına verir (başka uygulamaya gönder). */
  attachment_share: [{ id: MessageId; index: number }, null];
}

export type CommandName = keyof Commands;
export type CommandArgs<K extends CommandName> = Commands[K][0];
export type CommandResult<K extends CommandName> = Commands[K][1];
