// Web Worker: ładuje WASM raz i wykonuje programy; przerwanie = terminate() z głównego wątku.
importScripts("sako.js");
const ready = Sako.load("sako.wasm");

self.onmessage = async (ev) => {
  const { id, source, opts } = ev.data;
  try {
    const sako = await ready;
    self.postMessage({ id, result: sako.run(source, opts) });
  } catch (e) {
    self.postMessage({ id, fatal: String(e && e.message || e) });
  }
};
