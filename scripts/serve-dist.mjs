// Servidor estático mínimo para probar `dist/` en local (sin dependencias).
//
// Uso:  node scripts/serve-dist.mjs [puerto]
//
// No imita a GitHub Pages al 100 %, pero sirve para las pruebas e2e y para
// comprobar el service worker con `http://127.0.0.1`.
import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize, resolve } from "node:path";

const root = resolve("dist");
const port = Number(process.argv[2] ?? process.env.PORT ?? 4173);
// En GitHub Pages (project page) la app vive en /aprendizaje/.
// En local el servidor sirve desde /, así que quitamos el prefijo si viene.
const PUBLIC_PREFIX = process.env.PUBLIC_URL ?? "/aprendizaje/";

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".webmanifest": "application/manifest+json; charset=utf-8",
  ".wasm": "application/wasm",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".woff2": "font/woff2",
  ".txt": "text/plain; charset=utf-8",
  ".ico": "image/x-icon",
};

if (!existsSync(root)) {
  console.error("No existe dist/. Ejecuta `trunk build` antes de servir.");
  process.exit(1);
}

createServer((request, response) => {
  const url = new URL(request.url ?? "/", `http://${request.headers.host ?? "localhost"}`);
  let pathname = decodeURIComponent(url.pathname);
  if (pathname.startsWith(PUBLIC_PREFIX)) {
    pathname = pathname.slice(PUBLIC_PREFIX.length);
  }
  if (pathname.endsWith("/")) pathname += "index.html";

  const target = normalize(join(root, pathname));
  if (!target.startsWith(root) || !existsSync(target) || !statSync(target).isFile()) {
    response.writeHead(404, { "content-type": "text/plain; charset=utf-8" });
    response.end("404");
    return;
  }

  const ext = extname(target).toLowerCase();
  const headers = {
    "content-type": MIME[ext] ?? "application/octet-stream",
    // Sin caché en local: siempre probamos el build recién generado.
    "cache-control": "no-store",
  };
  response.writeHead(200, headers);
  createReadStream(target).pipe(response);
}).listen(port, "127.0.0.1", () => {
  console.log(`dist/ disponible en http://127.0.0.1:${port}/`);
});
