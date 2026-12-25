var cacheName = 'budgy-v0.1.25';
var filesToCache = [
  './',
  './index.html',
  './budgy.js',
  './budgy_bg.wasm',
  './style.css',
  './script.js'
];

/* Start the service worker and cache all of the app's content */
self.addEventListener('install', function (e) {
  self.skipWaiting(); // take over without waiting for old tabs to close
  e.waitUntil(
    caches.open(cacheName).then(function (cache) {
      // 'reload' bypasses the browser's HTTP cache so we never precache stale files
      return cache.addAll(
        filesToCache.map(function (url) {
          return new Request(url, { cache: 'reload' });
        })
      );
    })
  );
});

/* Delete old caches and take control of open pages */
self.addEventListener('activate', function (e) {
  e.waitUntil(
    caches.keys()
      .then(function (keys) {
        return Promise.all(
          keys
            .filter(function (k) { return k !== cacheName && k !== 'shared-files'; })
            .map(function (k) { return caches.delete(k); })
        );
      })
      .then(function () { return self.clients.claim(); })
  );
});

/* Serve cached content when offline, only from the current cache */
self.addEventListener('fetch', function (e) {
  const url = new URL(e.request.url)

  if (e.request.method === 'GET') {
    e.respondWith(
      caches.open(cacheName).then(function (cache) {
        return cache.match(e.request, { ignoreSearch: true }).then(function (response) {
          return response || fetch(e.request);
        });
      })
    );
  } else if (e.request.method === 'POST' && url.pathname.endsWith('/share-target')) {
    e.respondWith(
      (async () => {
        const form = await e.request.formData();
        const files = form.getAll('file');
        const cache = await caches.open('shared-files');
        for (let i = 0; i < files.length; i++) {
          await cache.put('shared-' + i, new Response(files[i], {
            headers: { 'X-Filename': files[i].name }
          }));
        }
        return Response.redirect('./index.html?shared=1', 303);
      })());
  }
});