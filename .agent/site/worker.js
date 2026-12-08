// The ccvs showcase. The host names the page: ccvs.corbet.ch is the catalogue,
// <style>.ccvs.corbet.ch one style, <substyle>.<style>.ccvs.corbet.ch one substyle.
// The same pages are paths on any host: /<style>/ and /<style>/<substyle>/.
// PDFs and previews (/a/) are static assets and never reach this code.
const DOMAIN = ".ccvs.corbet.ch";
const LABEL = /^[a-z0-9-]+$/;

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const host = url.hostname;
    const hostKey = host.endsWith(DOMAIN) ? host.slice(0, -DOMAIN.length) : "";
    const parts = url.pathname.split("/").filter(Boolean);
    if (parts.length > 2 || !parts.every((p) => LABEL.test(p))) return notFound();
    if (parts.length && !url.pathname.endsWith("/")) return Response.redirect(new URL(url.pathname + "/", url), 301);
    const key = parts.length ? parts.reverse().join(".") : hostKey || "index";
    const page = await env.ASSETS.fetch(new URL(`/p/${key}.html`, url));
    return page.status === 200 ? page : notFound();
  },
};

const notFound = () => new Response("Not found", { status: 404 });
