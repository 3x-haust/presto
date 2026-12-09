<script lang="ts">
  import Shell from '../components/Shell.svelte';
  import { inTauri } from '../lib/api';
  import { platform } from '../lib/platform';
  import Logo from '../components/Logo.svelte';
  import Icon from '../components/Icon.svelte';
  import PasswordInput from '../components/PasswordInput.svelte';
  import RecoveryInput from '../components/RecoveryInput.svelte';
  import ResetSheet from './sheets/ResetSheet.svelte';
  import { api, failOf } from '../lib/api';
  import { errorText, t } from '../lib/i18n';
  import { app, refreshAll, copyValue } from '../lib/state.svelte';

  type Step = 'unlock' | 'recover' | 'newpw' | 'done';
  let step = $state<Step>('unlock');
  let pw = $state('');
  let error = $state('');
  let busy = $state(false);
  let shake = $state(false);
  let input = $state<HTMLInputElement>();
  let words = $state('');
  let mode = $state<'words' | 'pieces'>('words');
  let npw = $state('');
  let npw2 = $state('');
  let newSecret = $state<string | null>(null);
  let resetting = $state(false);
  let bioTried = $state(false);
  let bioError = $state('');

  const bio = $derived(app.status?.biometric);
  const canBio = $derived(!!bio?.enabled && !bio?.due);

  function fail(msg: string) {
    error = msg;
    shake = true;
    setTimeout(() => (shake = false), 400);
  }

  async function unlock() {
    if (!pw || busy) return;
    busy = true;
    error = '';
    try {
      const r = await api.unlock(pw);
      pw = '';
      await refreshAll();
      if (r.offerBiometric) app.sheet = { name: 'biometric-offer' };
    } catch (e) {
      pw = '';
      fail(errorText(failOf(e)));
      input?.focus();
    }
    busy = false;
  }

  async function touchId() {
    busy = true;
    bioError = '';
    try {
      await api.unlockBiometric(t('unlock.touchIdReason'));
      await refreshAll();
    } catch (e) {
      const f = failOf(e);
      if (f.code !== 'biometric-cancelled') bioError = errorText(f);
      await refreshAll();
      input?.focus();
    }
    busy = false;
  }

  $effect(() => {
    if (canBio && !bioTried && step === 'unlock') {
      bioTried = true;
      touchId();
    }
  });

  $effect(() => {
    if (app.showUnlockPulse) input?.focus();
  });

  $effect(() => {
    if (step !== 'unlock') return;
    const clear = () => (pw = '');
    window.addEventListener('blur', clear);
    window.addEventListener('pagehide', clear);
    return () => {
      window.removeEventListener('blur', clear);
      window.removeEventListener('pagehide', clear);
    };
  });

  $effect(() => {
    if (step === 'unlock' && !canBio) input?.focus();
  });

  const fakeChrome = !inTauri && platform === 'mac' && new URLSearchParams(location.search).get('chrome') !== '0';
  let width = $state(window.innerWidth);

  async function checkWords() {
    busy = true;
    error = '';
    try {
      await api.recoveryCheck(words);
      step = 'newpw';
    } catch (e) {
      fail(errorText(failOf(e)));
    }
    busy = false;
  }

  async function setNew() {
    error = '';
    if (npw.length < 8) return fail(t('err.short'));
    if (npw !== npw2) return fail(t('err.mismatch'));
    busy = true;
    try {
      const r = await api.recoverFinish(words, npw, npw2);
      words = '';
      npw = '';
      npw2 = '';
      newSecret = r.newSecretKey;
      step = 'done';
    } catch (e) {
      fail(errorText(failOf(e)));
    }
    busy = false;
  }

  function back() {
    step = 'unlock';
    error = '';
    words = '';
  }
</script>

<svelte:window onresize={() => (width = window.innerWidth)} />

