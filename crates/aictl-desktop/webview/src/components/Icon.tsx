import type { Component } from "solid-js";

// 16px monochrome line icons, 1.5px stroke, drawn in currentColor: the
// set shared with nodio and kayet, plus the ones only aictl needs. Each
// entry is the inner markup of a 16×16 viewBox. Dots have no stroke.
const icons = {
  about: `<circle cx="8" cy="8" r="5.75"/><path d="M8 7.25v3.5M8 5.1v.05"/>`,
  agent: `<path d="M8 1.9 9.45 6.55 14.1 8 9.45 9.45 8 14.1 6.55 9.45 1.9 8l4.65-1.45z"/>`,
  arrowUp: `<path d="M8 13V3.25M4 7.25l4-4 4 4"/>`,
  autoAccept: `<path d="m1.75 8.5 3 3 6-6.75M8.25 11.5l6-6.75"/>`,
  brain: `<path d="M2.25 4c0-1.1 2.57-2 5.75-2s5.75.9 5.75 2-2.57 2-5.75 2-5.75-.9-5.75-2z"/><path d="M2.25 4v8c0 1.1 2.57 2 5.75 2s5.75-.9 5.75-2V4M2.25 8c0 1.1 2.57 2 5.75 2s5.75-.9 5.75-2"/>`,
  chart: `<path d="M3.25 13.25V9M8 13.25V2.75M12.75 13.25V6"/>`,
  check: `<path d="M3.25 8.5 6.5 11.5l6.25-7"/>`,
  chevron: `<path d="M6.25 4 10.25 8l-4 4"/>`,
  close: `<path d="M4 4l8 8M12 4l-8 8"/>`,
  code: `<path d="M5 4.5 1.75 8 5 11.5M11 4.5 14.25 8 11 11.5M9.25 3 6.75 13"/>`,
  copy: `<rect x="5.25" y="5.25" width="8.5" height="8.5" rx="1.5"/><path d="M10.75 5.25v-1.5a1.5 1.5 0 0 0-1.5-1.5h-5.5a1.5 1.5 0 0 0-1.5 1.5v5.5a1.5 1.5 0 0 0 1.5 1.5h1.5"/>`,
  file: `<path d="M9.25 1.75H4.5A1.5 1.5 0 0 0 3 3.25v9.5a1.5 1.5 0 0 0 1.5 1.5h7a1.5 1.5 0 0 0 1.5-1.5V5.5z"/><path d="M9.25 1.75V5.5H13"/>`,
  files: `<rect x="1.75" y="2.75" width="12.5" height="10.5" rx="2"/><path d="M9.75 2.75v10.5"/>`,
  folder: `<path d="M1.75 4.5a1.5 1.5 0 0 1 1.5-1.5h2.6l1.5 1.6h5.4a1.5 1.5 0 0 1 1.5 1.5v5.9a1.5 1.5 0 0 1-1.5 1.5h-9.5a1.5 1.5 0 0 1-1.5-1.5z"/>`,
  globe: `<circle cx="8" cy="8" r="5.75"/><path d="M2.25 8h11.5M8 2.25c1.6 1.6 2.4 3.5 2.4 5.75S9.6 12.15 8 13.75C6.4 12.15 5.6 10.25 5.6 8S6.4 3.85 8 2.25z"/>`,
  image: `<rect x="1.75" y="2.75" width="12.5" height="10.5" rx="1.5"/><circle cx="5.5" cy="6.25" r="1.1"/><path d="m2 12 3.75-3.5 2.5 2.25 2-1.75L14 12"/>`,
  layers: `<path d="M8 2 14.25 5.25 8 8.5 1.75 5.25zM1.75 8 8 11.25 14.25 8M1.75 10.75 8 14l6.25-3.25"/>`,
  incognito: `<path d="M1.75 7.5h12.5M4 7.25l.9-3.6a1 1 0 0 1 1.3-.7l1.8.55 1.8-.55a1 1 0 0 1 1.3.7l.9 3.6"/><circle cx="4.75" cy="11" r="1.85"/><circle cx="11.25" cy="11" r="1.85"/><path d="M6.6 10.8q1.4-.7 2.8 0"/>`,
  lock: `<rect x="3" y="7" width="10" height="6.75" rx="1.5"/><path d="M5.25 7V4.75a2.75 2.75 0 0 1 5.5 0V7"/>`,
  mcp: `<circle cx="8" cy="3.5" r="1.6"/><circle cx="3.5" cy="12" r="1.6"/><circle cx="12.5" cy="12" r="1.6"/><path d="M7.25 4.95 4.25 10.6M8.75 4.95l3 5.65M5.1 12h5.8"/>`,
  mic: `<rect x="5.75" y="1.75" width="4.5" height="8" rx="2.25"/><path d="M3.25 7.75a4.75 4.75 0 0 0 9.5 0M8 12.5v1.75"/>`,
  newFile: `<path d="M9 2.25H4.25a1.5 1.5 0 0 0-1.5 1.5v8.5a1.5 1.5 0 0 0 1.5 1.5h7.5a1.5 1.5 0 0 0 1.5-1.5V7"/><path d="M11.75 1.75v4.5M9.5 4h4.5"/>`,
  newFolder: `<path d="M7.25 13.75h-4a1.5 1.5 0 0 1-1.5-1.5v-7.75a1.5 1.5 0 0 1 1.5-1.5h2.6l1.5 1.6h5.4a1.5 1.5 0 0 1 1.5 1.5v2"/><path d="M11.75 9.25v4.5M9.5 11.5h4.5"/>`,
  pencil: `<path d="M10.5 2.75 13.25 5.5 6 12.75H3.25V10z"/><path d="M8.75 4.5 11.5 7.25"/>`,
  pin: `<path d="M8 14.25S3.25 10.4 3.25 6.5a4.75 4.75 0 0 1 9.5 0c0 3.9-4.75 7.75-4.75 7.75z"/><circle cx="8" cy="6.5" r="1.6"/>`,
  plug: `<path d="M5.75 1.75v3M10.25 1.75v3M3.75 4.75h8.5v2.5a4.25 4.25 0 0 1-8.5 0zM8 11.5v2.75"/>`,
  plus: `<path d="M8 3.25v9.5M3.25 8h9.5"/>`,
  pulse: `<path d="M1.75 8.25H4.5l2-5 3 9.5 2-4.5h2.75"/>`,
  revert: `<path d="M5.75 3 2.5 6.25 5.75 9.5"/><path d="M2.75 6.25H10a3.5 3.5 0 0 1 0 7H7.75"/>`,
  save: `<path d="M2.25 3.75a1.5 1.5 0 0 1 1.5-1.5h7.1l2.9 2.9v7.1a1.5 1.5 0 0 1-1.5 1.5h-8.5a1.5 1.5 0 0 1-1.5-1.5z"/><path d="M5 2.5v3h5v-3M4.75 13.5V9h6.5v4.5"/>`,
  settings: `<path d="M1.75 4.5h7M12.5 4.5h1.75M1.75 11.5h1.75M7 11.5h7.25"/><circle cx="10.75" cy="4.5" r="1.75"/><circle cx="5.25" cy="11.5" r="1.75"/>`,
  shield: `<path d="M8 1.75 13 3.5v4c0 3.2-2 5.5-5 6.75C5 13 3 10.7 3 7.5v-4z"/><path d="m5.75 7.9 1.6 1.6 2.9-3.1"/>`,
  shieldAlert: `<path d="M8 1.75 13 3.5v4c0 3.2-2 5.5-5 6.75C5 13 3 10.7 3 7.5v-4z"/><path d="M8 5.25v3M8 10.5v.05"/>`,
  sidebar: `<rect x="1.75" y="2.75" width="12.5" height="10.5" rx="2"/><path d="M6.25 2.75v10.5"/>`,
  skill: `<path d="M8 4.25C6.6 3.1 4.6 2.75 1.75 2.75v9.5c2.85 0 4.85.35 6.25 1.5 1.4-1.15 3.4-1.5 6.25-1.5v-9.5c-2.85 0-4.85.35-6.25 1.5zM8 4.25v9.5"/>`,
  stop: `<rect x="4" y="4" width="8" height="8" rx="1.75" fill="currentColor" stroke="none"/>`,
  tools: `<path d="M13.6 4.6 11.4 6.8 9.2 4.6l2.2-2.2a3.6 3.6 0 0 0-4.7 4.7L2.5 11.3a1.55 1.55 0 0 0 2.2 2.2l4.2-4.2a3.6 3.6 0 0 0 4.7-4.7z"/>`,
  trash: `<path d="M2.75 4.25h10.5M6.25 4.25V2.75h3.5v1.5M4.25 4.25l.6 8.6a1 1 0 0 0 1 .9h4.3a1 1 0 0 0 1-.9l.6-8.6"/>`,
  unlock: `<rect x="3" y="7" width="10" height="6.75" rx="1.5"/><path d="M5.25 7V4.75A2.75 2.75 0 0 1 10.5 3.6"/>`,
  upload: `<path d="M8 10.25v-7.5M4.75 5.75 8 2.5l3.25 3.25M2.5 10.5v1.75a1.5 1.5 0 0 0 1.5 1.5h8a1.5 1.5 0 0 0 1.5-1.5V10.5"/>`,
} as const;

export type IconName = keyof typeof icons;

/** Full SVG source, for the few places that build DOM by hand. */
export const iconSvg = (name: IconName, size = 16): string =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${icons[name]}</svg>`;

const Icon: Component<{ name: IconName; size?: number }> = (props) => (
  <svg
    class="icon"
    width={props.size ?? 16}
    height={props.size ?? 16}
    viewBox="0 0 16 16"
    fill="none"
    stroke="currentColor"
    stroke-width="1.5"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    innerHTML={icons[props.name]}
  />
);

export default Icon;
