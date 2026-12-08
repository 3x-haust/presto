<script lang="ts">
  import Shell from '../components/Shell.svelte';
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
    error = '';
    try {
      await api.unlockBiometric(t('unlock.touchIdReason'));
      await refreshAll();
    } catch (e) {
      const f = failOf(e);
      if (f.code !== 'biometric-cancelled') fail(errorText(f));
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

<Shell width={step === 'unlock' ? 360 : 440}>
  {#if step === 'unlock'}
    <div class="head">
      <div class="lockmark">
        <Logo size={64} />
        <span class="pad"><Icon name="lock" size={14} stroke={2.2} /></span>
      </div>
      <h1>{t('unlock.title')}</h1>
      <p class="muted">{t('unlock.body')}</p>
    </div>
    <form class="card form" class:shake onsubmit={(e) => (e.preventDefault(), unlock())}>
      <PasswordInput bind:value={pw} bind:el={input} placeholder={t('common.passwordPlaceholder')} autofocus={!canBio} invalid={!!error} clearOnBlur />
      {#if error}<p class="error-text">{error}</p>{/if}
      {#if bio?.enabled && bio.due}<p class="hint">{t('unlock.due', { n: bio.verifyDays })}</p>{/if}
      <button class="btn primary lg block" disabled={!pw || busy}>{busy ? t('unlock.unlocking') : t('unlock.button')}</button>
      {#if canBio}
        <button type="button" class="btn lg block" disabled={busy} onclick={touchId}><Icon name="fingerprint" size={18} />{t('unlock.touchId')}</button>
      {/if}
    </form>
    <button class="btn link center" onclick={() => ((step = 'recover'), (error = ''))}>{t('unlock.forgot')}</button>
  {:else if step === 'recover'}
    <button class="btn quiet backbtn" onclick={back}><Icon name="chevronLeft" />{t('common.back')}</button>
    <div class="head left">
      <h1>{mode === 'pieces' ? t('forgot.piecesTitle') : t('forgot.title')}</h1>
      <p class="muted">{mode === 'pieces' ? t('forgot.piecesBody') : t('forgot.body')}</p>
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
      <Logo size={56} animate />
      <h1>{t('forgot.doneTitle')}</h1>
      <p class="muted">{t('forgot.doneBody')}</p>
    </div>
    {#if newSecret}
      <div class="card sk">
        <p>{t('forgot.newSecretKey')}</p>
        <div class="skrow"><span class="mono selectable">{newSecret}</span><button class="btn quiet icon" onclick={() => copyValue(newSecret!, true)}><Icon name="copy" /></button></div>
      </div>
    {/if}
    <button class="btn primary lg block" onclick={refreshAll}>{t('common.done')}</button>
  {/if}
</Shell>

{#if resetting}
  <ResetSheet onclose={() => (resetting = false)} />
{/if}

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
    margin-top: var(--sp-2);
    font-size: var(--text-2xl);
    font-weight: var(--w-bold);
    letter-spacing: var(--tracking-tight);
    line-height: var(--lh-tight);
  }
  .lockmark {
    position: relative;
  }
  .pad {
    position: absolute;
    right: -6px;
    bottom: -6px;
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    border-radius: var(--r-full);
    background: var(--bg-elev);
    color: var(--fg-2);
    box-shadow: var(--shadow-md);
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
