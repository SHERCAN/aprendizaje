// Genera dist/sw.js con la lista exacta de archivos del build.
//
// Uso:  node scripts/gen-sw.mjs [dist]
//
// Se ejecuta después de `trunk build`. Así el service worker precarga
// todos los recursos con sus nombres reales (que cambian si Trunk añade
// hashes) sin mantener una lista a mano. La versión de la caché se deriva
// del contenido del listado: cada build distinto invalida la caché vieja.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, posix } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const dist = process.argv[2] ? join(root, process.argv[2]) : join(root, "dist");

function walk(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const full = join(dir, entry.name);
    return entry.isDirectory() ? walk(full) : [full];
  });
}

const files = walk(dist)
  .map((full) => relative(dist, full).split("\\").join("/"))
  .filter((file) => {
    const name = file.split("/").pop() ?? "";
    return file !== "sw.js" && !file.endsWith(".map") && !name.startsWith(".");
  })
  .sort();

const hash = createHash("sha256");
for (const file of files) {
  // Se hashea el nombre y el contenido: así un cambio de CSS, de audio o de
  // cualquier asset copiado invalida la caché aunque conserve el nombre.
  hash.update(file);
  hash.update(readFileSync(join(dist, file)));
}
const version = hash.digest("hex").slice(0, 12);

const precache = ["", ...files].map((file) => (file ? `./${file}` : "./"));

const sw = `// Generado por scripts/gen-sw.mjs. No editar a mano.
const CACHE = "aprendo-a-leer-${version}";
const PRECACHE = ${JSON.stringify(precache, null, 2)};
const INDEX = "./index.html";

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches.open(CACHE).then((cache) =>
      // Tolerante a fallos: un recurso ausente no invalida toda la instalación.
      Promise.allSettled(PRECACHE.map((url) => cache.add(new Request(url, { cache: "reload" }))))
    )
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key))))
      .then(() => self.clients.claim())
  );
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;

  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;

  event.respondWith(
    caches.match(request).then((cached) => {
      if (cached) return cached;

      return fetch(request)
        .then((response) => {
          if (response && response.ok) {
            const copy = response.clone();
            caches.open(CACHE).then((cache) => cache.put(request, copy));
          }
          return response;
        })
        .catch(() => {
          if (request.mode === "navigate") {
            return caches.match(INDEX).then((page) => page || Response.error());
          }
          return Response.error();
        });
    })
  );
});

self.addEventListener("message", (event) => {
  if (event.data === "SKIP_WAITING") self.skipWaiting();
});
`;

writeFileSync(join(dist, "sw.js"), sw, "utf8");
console.log(`sw.js generado con ${files.length} recursos precargados (${version}).`);
