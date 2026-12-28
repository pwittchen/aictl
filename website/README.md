# aictl website

The [aictl](https://github.com/pwittchen/aictl) website, published at https://wittchen.io/p/aictl/ as a static copy.

Plain HTML, CSS and JS without frameworks. [Bun](https://bun.sh) runs the dev server and builds a
minified `dist/`.

```bash
bun install
bun run dev      # http://localhost:3000
bun run build    # writes ./dist
```

Deploy `dist/` to any static host.

## Structure

```
index.html      landing page, kept to the essentials
docs.html       all the documentation (desktop, terminal, server), served at /docs/
privacy.html    privacy policy
404.html        not-found page
redirect.html   template of the redirects from the old terminal/server/desktop.html
style.css       design tokens and shared components
docs.css        the docs layout
script.js       landing page: copy button and the preview switch
docs.js         docs: part switch, contents, filter, syntax colors, copy buttons
theme.js        system / light / dark switch
actions.js      copying and analytics goals, shared by both pages
build.ts        writes dist/, including the installers from the repo root
serve.ts        dev server
```

The design is described in [`docs/DESIGN.md`](../docs/DESIGN.md).
