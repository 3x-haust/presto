# Presto web

The Presto pages at https://axolotl.zip/presto. They are not a site of their own: the [axolotl](https://github.com/3x-haust/axolotl) site pulls this folder at build time and mounts it at `mount`.

## Contract

- `project.json`: name, mount path, colours, icons, the card on the company page, footer links, and every page's title, description and share image (ko, en).
- `src/index.tsx`: exports `routes`, a map from the path under the mount (`""` for the first page) to a React component.
- `public/`: files served at `/projects/presto/` (icons, share images, card shots).
- Code imports shared pieces only from `@axolotl/kit` (`Link`, `useRoute`, `usePrefs`, fonts, motion presets, `cssVars`). React, styled-components and motion come from the axolotl site.
- Presto's own design tokens are in `src/design.ts`.

## Working on it

Keep `presto` and `axolotl` side by side (`~/Personal/presto`, `~/Personal/axolotl`). `npm run dev` in axolotl links this folder, so edits here show up live at http://localhost:4180/presto.

- `node site/media.mjs`: re-shoot the app screenshots into `src/assets/`.
- `node site/scripts/share-images.mjs`: redraw `public/og/*.png` and the PNG icons.

A push to `main` that touches `site/` runs `.github/workflows/site.yml`. It writes this commit into axolotl's `projects.json`, and that commit deploys axolotl.zip. Each deploy uses an exact Presto commit.
