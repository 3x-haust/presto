<script lang="ts">
  import Shell from '../components/Shell.svelte';
  import Logo from '../components/Logo.svelte';
  import Icon from '../components/Icon.svelte';
  import PasswordInput from '../components/PasswordInput.svelte';
  import WordGrid from '../components/WordGrid.svelte';
  import { api, failOf, pickSave } from '../lib/api';
  import { errorText, t } from '../lib/i18n';
  import { app, refreshAll, toastError, copyValue } from '../lib/state.svelte';

  let { onfinish }: { onfinish: () => void } = $props();

  let step = $state<1 | 2 | 3>(1);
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
  <div class="steps" aria-label={t('setup.step', { n: step })}>
    {#each [1, 2, 3] as s}<span class:on={s <= step}></span>{/each}
  </div>

  {#if step === 1}
    <div class="head">
      <Logo size={52} animate />
      <p class="welcome">{t('setup.welcome')}</p>
      <h1>{t('setup.passwordTitle')}</h1>
      <p class="muted">{t('setup.passwordBody')}</p>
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
        <span class="hint">{t('setup.secretKeyHint')}</span>
      </div>
      <button class="btn quiet icon" onclick={() => copyValue(made!.secretKey, true)} aria-label={t('common.copy')}><Icon name="copy" /></button>
    </div>
    <div class="kit">
      <button class="btn" class:saved={kitSaved} onclick={saveKit}>
        <Icon name={kitSaved ? 'check' : 'download'} />{kitSaved ? t('setup.kitSaved') : t('setup.saveKit')}
      </button>
      <span class="hint">{t('setup.kitHint')}</span>
    </div>
    <label class="check">
      <input type="checkbox" bind:checked={understood} />
      <span>{t('setup.understand')}</span>
    </label>
    <button class="btn primary lg block" disabled={!understood} onclick={() => (step = 3)}>{t('common.next')}</button>
  {:else}
    <div class="head done">
      <div class="burst"><Logo size={72} animate /></div>
      <h1>{t('setup.doneTitle')}</h1>
      <p class="muted">{t('setup.doneBody')}</p>
    </div>
    <div class="col">
      <button class="btn primary lg block" onclick={() => finish('import')}><Icon name="download" />{t('setup.import')}</button>
      <button class="btn lg block" onclick={() => finish('empty')}>{t('setup.startEmpty')}</button>
    </div>
  {/if}
</Shell>

<style>
  .steps {
    display: flex;
    gap: var(--sp-1);
    justify-content: center;
  }
  .steps span {
    width: 22px;
    height: 4px;
    border-radius: var(--r-full);
    background: var(--border-strong);
    transition: background var(--dur) var(--ease);
  }
  .steps span.on {
    background: var(--accent);
  }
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
  .welcome {
    margin-top: var(--sp-3);
    font-size: var(--text-sm);
    font-weight: var(--w-semibold);
    color: var(--accent-text);
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-bold);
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
  .kit .hint {
    margin: 0;
  }
  .saved {
    color: var(--ok);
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
    accent-color: var(--accent);
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
  }
  .burst {
    padding: var(--sp-3);
    border-radius: var(--r-full);
    background: radial-gradient(circle, color-mix(in srgb, var(--spark) 30%, transparent) 0%, transparent 70%);
  }
</style>
