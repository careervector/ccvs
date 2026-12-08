#!/usr/bin/env node
// Builds the public showcase site of ccvs from the repository's own outputs tree.
//
// Hosts: ccvs.corbet.ch (catalogue), <style>.ccvs.corbet.ch (one style),
// <substyle>.<style>.ccvs.corbet.ch (one substyle). The host list, the pages and
// the Worker configuration are all generated from what is on disk: a style or
// substyle with rendered PDFs gets its host, nothing is listed by hand.
//
// Usage: node .agent/site/build.mjs [--paths] [outDir]   (default: target/site)
// The links use the nested hosts; with --paths they use the paths every page also
// has on any host (/<style>/, /<style>/<substyle>/). The Worker's only route is
// ccvs.corbet.ch: the nested names reach it through the Frankfurt edge (workloads
// brh-fra-k8s/edge, the ccvs server block; DNS in infra cloud/tofu/cf-fra), because
// the zone has no room for one Worker custom domain per name.
// Deploy: cd target/site && wrangler deploy

import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const DOMAIN = "ccvs.corbet.ch";
const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, "../..");
const outputs = join(repo, "outputs", "cvl");
const args = process.argv.slice(2);
const HOSTS = !args.includes("--paths");
const out = resolve(args.find((a) => !a.startsWith("--")) ?? join(repo, "target", "site"));
const dist = join(out, "dist");

const LOCALES = [["en", "English"], ["de", "German"]];
const DOCUMENTS = { cv: "CV", cl: "Cover letter" };

const dirs = (path) => (existsSync(path) ? readdirSync(path, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name) : []);
const files = (path, ext) => (existsSync(path) ? readdirSync(path).filter((f) => f.endsWith(ext)).sort() : []);
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const title = (id) => id.split("-").map((w) => w[0].toUpperCase() + w.slice(1)).join(" ");

// The order a style declares its substyles in (style.toml `substyles`).
function declaredOrder(styleDir) {
  const toml = existsSync(join(styleDir, "style.toml")) ? readFileSync(join(styleDir, "style.toml"), "utf8") : "";
  const m = toml.match(/^substyles\s*=\s*\[([^\]]*)\]/m);
  return m ? [...m[1].matchAll(/"([^"]+)"/g)].map((x) => x[1]) : [];
}

// styles: style -> { substyles: substyle -> [{ doc, locale, pdfs: [{ file, pages: [png] }] }] }
const styles = new Map();
for (const doc of dirs(outputs).filter((d) => d in DOCUMENTS)) {
  for (const style of dirs(join(outputs, doc))) {
    const styleDir = join(outputs, doc, style);
    const order = declaredOrder(styleDir);
    for (const sub of dirs(styleDir)) {
      for (const [locale] of LOCALES) {
        const leaf = join(styleDir, sub, locale, "ch");
        const pdfs = files(join(leaf, "pdf"), ".pdf").map((file) => {
          const stem = file.replace(/\.pdf$/, "");
          const pages = files(join(leaf, "preview"), ".png").filter((p) => p.startsWith(stem + "-"))
            .sort((a, b) => parseInt(a.slice(stem.length + 1)) - parseInt(b.slice(stem.length + 1)));
          return { file, pages };
        });
        if (!pdfs.length) continue;
        const asset = `/a/${doc}/${style}/${sub}/${locale}`;
        mkdirSync(join(dist, asset), { recursive: true });
        for (const { file, pages } of pdfs) {
          cpSync(join(leaf, "pdf", file), join(dist, asset, file));
          for (const p of pages) cpSync(join(leaf, "preview", p), join(dist, asset, p));
        }
        if (!styles.has(style)) styles.set(style, { order: [], substyles: new Map() });
        const s = styles.get(style);
        for (const o of order) if (!s.order.includes(o)) s.order.push(o);
        if (!s.substyles.has(sub)) s.substyles.set(sub, []);
        s.substyles.get(sub).push({ doc, locale, asset, pdfs });
      }
    }
  }
}

const sortedSubs = (s) => [...s.substyles.keys()].sort((a, b) => {
  const ia = s.order.indexOf(a), ib = s.order.indexOf(b);
  return (ia < 0 ? 1e9 : ia) - (ib < 0 ? 1e9 : ib) || a.localeCompare(b);
});
const url = (...labels) => HOSTS ? `https://${[...labels, DOMAIN].join(".")}/` : `/${[...labels].reverse().map((l) => l + "/").join("")}`;
const firstPreview = (entries) => {
  const e = entries.find((x) => x.locale === "en") ?? entries[0];
  const pdf = e.pdfs[0];
  return pdf.pages.length ? `${e.asset}/${pdf.pages[0]}` : null;
};

