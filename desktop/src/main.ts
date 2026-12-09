import { mount } from 'svelte';
import './styles/tokens.css';
import './styles/base.css';
import './styles/group.css';
import App from './App.svelte';
import { platform } from './lib/platform';

document.documentElement.dataset.os = platform;

const app = mount(App, { target: document.getElementById('app')! });

export default app;
