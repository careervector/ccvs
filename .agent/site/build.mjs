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
// Deploy: cd target/site && wrangler deploy (or .agent/site/publish.sh, which renders, builds and deploys).
//
// /compare/ shows any substyles side by side, page by page, from a manifest of every rendered
// document; its state is the query string (?v=modern/blue,harvard/d-plus:cv-3&l=en), so a
// comparison is a link. Every asset URL carries a content hash, so a new render is visible on
// reload.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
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
// Content hash of a copied asset, appended to its URL so browsers never show a stale render.
const hashes = new Map();
const copy = (from, asset, name) => {
  cpSync(from, join(dist, asset, name));
  hashes.set(`${asset}/${name}`, createHash("sha256").update(readFileSync(from)).digest("hex").slice(0, 10));
};
const ref = (path) => `${path}?h=${hashes.get(path)}`;
const git = (...a) => { try { return execFileSync("git", ["-C", repo, ...a], { encoding: "utf8" }).trim(); } catch { return ""; } };
const stamp = `${git("rev-parse", "--short", "HEAD") || "unknown"}${git("status", "--porcelain", "--untracked-files=no") ? " (uncommitted changes)" : ""}, built ${new Date().toISOString().slice(0, 16).replace("T", " ")} UTC`;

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
          copy(join(leaf, "pdf", file), asset, file);
          for (const p of pages) copy(join(leaf, "preview", p), asset, p);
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
  return pdf.pages.length ? ref(`${e.asset}/${pdf.pages[0]}`) : null;
};

const css = `*{box-sizing:border-box}body{margin:0;font:16px/1.5 system-ui,sans-serif;color:#1d1d1f;background:#f5f5f7}
header{padding:32px 24px 8px;max-width:1200px;margin:auto}main{padding:0 24px 48px;max-width:1200px;margin:auto}
h1{margin:0 0 4px;font-size:28px}h2{margin:32px 0 12px;font-size:20px}h3{margin:20px 0 8px;font-size:16px;color:#555}
a{color:#3768b0;text-decoration:none}a:hover{text-decoration:underline}.crumbs{font-size:14px;color:#666}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(220px,1fr));gap:20px}
.card{background:#fff;border-radius:10px;padding:12px;box-shadow:0 1px 3px #0001;display:block;color:inherit}
.card img{width:100%;border:1px solid #ddd;border-radius:4px;display:block}.card b{display:block;margin-top:8px}
.pages{display:flex;flex-wrap:wrap;gap:16px}.pages img{width:min(420px,100%);border:1px solid #ccc;background:#fff;box-shadow:0 1px 4px #0002}
.pdf{display:inline-block;margin:4px 0 10px;font-weight:600}footer{color:#888;font-size:13px;padding:24px;text-align:center}
.top{float:right;font-size:14px;margin-top:4px}`;
const compareUrl = HOSTS ? `https://${DOMAIN}/compare/` : "/compare/";

const page = (heading, crumbs, body, compare = compareUrl) => `<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>${esc(heading)}</title><style>${css}</style></head>
<body><header><a class="top" href="${compare}">Compare styles</a><div class="crumbs">${crumbs}</div><h1>${esc(heading)}</h1></header><main>${body}</main>
<footer>The CareerVector style library <a href="https://crates.io/crates/ccvs">ccvs</a>, shown with real content. Render ${esc(stamp)}.</footer></body></html>`;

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
          `<a class="pdf" href="${ref(`${e.asset}/${p.file}`)}">${esc(p.file)} (PDF, ${p.pages.length} page${p.pages.length === 1 ? "" : "s"})</a>` +
          `<div class="pages">${p.pages.map((png) => `<a href="${ref(`${e.asset}/${p.file}`)}"><img loading="lazy" src="${ref(`${e.asset}/${png}`)}" alt=""></a>`).join("")}</div>`).join("")));
      return [`<h2>${DOCUMENTS[doc]}</h2>${blocks.join("")}`];
    }).join("");
    pages.set(`${sub}.${style}`, page(`${title(style)}: ${title(sub)}`, crumbStyle, body, `${compareUrl}?v=${style}/${sub}`));
  }
}