{#if step === 'unlock'}
  <div class="locked glow" class:narrow={width < 640}>
    <div class="drag topbar"></div>
    {#if fakeChrome}<div class="lights" aria-hidden="true"><i></i><i></i><i></i></div>{/if}
    <div class="stage">
      <div class="mark"><Logo size={88} halo /></div>
      <h1 class="title">{t('unlock.title')}</h1>
      <form class="field" class:shake class:invalid={!!error} onsubmit={(e) => (e.preventDefault(), unlock())}>
        <input
          bind:this={input}
          type="password"
          bind:value={pw}
          placeholder={t('common.passwordPlaceholder')}
          aria-label={t('common.passwordPlaceholder')}
          autocomplete="off"
          autocapitalize="off"
          spellcheck="false"
        />
        {#if pw || !canBio}
          <button class="go" disabled={!pw || busy} aria-label={t('unlock.button')} title={t('unlock.button')}><Icon name="arrowRight" size={18} stroke={2} /></button>
        {:else}
          <button type="button" class="go bio" disabled={busy} onclick={touchId} aria-label={t('unlock.touchId')} title={t('unlock.touchId')}><Icon name="fingerprint" size={22} stroke={1.8} /></button>
        {/if}
      </form>
      <div class="under">
        {#if error}<p class="error-text">{error}</p>
        {:else if bioError}<p class="error-text">{bioError}</p>
        {:else if bio?.enabled && bio.due}<p class="hint">{t('unlock.due', { n: bio.verifyDays })}</p>{/if}
      </div>
    </div>
    <button class="btn link forgot" onclick={() => ((step = 'recover'), (error = ''))}>{t('unlock.forgot')}</button>
  </div>
{:else}
<Shell width={420}>
  {#if step === 'recover'}
    <button class="btn quiet backbtn" onclick={back}><Icon name="chevronLeft" />{t('common.back')}</button>
    <div class="head left">
      <h1>{mode === 'pieces' ? t('forgot.piecesTitle') : t('forgot.title')}</h1>
    </div>
    <div class="card form" class:shake>
      <RecoveryInput bind:value={words} bind:mode allowPieces invalid={!!error} />
      {#if error}<p class="error-text">{error}</p>{/if}
      <button class="btn primary lg block" disabled={!words.trim() || busy} onclick={checkWords}>{busy ? t('common.working') : t('common.next')}</button>
    </div>
    <button class="btn link center danger-link" onclick={() => (resetting = true)}>{t('forgot.noKey')}</button>
  {:else if step === 'newpw'}
    <div class="head left">
      <h1>{t('forgot.newTitle')}</h1>
      <p class="muted">{t('forgot.newBody')}</p>
    </div>
    <form class="card form" class:shake onsubmit={(e) => (e.preventDefault(), setNew())}>
      <div>
        <label class="label" for="np1">{t('common.newPassword')}</label>
        <PasswordInput id="np1" bind:value={npw} autofocus />
        <p class="hint">{t('common.rule8')}</p>
      </div>
      <div>
        <label class="label" for="np2">{t('common.confirmPassword')}</label>
        <PasswordInput id="np2" bind:value={npw2} onenter={setNew} />
      </div>
      {#if error}<p class="error-text">{error}</p>{/if}
      <button class="btn primary lg block" disabled={busy || !npw || !npw2}>{busy ? t('common.working') : t('common.done')}</button>
    </form>
  {:else}
    <div class="head">
      <Logo size={56} />
      <h1>{t('forgot.doneTitle')}</h1>
    </div>
    {#if newSecret}
      <div class="card sk">
        <p>{t('forgot.newSecretKey')}</p>
        <div class="skrow"><span class="mono selectable">{newSecret}</span><button class="btn quiet icon" onclick={() => copyValue(newSecret!, true, 'secret')} aria-label={t('common.copy')}><Icon name={app.copied === 'secret' ? 'check' : 'copy'} /></button></div>
      </div>
    {/if}
    <button class="btn primary lg block" onclick={refreshAll}>{t('common.done')}</button>
  {/if}
</Shell>
{/if}

{#if resetting}
  <ResetSheet onclose={() => (resetting = false)} />
{/if}

<style>
  .locked {
    position: relative;
    height: 100%;
    display: grid;
    overflow: hidden;
  }
  .topbar {
    position: absolute;
    inset: 0 0 auto 0;
    height: var(--h-titlebar);
  }
  .lights {
    position: absolute;
    top: 16px;
    left: 14px;
    display: flex;
    gap: 8px;
  }
  .lights i {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #ff5f57;
    box-shadow: inset 0 0 0 0.5px rgba(0, 0, 0, 0.15);
  }
  .lights i:nth-child(2) {
    background: #febc2e;
  }
  .lights i:nth-child(3) {
    background: #28c840;
  }
  .stage {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 0 var(--sp-6) var(--sp-12);
    animation: stage-in 520ms var(--ease-out);
  }
  @keyframes stage-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
  .mark {
    filter: drop-shadow(0 18px 30px rgba(0, 0, 0, 0.22));
  }
  .title {
    margin: var(--sp-5) 0 var(--sp-6);
    font-family: var(--font-display);
    font-size: var(--text-2xl);
    font-weight: var(--w-bold);
    letter-spacing: var(--tracking-display);
    line-height: var(--lh-tight);
  }
  .field {
    width: min(360px, 100%);
    height: 52px;
    display: flex;
    align-items: center;
    padding: 0 6px 0 18px;
    border-radius: 16px;
    background: color-mix(in srgb, var(--bg-panel) 78%, transparent);
    backdrop-filter: blur(20px) saturate(1.3);
    -webkit-backdrop-filter: blur(20px) saturate(1.3);
    box-shadow:
      inset 0 0 0 1px var(--border-strong),
      0 12px 32px -16px rgba(0, 0, 0, 0.35);
    transition: box-shadow var(--dur) var(--ease);
  }
  .field:focus-within {
    box-shadow:
      inset 0 0 0 1px var(--focus-line),
      var(--focus-ring),
      0 12px 32px -16px rgba(0, 0, 0, 0.35);
  }
  .field.invalid {
    box-shadow: inset 0 0 0 1px var(--danger);
  }
  .field input {
    flex: 1;
    min-width: 0;
    height: 100%;
    border: 0;
    outline: 0;
    background: transparent;
    font-size: var(--text-lg);
    color: var(--fg);
  }
  .field input::placeholder {
    color: var(--fg-3);
  }
  .go {
    flex: none;
    width: 40px;
    height: 40px;
    display: grid;
    place-items: center;
    padding: 0;
    border: 0;
    border-radius: 12px;
    background: var(--primary);
    color: var(--primary-fg);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.12),
      0 1px 2px rgba(0, 0, 0, 0.16);
    transition:
      filter var(--dur-fast) var(--ease),
      opacity var(--dur-fast) var(--ease),
      transform var(--dur-fast) var(--ease);
  }
  .go:hover {
    filter: brightness(1.06);
  }
  .go:active {
    transform: scale(0.95);
  }
  .go:disabled {
    background: transparent;
    box-shadow: none;
    color: var(--fg-3);
  }
  .go.bio {
    background: transparent;
    box-shadow: none;
    color: var(--fg-2);
  }
  .go.bio:hover {
    background: var(--bg-hover);
    color: var(--fg);
    filter: none;
  }
  .under {
    min-height: 20px;
    margin-top: var(--sp-3);
    text-align: center;
  }
  .under p {
    margin: 0;
  }
  .forgot {
    position: absolute;
    left: 50%;
    bottom: var(--sp-6);
    transform: translateX(-50%);
    color: var(--fg-3);
    font-size: var(--text-sm);
    font-weight: var(--w-regular);
  }
  .forgot:hover {
    color: var(--fg-2);
  }
  .head {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: var(--sp-1);
  }
  .head.left {
    align-items: flex-start;
    text-align: left;
  }
  h1 {
    margin-top: var(--sp-3);
    font-size: var(--text-xl);
    font-weight: var(--w-semibold);
    letter-spacing: var(--tracking-tight);
    line-height: var(--lh-tight);
  }
  .head.left h1 {
    margin-top: 0;
  }
  .head p {
    font-size: var(--text-md);
    text-wrap: pretty;
    word-break: keep-all;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    padding: var(--sp-5);
  }
  .center {
    align-self: center;
  }
  .danger-link {
    color: var(--fg-3);
  }
  .backbtn {
    align-self: flex-start;
    margin-left: calc(-1 * var(--sp-2));
  }
  .sk {
    padding: var(--sp-4);
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
    color: var(--fg-2);
  }
  .skrow {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
    color: var(--fg);
  }
</style>
