<script lang="ts">
  import { onMount } from 'svelte';
  import { api, inTauri } from './lib/api';
  import { lang } from './lib/i18n';
  import { app, refreshAll, refreshItems, syncPeersQuietly, toastError, wireEvents } from './lib/state.svelte';
  import Setup from './views/Setup.svelte';
  import Unlock from './views/Unlock.svelte';
  import Main from './views/Main.svelte';
  import Quick from './views/Quick.svelte';
  import Buddy from './views/Buddy.svelte';
  import Pointer from './views/Pointer.svelte';
  import Ghost from './views/Ghost.svelte';
  import Prompts from './views/Prompts.svelte';
  import Toast from './components/Toast.svelte';
  import Logo from './components/Logo.svelte';
  import WindowBar from './components/WindowBar.svelte';
  import { ownFrame } from './lib/platform';
  import { allowNativeMenu } from './lib/context';

  const view = new URLSearchParams(location.search).get('view');
  let setupActive = $state(false);

  onMount(() => {
    (async () => {
      try {
        await wireEvents();
        app.status = await api.hello(lang);
        setupActive = !app.status.exists;
        await refreshItems();
      } catch (e) {
        toastError(e);
      }
      app.booting = false;
      if (!inTauri) {
        const scene = new URLSearchParams(location.search).get('scene');
        if (scene) (await import('./lib/scenes')).play(scene);
      }
    })();
    const focus = () => {
      if (app.booting) return;
      refreshAll();
      syncPeersQuietly();
    };
    window.addEventListener('focus', focus);
    return () => window.removeEventListener('focus', focus);
  });

  $effect(() => {
    if (app.status && !app.status.exists) setupActive = true;
  });
</script>

<svelte:window oncontextmenu={(e) => !allowNativeMenu(e.target) && e.preventDefault()} />

{#if view === 'buddy'}
  <Buddy />
{:else if view === 'pointer'}
  <Pointer />
{:else if view === 'ghost'}
  <Ghost />
{:else if view === 'quick'}
  <Quick />
{:else if app.booting || !app.status}
  <div class="boot drag"><Logo size={56} animate /></div>
{:else if setupActive}
  <Setup onfinish={() => (setupActive = false)} />
{:else if app.status.locked}
  <Unlock />
{:else}
  <Main />
{/if}

{#if view !== 'quick' && view !== 'buddy' && view !== 'pointer' && view !== 'ghost'}
  <Prompts />
  {#if ownFrame}<WindowBar />{/if}
{/if}
{#if view !== 'buddy' && view !== 'pointer' && view !== 'ghost'}<Toast />{/if}

<style>
  .boot {
    height: 100%;
    display: grid;
    place-items: center;
    background: var(--bg-sidebar);
  }
</style>
