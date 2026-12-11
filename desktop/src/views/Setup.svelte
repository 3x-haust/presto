<script lang="ts">
  import Shell from '../components/Shell.svelte';
  import Logo from '../components/Logo.svelte';
  import Icon from '../components/Icon.svelte';
  import PasswordInput from '../components/PasswordInput.svelte';
  import WordGrid from '../components/WordGrid.svelte';
  import { api, failOf, inTauri, on, onFileDrop, pickSave } from '../lib/api';
  import { errorText, t } from '../lib/i18n';
  import { app, refreshAll, toastError, copyValue } from '../lib/state.svelte';
  import { phone } from '../lib/platform';
  import BrowserConnect from '../components/BrowserConnect.svelte';
  import ImportFinder from '../components/ImportFinder.svelte';
  import ImportSheet from './sheets/ImportSheet.svelte';
  import StepIcon from '../components/StepIcon.svelte';

  let { onfinish }: { onfinish: () => void } = $props();

  type Step = 'welcome' | 'password' | 'words' | 'touch' | 'access' | 'browser' | 'import' | 'join';
  let step = $state<Step>('welcome');
  let imported = $state(0);
  let picked = $state<string | null>(null);
  let bioBusy = $state(false);
  let bioError = $state('');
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
  let ax = $state<boolean | null>(null);
  let axAsked = $state(false);

  if (!phone) api.axState().then((v) => (ax = v)).catch(() => {});
  if (inTauri && !phone) on('ax', (v: boolean) => (ax = v));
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
      step = 'words';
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
    step = 'welcome';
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

  async function afterWords() {
    try {
      await api.setupFinish();
    } catch (e) {
      toastError(e);
      return;
    }
    if (made?.offerBiometric) step = 'touch';
    else afterTouch();
  }

  function afterTouch() {
    if (phone) return done();
    step = ax === false ? 'access' : 'browser';
  }

  function askAccess() {
    axAsked = true;
    api.axGuide().catch(toastError);
  }

  async function turnOnTouch() {
    bioBusy = true;
    bioError = '';
    try {
      app.status = await api.enableBiometric(t('bio.enableReason'));
      afterTouch();
    } catch (e) {
      const f = failOf(e);
      if (f.code !== 'biometric-cancelled') bioError = errorText(f);
    }
    bioBusy = false;
  }

  async function skipTouch() {
    try {
      app.status = await api.declineBiometric();
    } catch {}
    afterTouch();
  }

  async function done() {
    await refreshAll();
    onfinish();
  }

  $effect(() => {
    if (step !== 'import' || !inTauri) return;
    let off: (() => void) | undefined;
    onFileDrop((paths) => {
      const p = paths.find((x) => /\.(csv|json)$/i.test(x));
      if (p) picked = p;
    }).then((f) => (off = f));
    return () => off?.();
  });
</script>

