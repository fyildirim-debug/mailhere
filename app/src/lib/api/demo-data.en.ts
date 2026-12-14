// İngilizce örnek veri: Mağaza ekran görüntüleri ve İngilizce tanıtım için
// (`?ornek=en`; `scripts/magaza-ekran.mjs`). Türkçe örnek verinin
// (`demo-data.ts`) karşılığıdır ama birebir çevirisi değildir: testler Türkçe
// veriye bağlıdır, burası yalnız gösterim içindir. Kişi ve kurumlar gerçek değildir.

import { at, buildDemo, mb, type DemoData, type Seed } from './demo-data';
import type { Account, Address, MailboxRole, Tag } from './types';

const A_WORK = 'demo-is';
const A_HOME = 'demo-kisisel';

const ME_WORK: Address = { name: 'Alex Morgan', email: 'alex@example.com' };
const ME_HOME: Address = { name: 'Alex Morgan', email: 'alex@mail.example' };

const TAGS: Tag[] = [
  { id: 'etiket-fatura', name: 'Invoice', color: '#D08A1E' },
  { id: 'etiket-proje', name: 'Project', color: '#4C6FD8' },
];

const ROLES: [string, string, MailboxRole][] = [
  ['INBOX', 'Inbox', 'inbox'],
  ['Sent', 'Sent', 'sent'],
  ['Drafts', 'Drafts', 'drafts'],
  ['Archive', 'Archive', 'archive'],
  ['Trash', 'Trash', 'trash'],
  ['Junk', 'Spam', 'junk'],
];

/** Rol dışı klasörler: [hesap, yol, ad, üst yol]. */
const FOLDERS: [string, string, string, string | null][] = [
  [A_WORK, 'Projects', 'Projects', null],
  [A_WORK, 'Projects/Mailhere', 'Mailhere', 'Projects'],
  [A_WORK, 'Projects/Migration', 'Server migration', 'Projects'],
  [A_WORK, 'Legal', 'Legal', null],
  [A_HOME, 'Invoices', 'Invoices', null],
];

