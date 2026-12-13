# Desktop UI

Import Button, Icon and Dialog from `@weedout/ui`. Import `@weedout/ui` after
Tailwind CSS 4 in the app stylesheet for tokens, focus and motion. Fonts
come from the OS. The two line icons are hand drawn. Keep product copy,
illustration and application state in the desktop app.

Button and Dialog adapt the MIT-licensed shadcn-svelte registry at
[7da90a37](https://github.com/huntabyte/shadcn-svelte/tree/7da90a37d6d55912dac175b6eac988e6830f0136/docs/src/lib/registry/ui)
(`button/button.svelte`, `dialog/dialog-content.svelte`). See
[the upstream notice](LICENSE.shadcn-svelte.md). We kept native button props
and Bits UI dialog composition, narrowed variants, composed the trigger
and title into the dialog and replaced registry styles and icons locally.
