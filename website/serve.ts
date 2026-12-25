// Dev server: serves the sources as they are. `bun run dev`
import { join } from "node:path";
import { existsSync, statSync } from "node:fs";

const root = import.meta.dir;
const port = Number(process.env.PORT) || 3000;
const isFile = (path: string) => existsSync(path) && statSync(path).isFile();

Bun.serve({
  port,
  async fetch(req) {
    const path = decodeURIComponent(new URL(req.url).pathname);

    // The pages that build.ts puts somewhere else than their source.
    if (path === "/") return new Response(Bun.file(join(root, "index.html")));
    if (path === "/docs" || path === "/docs/") return new Response(Bun.file(join(root, "docs.html")));
    const moved = path.match(/^\/(desktop|terminal|server)\.html$/);
    if (moved) {
      const html = await Bun.file(join(root, "redirect.html")).text();
      return new Response(html.replaceAll("PART", moved[1]), { headers: { "content-type": "text/html; charset=utf-8" } });
    }

    const file = join(root, path);
    if (file.startsWith(root + "/") && isFile(file)) return new Response(Bun.file(file));
    return new Response(Bun.file(join(root, "404.html")), { status: 404 });
  },
});

console.log(`serving http://localhost:${port}`);
