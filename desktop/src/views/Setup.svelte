<script lang="ts">
  import Shell from '../components/Shell.svelte';
  import Logo from '../components/Logo.svelte';
  import Icon from '../components/Icon.svelte';
  import PasswordInput from '../components/PasswordInput.svelte';
  import WordGrid from '../components/WordGrid.svelte';
  import { api, failOf, pickSave } from '../lib/api';
  import { errorText, t } from '../lib/i18n';
  import { app, refreshAll, toastError, copyValue } from '../lib/state.svelte';
  import { phone } from '../lib/platform';

  let { onfinish }: { onfinish: () => void } = $props();

  let step = $state<1 | 2 | 3 | 'join'>(1);
  let code = $state('');
  let joinedFrom = $state('');
  let jpw = $state('');
  let pw = $state('');
  let pw2 = $state('');
  let error = $state('');
  let busy = $state(false);
  let shake = $state(false);
  let made = $state<{ words: string[]; secretKey: string; kitPath: string; offerBiometric: boolean } | null>(null);
  let understood = $state(false);
  let kitSaved = $state(false);

  const tooShort = $derived(pw.length > 0 && pw.length < 8);

  async function create() {
    error = '';
    if (pw.length < 8) return fail(t('err.short'));
    if (pw !== pw2) return fail(t('err.mismatch'));
    busy = true;
    try {
      made = await api.setupCreate(pw, pw2);
      pw = '';
      pw2 = '';
      step = 2;
    } catch (e) {
      fail(errorText(failOf(e)));
    }
    busy = false;
  }

  async function connect() {
    error = '';
    busy = true;
    try {
      joinedFrom = (await api.pairJoin(code.trim())).name;
    } catch (e) {
      fail(errorText(failOf(e)));
    }
    busy = false;
  }

  async function scanCode() {
    error = '';
    try {
      const bs = await import('@tauri-apps/plugin-barcode-scanner');
      let perm = await bs.checkPermissions();
      if (perm !== 'granted') perm = await bs.requestPermissions();
      if (perm !== 'granted') return;
      const r = await bs.scan({ formats: [bs.Format.QRCode], windowed: false });
      code = r.content;
      await connect();
    } catch (e) {
      fail(errorText(failOf(e)));
    }
  }

  async function finishJoin() {
    error = '';
    busy = true;
    try {
      const r = await api.pairFinish(jpw);
      jpw = '';
      app.status = r;
      await refreshAll();
      onfinish();
      if (r.offerBiometric) app.sheet = { name: 'biometric-offer' };
    } catch (e) {
      fail(errorText(failOf(e)));
    }
    busy = false;
  }

  function leaveJoin() {
    api.pairCancel().catch(() => {});
    code = '';
    joinedFrom = '';
    jpw = '';
    error = '';
    step = 1;
  }

  function fail(msg: string) {
    error = msg;
    shake = true;
    setTimeout(() => (shake = false), 400);
  }

  async function saveKit() {
    if (!made) return;
    const path = await pickSave(made.kitPath, [{ name: 'Text', extensions: ['txt'] }]);
    if (!path) return;
    try {
      await api.setupSaveKit(path);
      kitSaved = true;
    } catch (e) {
      toastError(e);
    }
  }

  async function finish(next: 'import' | 'empty') {
    try {
      await api.setupFinish();
      await refreshAll();
    } catch (e) {
      toastError(e);
      return;
    }
    onfinish();
    if (next === 'import') app.sheet = { name: 'import' };
    else if (made?.offerBiometric) app.sheet = { name: 'biometric-offer' };
  }
</script>

