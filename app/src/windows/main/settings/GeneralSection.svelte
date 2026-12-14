<script lang="ts">
  import { toAppError, type DefaultMailState, type Density, type Language, type Theme } from '../../../lib/api';
  import { autostart, setAutostart } from '../../../lib/autostart';
  import { defaultMail, setDefaultMail } from '../../../lib/defaultMail';
  import Icon from '../../../lib/ui/Icon.svelte';
  import { t, type MessageKey } from '../../../lib/i18n/index.svelte';
  import { isMobileShell } from '../../../lib/shell';
  import { showToast } from '../../../lib/ui/toast.svelte';
  import { settings, updateSettings } from '../../../lib/stores/settings.svelte';
  import { percent, scale, SCALES, setScale } from '../scale.svelte';
  import { setTeach, teachPref } from '../teach.svelte';

  const s = $derived(settings.value);

  const themes: [Theme, MessageKey][] = [
    ['system', 'set.theme.system'],
    ['light', 'set.theme.light'],
    ['dark', 'set.theme.dark'],
  ];
  const languages: [Language, string][] = [
    ['tr', 'Türkçe'],
    ['en', 'English'],
  ];
  const densities: [Density, MessageKey][] = [
    ['comfortable', 'set.density.comfortable'],
    ['compact', 'set.density.compact'],
  ];

  // Açılışta başlama: masaüstünde tepside (pencere açmadan), telefonda arka
  // planda. Komut yoksa satır gizli; anahtar hemen döner, yazılamazsa son
  // durum okunur ve neden yazılır. Beklerken devre dışı bırakılmaz (odak
  // kaybolmasın); o arada gelen dokunuş geri alınır.
  let auto = $state<boolean | null>(null);
  let autoBusy = $state(false);
  $effect(() => {
    void autostart().then((on) => {
      if (!autoBusy) auto = on;
    });
  });

  async function toggleAuto(input: HTMLInputElement) {
    if (autoBusy) {
      input.checked = auto ?? false;
      return;
    }
    const on = input.checked;
    auto = on;
    autoBusy = true;
    try {
      auto = await setAutostart(on);
    } catch (e) {
      auto = await autostart();
      showToast({ text: t('toast.error', { message: toAppError(e).message }) });
    } finally {
      autoBusy = false;
    }
  }

  // Varsayılan posta uygulaması (yalnız masaüstü): komut yoksa satır gizli.
  // Windows'ta seçimi kullanıcı sistem ayarlarında yapar; pencereye dönünce
  // durum yeniden okunur.
  let mail = $state<DefaultMailState | null>(null);
  let mailBusy = $state(false);
  $effect(() => {
    if (isMobileShell) return;
    const refresh = () => void defaultMail().then((m) => (mail = m));
    refresh();
    window.addEventListener('focus', refresh);
    return () => window.removeEventListener('focus', refresh);
  });

  async function makeDefault() {
    if (mailBusy) return;
    mailBusy = true;
    try {
      mail = await setDefaultMail();
      if (mail.isDefault) showToast({ text: t('set.defaultMail.done') });
    } catch (e) {
      showToast({ text: t('toast.error', { message: toAppError(e).message }) });
    } finally {
      mailBusy = false;
    }
  }
</script>

<h2 class="page">{t('set.nav.general')}</h2>

