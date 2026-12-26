// Builds the site into ./dist: HTML with whitespace and comments stripped, CSS and JS minified by
// Bun's bundler, everything else copied as it is.
import { mkdir, copyFile, readFile, writeFile, rm } from "node:fs/promises";
import { dirname, join } from "node:path";

const root = import.meta.dir;
const dist = join(root, "dist");

/** Source page → path in dist. The docs are a folder, so they are served at /docs/. */
const PAGES: Record<string, string> = {
  "index.html": "index.html",
  "docs.html": "docs/index.html",
  "privacy.html": "privacy.html",
  "404.html": "404.html",
};

/** Pages the docs replaced; each is now a redirect to its part of /docs/. */
const MOVED = ["desktop", "terminal", "server"];

const COPIED: Record<string, string> = {
  // The site and the app point at these scripts on GitHub. The copies are only for released
  // versions whose --update still downloads them from here.
  "../install.sh": "install.sh",
  "../install-server.sh": "server/install.sh",
  ...Object.fromEntries(
    [
      "llms.txt",
      "robots.txt",
      "sitemap.xml",
      "site.webmanifest",
      "favicon.ico",
      "favicon.png",
      "icon.png",
      "icon-192.png",
      "icon-512.png",
      "apple-touch-icon.png",
      "og-image.png",
      "avatar.png",
    ].map((f) => [f, f]),
  ),
};

function minifyHtml(html: string): string {
  // Whitespace matters in these; the terminal previews are preformatted divs.
  const kept: string[] = [];
  return html
    .replace(/<(pre|script)\b[^>]*>[\s\S]*?<\/\1>|<div class="term">[\s\S]*?<\/div>/g, (m) => {
      kept.push(m);
      return `\x00${kept.length - 1}\x00`;
    })
    .replace(/<!--[\s\S]*?-->/g, "")
    .replace(/>\s*\n\s*</g, "><")
    .replace(/\s{2,}/g, " ")
    .trim()
    .replace(/\x00(\d+)\x00/g, (_, i) => kept[+i]);
}

async function write(path: string, content: string) {
  await mkdir(dirname(join(dist, path)), { recursive: true });
  await writeFile(join(dist, path), content);
}

await rm(dist, { recursive: true, force: true });
await mkdir(dist, { recursive: true });

// One build per file: built together, an entry point that another one imports (theme.js) leaves
// the importers empty.
for (const f of ["style.css", "docs.css", "script.js", "docs.js", "theme.js"]) {
  const bundle = await Bun.build({ entrypoints: [join(root, f)], outdir: dist, minify: true, target: "browser" });
  if (!bundle.success) {
    console.error(bundle.logs);
    process.exit(1);
  }
}

for (const [from, to] of Object.entries(PAGES)) {
  await write(to, minifyHtml(await readFile(join(root, from), "utf8")));
}

const redirect = minifyHtml(await readFile(join(root, "redirect.html"), "utf8"));
for (const part of MOVED) await write(`${part}.html`, redirect.replaceAll("PART", part));

for (const [from, to] of Object.entries(COPIED)) {
  await mkdir(dirname(join(dist, to)), { recursive: true });
  await copyFile(join(root, from), join(dist, to));
}

console.log("built -> dist/");
for (const f of [...new Bun.Glob("**/*").scanSync(dist)].sort()) {
  console.log(`  ${f.padEnd(24)} ${(Bun.file(join(dist, f)).size / 1024).toFixed(1)} KB`);
}