<Shell width={step === 2 ? 500 : 400}>
  {#if step === 1}
    <div class="head">
      <Logo size={52} />
      <h1>{t('setup.passwordTitle')}</h1>
    </div>
    <form class="card form" class:shake onsubmit={(e) => (e.preventDefault(), create())}>
      <div>
        <label class="label" for="pw1">{t('common.password')}</label>
        <PasswordInput id="pw1" bind:value={pw} autofocus invalid={tooShort} />
        <p class="hint" class:warn={tooShort}>{t('common.rule8')}</p>
      </div>
      <div>
        <label class="label" for="pw2">{t('common.confirmPassword')}</label>
        <PasswordInput id="pw2" bind:value={pw2} invalid={pw2.length > 0 && pw2 !== pw.slice(0, pw2.length)} onenter={create} />
      </div>
      {#if error}<p class="error-text">{error}</p>{/if}
      <button class="btn primary lg block" disabled={busy || !pw || !pw2}>{busy ? t('common.working') : t('common.next')}</button>
    </form>
    <button class="btn quiet block other" onclick={() => ((error = ''), (step = 'join'))}>{t('setup.join')}</button>
  {:else if step === 'join'}
    <div class="head">
      <Logo size={52} />
      <h1>{t('join.title')}</h1>
      <p class="muted">{t('join.body')}</p>
    </div>
    {#if !joinedFrom}
      <form class="card form" class:shake onsubmit={(e) => (e.preventDefault(), connect())}>
        {#if phone}
          <button type="button" class="btn primary lg block" disabled={busy} onclick={scanCode}>{t('join.scan')}</button>
        {/if}
        <div>
          <label class="label" for="pair-code">{t('join.paste')}</label>
          <input id="pair-code" class="input" bind:value={code} autocomplete="off" autocapitalize="off" spellcheck="false" />
        </div>
        {#if error}<p class="error-text">{error}</p>{/if}
        <button class="btn lg block" class:primary={!phone} disabled={busy || !code.trim()}>{busy ? t('join.connecting') : t('join.connect')}</button>
      </form>
    {:else}
      <form class="card form" class:shake onsubmit={(e) => (e.preventDefault(), finishJoin())}>
        <p>{t('join.found', { name: joinedFrom })} {t('join.password')}</p>
        <PasswordInput id="join-pw" bind:value={jpw} autofocus onenter={finishJoin} invalid={!!error} />
        {#if error}<p class="error-text">{error}</p>{/if}
        <button class="btn primary lg block" disabled={busy || !jpw}>{busy ? t('common.working') : t('join.finish')}</button>
      </form>
    {/if}
    <button class="btn quiet block other" onclick={leaveJoin}>{t('common.back')}</button>
  {:else if step === 2 && made}
    <div class="head left">
      <h1>{t('setup.recoveryTitle')}</h1>
      <p class="muted">{t('setup.recoveryBody')}</p>
    </div>
    <WordGrid words={made.words} />
    <div class="card sk">
      <div class="sk-text">
        <span class="label">{t('setup.secretKey')}</span>
        <span class="mono selectable key">{made.secretKey}</span>
      </div>
      <button class="btn quiet icon" onclick={() => copyValue(made!.secretKey, true, 'secret')} aria-label={t('common.copy')}><Icon name={app.copied === 'secret' ? 'check' : 'copy'} /></button>
    </div>
    <div class="kit">
      <button class="btn" class:saved={kitSaved} onclick={saveKit}>
        {kitSaved ? t('setup.kitSaved') : t('setup.saveKit')}
      </button>
    </div>
    <label class="check">
      <input type="checkbox" bind:checked={understood} />
      <span>{t('setup.understand')}</span>
    </label>
    <button class="btn primary lg block" disabled={!understood} onclick={() => (step = 3)}>{t('common.next')}</button>
  {:else}
    <div class="head done">
      <Logo size={56} />
      <h1>{t('setup.doneTitle')}</h1>
    </div>
    <div class="col">
      <button class="btn primary lg block" onclick={() => finish('import')}>{t('setup.import')}</button>
      <button class="btn lg block" onclick={() => finish('empty')}>{t('setup.startEmpty')}</button>
    </div>
  {/if}
</Shell>

<style>
  .head {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: var(--sp-2);
  }
  .head.left {
    align-items: flex-start;
    text-align: left;
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    letter-spacing: var(--tracking-tight);
    line-height: var(--lh-tight);
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
    padding: var(--sp-5);
  }
  .hint.warn {
    color: var(--warn);
  }
  .sk {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-3) var(--sp-4);
  }
  .sk-text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .sk .label {
    margin: 0;
  }
  .key {
    font-size: var(--text-md);
    color: var(--fg);
    word-break: break-all;
  }
  .kit {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    flex-wrap: wrap;
  }
  .saved {
    color: var(--accent-text);
  }
  .check {
    display: flex;
    gap: var(--sp-2);
    align-items: flex-start;
    font-size: var(--text-md);
    color: var(--fg);
  }
  .check input {
    margin-top: 3px;
    accent-color: var(--accent-press);
  }
  .other {
    margin-top: var(--sp-1);
    background: transparent;
    color: var(--fg-2);
  }
  .other:hover {
    color: var(--fg);
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
  }
</style>
