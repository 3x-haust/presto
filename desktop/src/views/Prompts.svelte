<script lang="ts">
  import Modal from '../components/Modal.svelte';
  import Icon from '../components/Icon.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import { api } from '../lib/api';
  import { t } from '../lib/i18n';
  import { siteHost } from '../lib/kinds';
  import { app } from '../lib/state.svelte';

  const p = $derived(app.prompts[0]);
  let left = $state(0);

  $effect(() => {
    if (!p) return;
    left = p.timeout;
    const timer = setInterval(() => {
      left = Math.max(0, left - 1);
      if (left === 0) {
        clearInterval(timer);
        app.prompts = app.prompts.filter((x) => x.prompt !== p.prompt);
      }
    }, 1000);
    return () => clearInterval(timer);
  });

  function answer(allow: boolean) {
    if (!p) return;
    const id = p.prompt;
    app.prompts = app.prompts.filter((x) => x.prompt !== id);
    api.promptAnswer(id, allow).catch(() => {});
  }
</script>

{#if p}
  {#key p.prompt}
    {#if p.kind === 'agent-ask'}
      <Modal title={t('ask.agentTitle', { agent: p.agent })} icon="bot" onclose={() => answer(false)} width={420}>
        <div class="item card">
          <ItemIcon type="login" title={p.title} size={36} />
          <b>{p.title}</b>
        </div>
        <p>{t('ask.agentBody', { agent: p.agent, title: p.title })}</p>
        {#if p.why}
          <div class="why"><span class="label">{t('ask.why')}</span><p>{p.why}</p></div>
        {/if}
        <p class="timer faint">{t('ask.expires', { n: left })}</p>
        {#snippet footer()}
          <button class="btn" onclick={() => answer(false)}>{t('common.deny')}</button>
          <button class="btn primary" onclick={() => answer(true)}>{t('common.allow')}</button>
        {/snippet}
      </Modal>
    {:else if p.kind === 'save-ask'}
      <Modal title={p.update ? t('ask.updateTitle') : t('ask.saveTitle')} icon={p.update ? 'refresh' : 'key'} onclose={() => answer(false)} width={400}>
        <div class="item card">
          <ItemIcon type="login" title={p.title || siteHost(p.url)} size={36} />
          <div class="text">
            <b>{p.title || siteHost(p.url)}</b>
            <span class="faint">{p.username}</span>
          </div>
        </div>
        <p>{p.update ? t('ask.updateBody', { user: p.username, site: siteHost(p.url) }) : t('ask.saveBody', { site: siteHost(p.url) })}</p>
        <p class="timer faint">{t('ask.expires', { n: left })}</p>
        {#snippet footer()}
          <button class="btn" onclick={() => answer(false)}>{t('common.notNow')}</button>
          <button class="btn primary" onclick={() => answer(true)}>{t('common.save')}</button>
        {/snippet}
      </Modal>
    {:else if p.kind === 'passkey-ask'}
      <Modal title={p.create ? t('ask.passkeyCreate') : t('ask.passkeyUse')} icon="passkey" onclose={() => answer(false)} width={400}>
        <div class="item card">
          <span class="pk"><Icon name="passkey" size={20} /></span>
          <div class="text">
            <b>{p.title || p.rpId}</b>
            <span class="faint">{p.userName}</span>
          </div>
        </div>
        <p>{p.create ? t('ask.passkeyCreateBody', { user: p.userName, site: p.rpId }) : t('ask.passkeyUseBody', { user: p.userName, site: p.rpId })}</p>
        <p class="timer faint">{t('ask.expires', { n: left })}</p>
        {#snippet footer()}
          <button class="btn" onclick={() => answer(false)}>{t('common.cancel')}</button>
          <button class="btn primary" onclick={() => answer(true)}>{p.create ? t('common.save') : t('common.allow')}</button>
        {/snippet}
      </Modal>
    {/if}
  {/key}
{/if}

<style>
  .item {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-3);
  }
  .item b {
    color: var(--fg);
  }
  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .pk {
    width: 36px;
    height: 36px;
    display: grid;
    place-items: center;
    border-radius: var(--r-md);
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .why {
    padding: var(--sp-3);
    border-radius: var(--r-md);
    background: var(--bg-sunken);
  }
  .why .label {
    margin: 0 0 2px;
  }
  .why p {
    color: var(--fg);
  }
  .timer {
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }
</style>