// Compare: every rendered document in one manifest; the page itself is static and client-side.
const isLetter = (s, sub) => s.substyles.get(sub).every((e) => e.doc === "cl");
const manifest = [...styles.keys()].sort().flatMap((style) => {
  const s = styles.get(style);
  return sortedSubs(s).map((sub) => ({
    id: `${style}/${sub}`, style: title(style), sub: title(sub) + (isLetter(s, sub) ? " (cover letter)" : ""),
    docs: s.substyles.get(sub).map((e) => ({
      doc: e.doc, locale: e.locale,
      pdfs: e.pdfs.map((p) => ({ stem: p.file.replace(/\.pdf$/, ""), pdf: ref(`${e.asset}/${p.file}`), pages: p.pages.map((png) => ref(`${e.asset}/${png}`)) })),
    })),
  }));
});
const compareCss = `body{background:#e9e9ec}header,main{max-width:none}.bar{display:flex;flex-wrap:wrap;gap:8px 16px;align-items:center;margin:8px 0 16px}
details{background:#fff;border-radius:10px;padding:8px 12px;box-shadow:0 1px 3px #0001}summary{cursor:pointer;font-weight:600}
.pick{display:grid;grid-template-columns:repeat(auto-fill,minmax(200px,1fr));gap:2px 16px;margin-top:8px}.pick b{grid-column:1/-1;margin-top:8px}
.pick label{white-space:nowrap;font-size:14px}.cols{display:grid;gap:16px;align-items:start}
.col h2{margin:0 0 8px;font-size:15px;display:flex;gap:8px;align-items:center;flex-wrap:wrap;min-height:28px}
.col h2 a.x{margin-left:auto;color:#999;font-weight:400}.col img{width:100%;display:block;background:#fff;border:1px solid #ccc;box-shadow:0 1px 4px #0002;margin-bottom:16px}
select{font:inherit}.empty{color:#666}`;
const compareScript = `const M=${JSON.stringify(manifest)};const byId=new Map(M.map(m=>[m.id,m]));
const q=new URLSearchParams(location.search);let lang=q.get("l")||"en";let sel=(q.get("v")||"").split(",").filter(Boolean).map(t=>{const[id,stem]=t.split(":");return{id,stem}}).filter(t=>byId.has(t.id));
let width=+(q.get("w")||0);
const docsOf=(m)=>m.docs.filter(d=>d.locale===lang);
function save(){const p=new URLSearchParams();if(sel.length)p.set("v",sel.map(t=>t.stem?t.id+":"+t.stem:t.id).join(","));if(lang!=="en")p.set("l",lang);if(width)p.set("w",width);history.replaceState(null,"","?"+p.toString().replace(/%2F/g,"/").replace(/%2C/g,",").replace(/%3A/g,":"))}
function render(){save();
 document.getElementById("lang").value=lang;document.getElementById("width").value=String(width);
 for(const box of document.querySelectorAll(".pick input"))box.checked=sel.some(t=>t.id===box.value);
 const cols=document.getElementById("cols");cols.innerHTML="";
 if(!sel.length){cols.innerHTML='<p class="empty">Pick two or more substyles above.</p>';return}
 cols.style.gridTemplateColumns=width?"repeat("+sel.length+","+width+"px)":"repeat("+sel.length+",minmax(260px,1fr))";
 sel.forEach((t,i)=>{const m=byId.get(t.id);const pdfs=docsOf(m).flatMap(d=>d.pdfs);const col=document.createElement("div");col.className="col";
  const p=pdfs.find(x=>x.stem===t.stem)||pdfs.find(x=>x.pages.length)||pdfs[0];
  const h=document.createElement("h2");h.innerHTML='<span>'+m.style+': '+m.sub+'</span>';
  if(pdfs.length>1){const s=document.createElement("select");for(const x of pdfs){const o=document.createElement("option");o.value=x.stem;o.textContent=x.stem+" ("+x.pages.length+" p.)";s.append(o)}s.value=p.stem;s.onchange=()=>{t.stem=s.value;render()};h.append(s)}
  if(p){const a=document.createElement("a");a.href=p.pdf;a.textContent="PDF";h.append(a)}
  const x=document.createElement("a");x.href="#";x.className="x";x.textContent="remove";x.onclick=(e)=>{e.preventDefault();sel.splice(i,1);render()};h.append(x);col.append(h);
  if(!p){col.insertAdjacentHTML("beforeend",'<p class="empty">Not rendered in this language.</p>')}else for(const png of p.pages){const a=document.createElement("a");a.href=png;a.target="_blank";const img=document.createElement("img");img.src=png;img.loading="lazy";a.append(img);col.append(a)}
  cols.append(col)})}
document.getElementById("lang").onchange=(e)=>{lang=e.target.value;render()};
document.getElementById("width").onchange=(e)=>{width=+e.target.value;render()};
for(const box of document.querySelectorAll(".pick input"))box.onchange=()=>{if(box.checked)sel.push({id:box.value});else sel=sel.filter(t=>t.id!==box.value);render()};
render();`;
const pickers = [...styles.keys()].sort().map((style) => `<b>${esc(title(style))}</b>` +
  sortedSubs(styles.get(style)).map((sub) => `<label><input type="checkbox" value="${esc(`${style}/${sub}`)}"> ${esc(title(sub))}${isLetter(styles.get(style), sub) ? " (cover letter)" : ""}</label>`).join("")).join("");
pages.set("compare", page("Compare styles", `<a href="${url()}">ccvs</a>`,
  `<style>${compareCss}</style><div class="bar"><label>Language <select id="lang">${LOCALES.map(([l, n]) => `<option value="${l}">${n}</option>`).join("")}</select></label>
<label>Column width <select id="width"><option value="0">fit to window</option><option value="360">360 px</option><option value="480">480 px</option><option value="640">640 px</option><option value="800">800 px</option></select></label>
<span class="crumbs">Click a page for the full-size image. The address bar holds the comparison; share it as a link.</span></div>
<details open><summary>Substyles</summary><div class="pick">${pickers}</div></details><div id="cols" class="cols" style="margin-top:16px"></div>
<script>${compareScript}</script>`, compareUrl));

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