const css = `*{box-sizing:border-box}body{margin:0;font:16px/1.5 system-ui,sans-serif;color:#1d1d1f;background:#f5f5f7}
header{padding:32px 24px 8px;max-width:1200px;margin:auto}main{padding:0 24px 48px;max-width:1200px;margin:auto}
h1{margin:0 0 4px;font-size:28px}h2{margin:32px 0 12px;font-size:20px}h3{margin:20px 0 8px;font-size:16px;color:#555}
a{color:#3768b0;text-decoration:none}a:hover{text-decoration:underline}.crumbs{font-size:14px;color:#666}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(220px,1fr));gap:20px}
.card{background:#fff;border-radius:10px;padding:12px;box-shadow:0 1px 3px #0001;display:block;color:inherit}
.card img{width:100%;border:1px solid #ddd;border-radius:4px;display:block}.card b{display:block;margin-top:8px}
.pages{display:flex;flex-wrap:wrap;gap:16px}.pages img{width:min(420px,100%);border:1px solid #ccc;background:#fff;box-shadow:0 1px 4px #0002}
.pdf{display:inline-block;margin:4px 0 10px;font-weight:600}footer{color:#888;font-size:13px;padding:24px;text-align:center}`;

const page = (heading, crumbs, body) => `<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>${esc(heading)}</title><style>${css}</style></head>
<body><header><div class="crumbs">${crumbs}</div><h1>${esc(heading)}</h1></header><main>${body}</main>
<footer>The CareerVector style library <a href="https://crates.io/crates/ccvs">ccvs</a>, shown with real content.</footer></body></html>`;

const pages = new Map(); // host labels key ("" | style | sub.style) -> html

// Catalogue
pages.set("", page("ccvs: CareerVector styles", "", [...styles.keys()].sort().map((style) => {
  const s = styles.get(style);
  const cards = sortedSubs(s).map((sub) => {
    const img = firstPreview(s.substyles.get(sub));
    return `<a class="card" href="${url(sub, style)}">${img ? `<img loading="lazy" src="${img}" alt="">` : ""}<b>${esc(title(sub))}</b></a>`;
  }).join("");
  return `<h2><a href="${url(style)}">${esc(title(style))}</a></h2><div class="grid">${cards}</div>`;
}).join("")));

for (const [style, s] of styles) {
  const crumbStyle = `<a href="${url()}">ccvs</a> / <a href="${url(style)}">${esc(style)}</a>`;
  pages.set(style, page(`${title(style)}`, `<a href="${url()}">ccvs</a>`,
    `<div class="grid">${sortedSubs(s).map((sub) => {
      const img = firstPreview(s.substyles.get(sub));
      return `<a class="card" href="${url(sub, style)}">${img ? `<img loading="lazy" src="${img}" alt="">` : ""}<b>${esc(title(sub))}</b></a>`;
    }).join("")}</div>`));

  for (const sub of sortedSubs(s)) {
    const entries = s.substyles.get(sub);
    const body = Object.keys(DOCUMENTS).flatMap((doc) => {
      const forDoc = entries.filter((e) => e.doc === doc);
      if (!forDoc.length) return [];
      const blocks = LOCALES.flatMap(([locale, name]) => forDoc.filter((e) => e.locale === locale).map((e) =>
        `<h3>${name}</h3>` + e.pdfs.map((p) =>
          `<a class="pdf" href="${e.asset}/${p.file}">${esc(p.file)} (PDF, ${p.pages.length} page${p.pages.length === 1 ? "" : "s"})</a>` +
          `<div class="pages">${p.pages.map((png) => `<a href="${e.asset}/${p.file}"><img loading="lazy" src="${e.asset}/${png}" alt=""></a>`).join("")}</div>`).join("")));
      return [`<h2>${DOCUMENTS[doc]}</h2>${blocks.join("")}`];
    }).join("");
    pages.set(`${sub}.${style}`, page(`${title(style)}: ${title(sub)}`, crumbStyle, body));
  }
}

rmSync(join(out, "wrangler.toml"), { force: true });
mkdirSync(join(dist, "p"), { recursive: true });
const pageFile = (key) => `/p/${key || "index"}.html`;
for (const [key, html] of pages) writeFileSync(join(dist, pageFile(key)), html);
cpSync(join(here, "worker.js"), join(out, "worker.js"));

const hosts = [DOMAIN];
writeFileSync(join(out, "wrangler.toml"), `# Generated by .agent/site/build.mjs; do not edit.
name = "ccvs"
main = "worker.js"
compatibility_date = "2026-10-01"
workers_dev = false
routes = [
${hosts.map((h) => `  { pattern = "${h}", custom_domain = true },`).join("\n")}
]

[assets]
directory = "./dist"
binding = "ASSETS"
html_handling = "none"
# Only pages need the Worker; PDFs and previews (/a/) are served as plain assets.
run_worker_first = ["/*", "!/a/*"]

`);
console.log(`site: ${pages.size} pages -> ${out}`);