<Shell width={step === 'words' ? 520 : step === 'access' ? 460 : step === 'browser' || step === 'import' ? 560 : 400}>
  {#if step === 'welcome'}
    <div class="head hero">
      <div class="mark"><Logo size={96} halo /></div>
      <h1 class="big">{t('onb.welcomeTitle')}</h1>
      <p>{t('onb.welcomeBody')}</p>
    </div>
    <div class="actions">
      <button class="btn primary lg block" onclick={() => (step = 'password')}>{t('onb.start')}</button>
      <button class="btn quiet block other" onclick={() => ((error = ''), (step = 'join'))}>{t('setup.join')}</button>
    </div>
  {:else if step === 'password'}
    <div class="head hero">
      <StepIcon name="key" />
      <h1>{t('setup.passwordTitle')}</h1>
      <p>{t('onb.passwordBody')}</p>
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
    <button class="btn quiet block other" onclick={() => ((error = ''), (step = 'welcome'))}>{t('common.back')}</button>
  {:else if step === 'join'}
    <div class="head hero">
      <StepIcon name="globe" />
      <h1>{t('join.title')}</h1>
      <p>{t('join.body')}</p>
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
  {:else if step === 'words' && made}
    <div class="head hero">
      <StepIcon name="note" />
      <h1>{t('setup.recoveryTitle')}</h1>
      <p>{t('onb.recoveryBody')}</p>
    </div>
    <WordGrid words={made.words} />
    <div class="card sk">
      <div class="sk-text">
        <span class="label">{t('setup.secretKey')}</span>
        <span class="mono selectable key">{made.secretKey}</span>
      </div>
      <button class="btn quiet icon" onclick={() => copyValue(made!.secretKey, true, 'secret')} aria-label={t('common.copy')}><Icon name={app.copied === 'secret' ? 'check' : 'copy'} /></button>
      <button class="btn" onclick={saveKit}>
        {#if kitSaved}<Icon name="check" size={14} stroke={2.2} />{/if}{kitSaved ? t('setup.kitSaved') : t('setup.saveKit')}
      </button>
    </div>
    <label class="check">
      <input type="checkbox" bind:checked={understood} />
      <span>{t('setup.understand')}</span>
    </label>
    <button class="btn primary lg block" disabled={!understood} onclick={afterWords}>{t('common.next')}</button>
  {:else if step === 'touch'}
    <div class="head hero">
      <StepIcon name="fingerprint" />
      <h1>{t('onb.touchTitle')}</h1>
      <p>{t('onb.touchBody')}</p>
    </div>
    <div class="actions">
      {#if bioError}<p class="error-text center">{bioError}</p>{/if}
      <button class="btn primary pill" disabled={bioBusy} onclick={turnOnTouch}>{t('onb.touchOn')}</button>
      <button class="btn quiet other" onclick={skipTouch}>{t('onb.later')}</button>
    </div>
  {:else if step === 'access'}
    <div class="head hero">
      <StepIcon name="wand" />
      <h1>{t('access.title')}</h1>
      <p>{t('access.body')}</p>
    </div>
    <div class="card perm">
      <div class="perm-text"><b>{t('access.name')}</b><span>{t('access.hint')}</span></div>
      {#if ax}
        <span class="granted"><Icon name="check" size={14} stroke={2.4} />{t('access.granted')}</span>
      {:else}
        <button class="btn primary" onclick={askAccess}>{axAsked ? t('access.waiting') : t('access.allow')}</button>
      {/if}
    </div>
    <div class="actions row">
      {#if made?.offerBiometric}<button class="btn round" onclick={() => (step = 'touch')} aria-label={t('common.back')}><Icon name="arrowLeft" size={16} stroke={2} /></button>{/if}
      <button class="btn primary pill" onclick={() => (step = 'browser')}>{ax ? t('onb.continue') : t('onb.later')}<Icon name="arrowRight" size={15} stroke={2.2} /></button>
    </div>
  {:else if step === 'browser'}
    <div class="head hero">
      <StepIcon name="puzzle" />
      <h1>{t('onb.browserTitle')}</h1>
      <p>{t('onb.browserBody')}</p>
    </div>
    <BrowserConnect cards />
    <div class="actions row">
      {#if ax !== null || made?.offerBiometric}<button class="btn round" onclick={() => (step = ax !== null ? 'access' : 'touch')} aria-label={t('common.back')}><Icon name="arrowLeft" size={16} stroke={2} /></button>{/if}
      <button class="btn primary pill" onclick={() => (step = 'import')}>{app.browser ? t('onb.continue') : t('onb.skip')}<Icon name="arrowRight" size={15} stroke={2.2} /></button>
    </div>
  {:else if step === 'import'}
    <div class="head hero">
      <StepIcon name="download" />
      <h1>{t('onb.importTitle')}</h1>
      <p>{t('onb.importBody')}</p>
    </div>
    <ImportFinder
      cards
      onimported={(n) => (imported += n)}
      onpick={(p) => (picked = p)}
    />
    <div class="actions row">
      <button class="btn round" onclick={() => (step = 'browser')} aria-label={t('common.back')}><Icon name="arrowLeft" size={16} stroke={2} /></button>
      <button class="btn primary pill" onclick={done}>{imported ? t('onb.finish') : t('onb.skip')}<Icon name="arrowRight" size={15} stroke={2.2} /></button>
    </div>
  {/if}
</Shell>


{#if picked}
  <ImportSheet path={picked} onclose={() => (picked = null)} />
{/if}

<style>
  .hero {
    gap: var(--sp-3);
  }
  .mark {
    margin-bottom: var(--sp-3);
    filter: drop-shadow(0 18px 30px rgba(0, 0, 0, 0.22));
    animation: float 6s ease-in-out infinite;
  }
  @keyframes float {
    50% {
      transform: translateY(-4px);
    }
  }
  .big {
    font-size: var(--text-3xl) !important;
  }
  .actions {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sp-2);
  }
  .actions.row {
    flex-direction: row;
    justify-content: center;
    margin-top: var(--sp-2);
  }
  .actions :global(.btn.block) {
    align-self: stretch;
  }
  :global(.btn.pill) {
    height: 38px;
    padding: 0 var(--sp-5);
    border-radius: var(--r-full);
    font-size: var(--text-md);
    gap: 8px;
  }
  :global(.btn.round) {
    width: 38px;
    height: 38px;
    padding: 0;
    border-radius: var(--r-full);
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
    padding: var(--sp-6);
  }
  .hint.warn {
    color: var(--warn);
  }
  .sk {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: var(--sp-3) var(--sp-3) var(--sp-3) var(--sp-5);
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
    background: transparent;
    box-shadow: none;
    color: var(--fg-2);
  }
  .other:hover {
    color: var(--fg);
  }
  .center {
    text-align: center;
  }
  .perm {
    display: flex;
    align-items: center;
    gap: var(--sp-4);
    padding: var(--sp-4) var(--sp-4) var(--sp-4) var(--sp-5);
  }
  .perm-text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .perm-text span {
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .granted {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: var(--ok);
    font-weight: var(--w-semibold);
  }
</style>
