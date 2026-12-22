var cacheName = 'egui-ui-v0.1';
var filesToCache = [
  './',
  './index.html',
  './egui-ui.js',
  './egui-ui_bg.wasm',
];

/* Start the service worker and cache all of the app's content */
self.addEventListener('install', function (e) {
  e.waitUntil(
    caches.open(cacheName).then(function (cache) {
      return cache.addAll(filesToCache);
    })
  );
});

/* Serve cached content when offline */
self.addEventListener('fetch', function (e) {
  e.respondWith(
    caches.match(e.request).then(function (response) {
      return response || fetch(e.request);
    })
  );
});


self.addEventListener('message', (event) => {
  console.log('Message received in SW:', event.data);

  if (event.data && event.data.type === 'CUSTOM_EVENT') {

    if (event.data.payload && event.data.payload.reload_caches === true) {
      // TODO: remove old logic. Gonna keep it for a while.
      // caches.delete(cacheName).then(function () {
      // console.log(`Cache cleanup for "${cacheName}" is done.`);
      caches.open(cacheName).then(function (cache) {
        cache.addAll(filesToCache).then(function () {
          console.log(`Caches were recreated.`);
          if (event.source) {
            event.source.postMessage({
              type: 'EVENT_ACKNOWLEDGED',
              status: 'caches_reloaded'
            });
          }
        });
        // });
      });
    }
  }
});
