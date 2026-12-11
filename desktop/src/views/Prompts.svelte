<script lang="ts">
  import Modal from '../components/Modal.svelte';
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
      <Modal title={t('ask.agentTitle', { agent: p.agent })} onclose={() => answer(false)} width={400}>
        <div class="item">
          <ItemIcon type="login" title={p.title} sites={app.items.find((x) => x.id === p.item)?.sites ?? []} size={32} />
          <div class="text">
            <b>{p.title}</b>
            {#if p.why}<span>{p.why}</span>{/if}
          </div>
        </div>
        <p>{t('ask.agentBody', { agent: p.agent, title: p.title })}</p>
        {#snippet footer()}
          <span class="timer">{t('ask.expires', { n: left })}</span>
          <button class="btn" onclick={() => answer(false)}>{t('common.deny')}</button>
          <button class="btn primary" onclick={() => answer(true)}>{t('common.allow')}</button>
        {/snippet}
      </Modal>
    {:else if p.kind === 'setting-ask'}
      <Modal title={t('ask.settingTitle', { agent: p.agent })} onclose={() => answer(false)} width={400}>
        <p class="what">{p.what}</p>
        {#snippet footer()}
          <span class="timer">{t('ask.expires', { n: left })}</span>
          <button class="btn" onclick={() => answer(false)}>{t('common.deny')}</button>
          <button class="btn primary" onclick={() => answer(true)}>{t('common.allow')}</button>
        {/snippet}
      </Modal>
    {:else if p.kind === 'save-ask'}
      <Modal title={p.update ? t('ask.updateTitle') : t('ask.saveTitle')} onclose={() => answer(false)} width={400}>
        <div class="item">
          <ItemIcon type="login" title={p.title || siteHost(p.url)} sites={[p.url]} size={32} />
          <div class="text">
            <b>{p.title || siteHost(p.url)}</b>
            <span>{p.username}</span>
          </div>
        </div>
        {#snippet footer()}
          <span class="timer">{t('ask.expires', { n: left })}</span>
          <button class="btn" onclick={() => answer(false)}>{t('common.notNow')}</button>
          <button class="btn primary" onclick={() => answer(true)}>{t('common.save')}</button>
        {/snippet}
      </Modal>
    {:else if p.kind === 'passkey-ask'}
      <Modal title={p.create ? t('ask.passkeyCreate') : t('ask.passkeyUse')} onclose={() => answer(false)} width={400}>
        <div class="item">
          <ItemIcon type="login" title={p.title || p.rpId} sites={[`https://${p.rpId}`]} size={32} />
          <div class="text">
            <b>{p.title || p.rpId}</b>
            <span>{p.userName}</span>
          </div>
        </div>
        {#snippet footer()}
          <span class="timer">{t('ask.expires', { n: left })}</span>
          <button class="btn" onclick={() => answer(false)}>{t('common.cancel')}</button>
          <button class="btn primary" onclick={() => answer(true)}>{p.create ? t('common.save') : t('common.allow')}</button>
        {/snippet}
      </Modal>
    {/if}
  {/key}
{/if}

<style>
  .what {
    color: var(--fg);
    font-size: var(--text-md);
    line-height: 1.5;
  }
  .item {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
  }
  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.3;
  }
  .text b {
    font-weight: var(--w-medium);
    color: var(--fg);
  }
  .text span {
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .timer {
    flex: 1;
    align-self: center;
    font-size: var(--text-sm);
    color: var(--fg-2);
    font-variant-numeric: tabular-nums;
  }
</style>
