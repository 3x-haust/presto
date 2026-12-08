<script lang="ts">
  import { app } from '../lib/state.svelte';
  import ImportSheet from './sheets/ImportSheet.svelte';
  import ExportSheet from './sheets/ExportSheet.svelte';
  import ChangePassword from './sheets/ChangePassword.svelte';
  import NewRecovery from './sheets/NewRecovery.svelte';
  import SecretKey from './sheets/SecretKey.svelte';
  import EmergencyKit from './sheets/EmergencyKit.svelte';
  import ResetSheet from './sheets/ResetSheet.svelte';
  import ShareSheet from './sheets/ShareSheet.svelte';
  import ReceiveSheet from './sheets/ReceiveSheet.svelte';
  import BiometricOffer from './sheets/BiometricOffer.svelte';
  import AddDevice from './sheets/AddDevice.svelte';

  const close = () => (app.sheet = null);
</script>

{#if app.sheet}
  {@const s = app.sheet}
  {#if s.name === 'import'}<ImportSheet onclose={close} path={s.path} />
  {:else if s.name === 'export'}<ExportSheet onclose={close} />
  {:else if s.name === 'change-password'}<ChangePassword onclose={close} />
  {:else if s.name === 'new-recovery'}<NewRecovery onclose={close} />
  {:else if s.name === 'secret-key'}<SecretKey onclose={close} />
  {:else if s.name === 'emergency'}<EmergencyKit onclose={close} />
  {:else if s.name === 'reset'}<ResetSheet onclose={close} />
  {:else if s.name === 'share'}<ShareSheet onclose={close} id={s.id} title={s.title} />
  {:else if s.name === 'receive'}<ReceiveSheet onclose={close} path={s.path} />
  {:else if s.name === 'biometric-offer'}<BiometricOffer onclose={close} />
  {:else if s.name === 'add-device'}<AddDevice onclose={close} />
  {/if}
{/if}