<h3 class="set-h">{t('set.appearance')}</h3>
<div class="set-row">
  <span class="set-name">{t('set.theme')}</span>
  <div class="seg-track" role="radiogroup" aria-label={t('set.theme')}>
    {#each themes as [v, k] (v)}
      <button class="seg" role="radio" aria-checked={s.theme === v} onclick={() => updateSettings({ theme: v })}>{t(k)}</button>
    {/each}
  </div>
</div>
<div class="set-row top">
  <span class="set-name">{t('set.darkMail')}<span class="set-hint">{t('set.darkMailHint')}</span></span>
  <input
    type="checkbox"
    role="switch"
    class="switch"
    aria-label={t('set.darkMail')}
    checked={s.darkMail}
    onchange={(e) => updateSettings({ darkMail: (e.currentTarget as HTMLInputElement).checked })}
  />
</div>
<div class="set-row top">
  <span class="set-name">{t('set.conversation')}<span class="set-hint">{t('set.conversationHint')}</span></span>
  <input
    type="checkbox"
    role="switch"
    class="switch"
    aria-label={t('set.conversation')}
    checked={s.conversationView}
    onchange={(e) => updateSettings({ conversationView: (e.currentTarget as HTMLInputElement).checked })}
  />
</div>
<div class="set-row">
  <span class="set-name">{t('set.density')}</span>
  <div class="seg-track" role="radiogroup" aria-label={t('set.density')}>
    {#each densities as [v, k] (v)}
      <button class="seg" role="radio" aria-checked={s.density === v} onclick={() => updateSettings({ density: v })}>{t(k)}</button>
    {/each}
  </div>
</div>

{#if !isMobileShell}
  <!-- Masaüstü: arayüz ölçeği ve kısayol ipuçları (kişisel, bu bilgisayarda). -->
  <div class="set-row top">
    <span class="set-name">{t('set.scale')}<span class="set-hint">{t('set.scaleHint')}</span></span>
    <div class="seg-track" role="radiogroup" aria-label={t('set.scale')}>
      {#each SCALES as v (v)}
        <button class="seg num" role="radio" aria-checked={scale.value === v} onclick={() => setScale(v)}>%{percent(v)}</button>
      {/each}
    </div>
  </div>
  <div class="set-row top">
    <span class="set-name">{t('set.teach')}<span class="set-hint">{t('set.teachHint')}</span></span>
    <input
      type="checkbox"
      role="switch"
      class="switch"
      aria-label={t('set.teach')}
      checked={teachPref.on}
      onchange={(e) => setTeach((e.currentTarget as HTMLInputElement).checked)}
    />
  </div>
{/if}

<h3 class="set-h">{t('set.languageTitle')}</h3>
<div class="set-row">
  <span class="set-name">{t('set.language')}</span>
  <div class="seg-track" role="radiogroup" aria-label={t('set.language')}>
    {#each languages as [v, label] (v)}
      <button class="seg" role="radio" aria-checked={s.language === v} onclick={() => updateSettings({ language: v })}>{label}</button>
    {/each}
  </div>
</div>

{#if auto !== null}
  <h3 class="set-h">{t('set.startup')}</h3>
  <div class="set-row top">
    <span class="set-name"
      >{t('set.autostart')}<span class="set-hint">{t(isMobileShell ? 'mob.settings.autostartHint' : 'set.autostartHint')}</span></span
    >
    <input
      type="checkbox"
      role="switch"
      class="switch"
      aria-label={t('set.autostart')}
      checked={auto}
      aria-busy={autoBusy}
      onchange={(e) => toggleAuto(e.currentTarget as HTMLInputElement)}
    />
  </div>
{/if}

{#if mail !== null}
  <h3 class="set-h">{t('set.mailLinks')}</h3>
  <div class="set-row top">
    <span class="set-name"
      >{t('set.defaultMail')}<span class="set-hint"
        >{t(mail.isDefault ? 'set.defaultMail.hintOn' : mail.viaSettings ? 'set.defaultMail.hintSettings' : 'set.defaultMail.hint')}</span
      ></span
    >
    {#if mail.isDefault}
      <span class="ok"><Icon name="check" size={16} />{t('set.defaultMail.on')}</span>
    {:else}
      <button class="btn-soft mail-act" aria-busy={mailBusy} onclick={makeDefault}>
        {t(mail.viaSettings ? 'set.defaultMail.openSettings' : 'set.defaultMail.set')}
      </button>
    {/if}
  </div>
{/if}

<style>
  .page {
    font-size: var(--fs-title);
    font-weight: 600;
    letter-spacing: -0.02em;
  }

  .set-h:first-of-type {
    margin-top: 20px;
  }

  /* Izgara hücresini doldurmaz; içeriği kadar yer tutar. */
  .ok,
  .mail-act {
    justify-self: start;
  }

  .ok {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--ok-text);
  }
</style>
