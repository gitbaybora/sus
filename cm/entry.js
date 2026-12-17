// Bundled to dist/vendor/cm.js (npm run cm). Exposes window.CM.
export * as state from '@codemirror/state';
export * as view from '@codemirror/view';
export * as commands from '@codemirror/commands';
export * as language from '@codemirror/language';
export { markdown, markdownLanguage } from '@codemirror/lang-markdown';
export { tags } from '@lezer/highlight';
export { Strikethrough } from '@lezer/markdown';