export function createDemoDataEn(now = new Date()): DemoData {
  const accounts: Account[] = [
    {
      id: A_WORK, name: 'Work', email: ME_WORK.email, displayName: 'Alex Morgan', color: '#4C6FD8', kind: 'imap',
      imap: { host: 'imap.example.com', port: 993, security: 'tls', username: ME_WORK.email },
      smtp: { host: 'smtp.example.com', port: 465, security: 'tls', username: ME_WORK.email },
      jmapUrl: null, createdAt: at(now, -30, 9, 0), auth: 'password', notify: true,
      signatures: [
        { id: 'is-kisa', name: 'Short', body: '— Alex' },
        { id: 'is-tam', name: 'Full', body: 'Alex Morgan\nProduct · Example Ltd.' },
      ],
      signatureNew: 'is-tam', signatureReply: 'is-kisa',
    },
    {
      id: A_HOME, name: 'Personal', email: ME_HOME.email, displayName: 'Alex Morgan', color: '#2E9A61', kind: 'jmap',
      imap: null, smtp: null, jmapUrl: 'https://mail.example/jmap', createdAt: at(now, -30, 9, 5), auth: 'password', notify: true,
      signatures: [], signatureNew: null, signatureReply: null,
    },
  ];

  const mailboxes = [
    ...accounts.flatMap((a) => ROLES.map(([p, n, r]) => mb(a.id, p, n, r))),
    ...FOLDERS.map(([a, p, n, parent]) => mb(a, p, n, 'other', parent)),
  ];

  const daniel: Address = { name: 'Daniel Reed', email: 'daniel.reed@example.com' };
  const maya: Address = { name: 'Maya Chen', email: 'maya.chen@mail.example' };
  const marcus: Address = { name: 'Marcus Hill', email: 'marcus.hill@example.com' };
  const invoices: Address = { name: 'Cloud Invoice', email: 'billing@cloudinvoice.example' };

  const seeds: Seed[] = [
    {
      key: 'e1a', account: A_WORK, role: 'sent', from: ME_WORK, to: [daniel], subject: 'Q4 budget draft',
      body: 'Hi Daniel, could I see the draft before Thursday’s meeting?', date: at(now, -1, 17, 20),
      category: 'people', thread: 'q4',
    },
    {
      key: 'e1b', account: A_WORK, role: 'inbox', from: daniel, to: [ME_WORK], subject: 'Re: Q4 budget draft',
      body: 'Sure, I’ll send it first thing tomorrow.', date: at(now, -1, 18, 4), category: 'people', thread: 'q4',
    },
    {
      key: 'e1', account: A_WORK, role: 'inbox', from: daniel, to: [ME_WORK, maya], subject: 'Re: Q4 budget draft',
      body:
        'Hi Alex,\n\nI’ve attached the final version of the budget draft ahead of Thursday’s meeting. Marketing is down 8% on last quarter; let’s talk through the reasoning when we meet.\n\nCould you take a look at the infrastructure costs? The server refresh line is above the previous quarter, and we could move part of it into Q1.\n\nThe summary deck is attached as well. It should be enough for a ten-minute walkthrough.\n\nThanks,\nDaniel',
      date: at(now, 0, 9, 42), category: 'people', thread: 'q4',
      attachments: [
        { index: 0, name: 'Budget_Q4_draft.xlsx', mime: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet', size: 253_952 },
        { index: 1, name: 'Summary_deck.pdf', mime: 'application/pdf', size: 1_258_291 },
      ],
    },
    {
      // Taze doğrulama kodu: liste satırında kod çipi.
      key: 'e2', account: A_HOME, role: 'inbox', from: { name: 'Cloud Invoice', email: 'security@cloudinvoice.example' }, to: [ME_HOME],
      subject: 'Your sign-in code',
      body:
        'Hello,\n\nSomeone is signing in from a new device. Your verification code is:\n\n731 004\n\nThe code is valid for 10 minutes. If this wasn’t you, change your password.\n\nCloud Invoice',
      date: now.getTime() - 5 * 60_000, unread: true, category: 'notifications', otp: '731004',
    },
    {
      key: 'e3', account: A_HOME, role: 'inbox', from: maya, to: [ME_HOME], subject: 'Brunch on Saturday?',
      body:
        'Hi!\n\nShall we try the new brunch place by the harbour on Saturday? If we meet around 10 we’ll beat the queue.\n\nSam and Priya are coming too. If you’re in, I’ll book a table for four; just let me know by this evening.\n\nLove,\nMaya',
      date: at(now, 0, 8, 15), unread: true, category: 'people',
    },
    {
      key: 'e4', account: A_WORK, role: 'inbox', from: { name: 'GitHub', email: 'notifications@github.com' }, to: [ME_WORK],
      subject: '[mailhere] Build passed · main #128',
      body:
        'Build 128 finished for the main branch of mailhere.\n\nLinux x64 · passed · 2 min 41 s\nWindows x64 · passed · 3 min 12 s\nUnit tests · 214 / 214\nEnd-to-end tests · 38 / 38\n\nPackages were uploaded to the release page. You can manage these notifications in the repository settings.',
      date: at(now, 0, 7, 3), category: 'notifications',
    },
    {
      key: 'e5', account: A_HOME, role: 'inbox', from: { name: 'Swift Parcel', email: 'info@swiftparcel.example' }, to: [ME_HOME],
      subject: 'Your parcel is out for delivery',
      body:
        'Hello,\n\nParcel 4021 8833 17 is out for delivery. The courier will arrive between 2 pm and 6 pm today.\n\nIf you won’t be home, you can redirect the delivery to your nearest pickup point.\n\nSwift Parcel',
      date: at(now, 0, 6, 30), unread: true, category: 'notifications',
    },
    {
      key: 'e6', account: A_HOME, role: 'inbox', from: { name: 'Architect Weekly', email: 'newsletter@architectweekly.example' }, to: [ME_HOME],
      subject: 'Issue 142 · On calm interfaces',
      body:
        'Three reads for this week.\n\nThe sound of space — Why do the empty areas of a screen say the most?\n\nHierarchy with less colour — Seven examples that guide the eye with a single accent.\n\nSlow technology — Does cutting notifications really improve focus?\n\nHappy reading,\nArchitect Weekly',
      html:
        '<div style="max-width:560px;margin:0 auto;font-family:Georgia,serif;color:#222"><img data-mh-src="https://architectweekly.example/cover-142.jpg" alt="Issue 142 cover" width="560" height="220" style="display:block;width:100%;height:auto;background:#eee"><h1 style="font-size:26px;margin:24px 0 8px">On calm interfaces</h1><p>Three reads for this week.</p><p><b>The sound of space</b> — Why do the empty areas of a screen say the most?</p><p><b>Hierarchy with less colour</b> — Seven examples that guide the eye with a single accent.</p><p><b>Slow technology</b> — Does cutting notifications really improve focus?</p><p><a href="https://architectweekly.example/142" target="_blank" rel="noopener noreferrer">Read the full issue</a></p></div>',
      date: at(now, -1, 19, 20), unread: true, category: 'newsletters', remote: true, trackers: 1, cleanedLinks: 2,
      unsubscribe: { url: 'https://architectweekly.example/unsubscribe', mailto: null, oneClick: true },
    },
    {
      key: 'e7', account: A_WORK, role: 'inbox', from: { name: 'Emma Clarke', email: 'emma.clarke@clarkelegal.example' }, to: [ME_WORK],
      subject: 'Contract ready to sign',
      body:
        'Hello Alex,\n\nI’ve made the final changes we discussed. The service term in clause 4 is now 24 months, and the notice period is down to 30 days.\n\nIf that works for you, I can send the e-signature link tomorrow morning.\n\nKind regards,\nEmma Clarke',
      date: at(now, -1, 16, 48), starred: true, category: 'people',
      attachments: [{ index: 0, name: 'Contract_v3.pdf', mime: 'application/pdf', size: 395_264 }],
    },
    {
      key: 'e8', account: A_WORK, role: 'inbox', from: daniel, to: [ME_WORK, marcus], subject: 'Invitation: Sprint planning',
      body:
        'You’re invited to sprint planning.\n\nAgenda: finished work, scope of the next release, risks. Bringing the deck template for notes is enough.\n\nDaniel',
      date: at(now, -1, 10, 5), category: 'people',
      attachments: [{ index: 0, name: 'invite.ics', mime: 'text/calendar', size: 1_412 }],
      invite: {
        uid: 'sprint-planning-42@example.com', summary: 'Sprint planning', start: at(now, 2, 10, 0), end: at(now, 2, 11, 0), allDay: false,
        location: 'Meeting room 2', organizer: daniel, attendees: 3, method: 'request', sequence: 0,
      },
    },
    {
      key: 'e9', account: A_HOME, role: 'inbox', from: invoices, to: [ME_HOME],
      subject: 'Your October invoice is ready',
      body:
        'Dear customer,\n\nYour invoice for October has been issued.\n\nAmount: $124.00\nDue: 24 October\n\nIf you have automatic payment set up, there’s nothing more to do.',
      date: at(now, -1, 11, 2), category: 'notifications', tags: ['etiket-fatura'],
      attachments: [{ index: 0, name: 'Invoice_October.pdf', mime: 'application/pdf', size: 94_208 }],
    },
    {
      key: 'e10a', account: A_WORK, role: 'sent', from: ME_WORK, to: [marcus], subject: 'Server migration plan',
      body: 'Does Saturday night work for the migration?', date: at(now, -3, 10, 30), category: 'people', thread: 'migration',
    },
    {
      key: 'e10', account: A_WORK, role: 'inbox', from: marcus, to: [ME_WORK, daniel], subject: 'Re: Server migration plan',
      body:
        'Hi,\n\nI’ve confirmed the maintenance window for Saturday at 2 am. Let’s take the backups on Friday evening and keep watch for two hours after the move.\n\nThe rollback plan is in the attached document; I’d appreciate a quick look.\n\nMarcus',
      date: at(now, -3, 14, 12), category: 'people', thread: 'migration', tags: ['etiket-proje'],
      attachments: [{ index: 0, name: 'Rollback_plan.pdf', mime: 'application/pdf', size: 215_040 }],
    },
    {
      key: 'e11', account: A_HOME, role: 'inbox', from: maya, to: [ME_HOME], subject: 'Re: Book club',
      body: 'Can I pick this month? I have two short novels in mind.\n\nI’ll send the list by Sunday evening.\n\nMaya',
      date: at(now, -2, 21, 5), category: 'people',
    },
    {
      key: 'e12', account: A_HOME, role: 'inbox', from: { name: 'Design Notes', email: 'hello@designnotes.example' }, to: [ME_HOME],
      subject: 'Colour, light and focus',
      body:
        'Hello,\n\nOn long screen days, what tires the eye is rarely brightness; it’s scattered contrast.\n\nThis issue has five small decisions: soften the background, pick one accent, open up line spacing, reduce motion and group notifications.\n\nSee you next time,\nDesign Notes',
      date: at(now, -3, 8, 0), category: 'newsletters',
      unsubscribe: { url: null, mailto: 'mailto:leave@designnotes.example?subject=unsubscribe', oneClick: false },
    },
    {
      key: 'e13a', account: A_WORK, role: 'sent', from: ME_WORK, to: [daniel, marcus], subject: 'Release plan',
      body: 'Hi both,\n\nI’m thinking of shipping 0.2 next Tuesday. Let me know if the date works.\n\nAlex',
      date: at(now, -5, 9, 0), category: 'people', thread: 'release',
    },
    {
      key: 'e13b', account: A_WORK, role: 'inbox', from: marcus, to: [ME_WORK, daniel], subject: 'Re: Release plan',
      body: 'Tuesday works for me. Nothing blocking on the server side.\n\nMarcus',
      date: at(now, -5, 11, 30), category: 'people', thread: 'release',
    },
    {
      key: 'e13c', account: A_WORK, role: 'inbox', from: daniel, to: [ME_WORK, marcus], subject: 'Re: Release plan',
      body: 'I’ve attached a draft of the release notes; have a look.\n\nTuesday is fine, but let’s move the announcement to the afternoon.\n\nDaniel',
      date: at(now, -4, 16, 10), category: 'people', thread: 'release',
      attachments: [{ index: 0, name: 'Release_notes_0_2.pdf', mime: 'application/pdf', size: 88_064 }],
    },
    {
      key: 'e14', account: A_WORK, role: 'other', box: 'Projects/Mailhere', from: daniel, to: [ME_WORK], subject: 'Roadmap notes',
      body: 'Hi,\n\nLet’s get the folder tree and account settings into this release. Search filters come next.\n\nDaniel',
      date: at(now, -2, 15, 5), unread: true, category: 'people',
    },
    {
      // Şüpheli posta, İstenmeyen kutusunda: sunucu işaretlemiş, benzetilmiş alan adı, yanıt adresi başka.
      key: 'e15', account: A_HOME, role: 'junk',
      from: { name: 'Bank Security', email: 'security@xn--bnka-53d.example' }, to: [ME_HOME],
      replyTo: [{ name: null, email: 'verify@account-confirm.example' }],
      subject: 'Your card has been temporarily blocked',
      body:
        'Dear customer,\n\nWe detected a suspicious transaction and your card has been temporarily blocked. To unblock it, reply to this message and confirm your card details.\n\nBank Security Team',
      date: at(now, -2, 3, 14), category: 'notifications', senderWarning: 'lookalikeDomain',
      spam: { score: 100, reasons: ['serverFlagged', 'lookalikeDomain', 'replyToMismatch'] },
    },
  ];

  return buildDemo(accounts, mailboxes, seeds, ROLES, TAGS);
}
