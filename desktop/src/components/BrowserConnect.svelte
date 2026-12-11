<script lang="ts">
  import { onMount } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import Icon from './Icon.svelte';
  import { api, type Browser } from '../lib/api';
  import { t } from '../lib/i18n';
  import { app, toastError } from '../lib/state.svelte';
  import { CHROME_STORE, FIREFOX_STORE } from '../lib/stores';
  import { guideFound, guideStart } from '../lib/buddy';

  let { onconnected, onopen, cards = false }: { onconnected?: () => void; onopen?: (b: Browser) => void; cards?: boolean } = $props();

  let browsers = $state<Browser[] | null>(null);
  let picked = $state<string | null>(null);

  const connected = $derived(!!app.browser);
  const shown = $derived.by(() => {
    if (!browsers) return null;
    if (picked) return picked;
    return browsers.find((b) => b.running)?.id ?? browsers[0]?.id ?? null;
  });

  onMount(() => {
    api
      .browsersInstalled()
      .then((list) => (browsers = list.filter((b) => b.kind === 'chromium' || b.kind === 'firefox')))
      .catch(() => (browsers = []));
    const poll = async () => {
      const was = app.browser;
      try {
        app.browser = await api.browserConnected();
      } catch {
        app.browser = false;
      }
      if (app.browser && !was) {
        onconnected?.();
        guideFound('ext', t('guide.doneExt'));
      }
    };
    poll();
    const timer = setInterval(poll, 1500);
    return () => clearInterval(timer);
  });

  async function install(b: Browser) {
    picked = b.id;
    try {
      await api.openInBrowser(b.id, b.kind === 'firefox' ? FIREFOX_STORE : CHROME_STORE);
      guideStart('ext', b);
      onopen?.(b);
    } catch (e) {
      toastError(e);
    }
  }
</script>

{#if browsers && browsers.length === 0}
  <p class="none">{t('onb.noBrowsers')}</p>
{:else if browsers && cards}
  <div class="cards">
    {#each browsers as b (b.id)}
      {@const live = connected && b.id === shown}
      <div class="cardx">
        <AppIcon name={b.name} icon={b.icon} size={48} />
        <b>{b.name}</b>
        <span class="sub">{live ? '' : picked === b.id ? t('onb.waiting') : ''}</span>
        <div class="act">
          {#if live}
            <span class="state-ok"><Icon name="check" size={14} stroke={2.2} />{t('onb.connected')}</span>
          {:else}
            <button class="btn" onclick={() => install(b)}>{t('onb.install')}</button>
          {/if}
        </div>
      </div>
    {/each}
  </div>
{:else if browsers}
  <ul class="glist">
    {#each browsers as b (b.id)}
      {@const live = connected && b.id === shown}
      <li>
        <AppIcon name={b.name} icon={b.icon} size={30} />
        <div class="grow">
          <b>{b.name}</b>
          {#if picked === b.id && !connected}<span>{t('onb.waiting')}</span>{/if}
        </div>
        {#if live}
          <span class="state-ok"><Icon name="check" size={14} stroke={2.2} />{t('onb.connected')}</span>
        {:else}
          <button class="btn" onclick={() => install(b)}>{t('onb.install')}</button>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

<style>
  .none {
    padding: var(--sp-4);
    border-radius: var(--r-xl);
    background: var(--bg-group);
    color: var(--fg-2);
    text-align: center;
  }
</style>
