// Ładowanie modułu WASM interpretera SAKO i wywołanie go przez interfejs extern "C".
// Klasyczny skrypt: działa w Web Workerze (importScripts) i na stronie.
(function (root) {
  "use strict";
  const enc = new TextEncoder();
  const dec = new TextDecoder("utf-8");

  async function load(url) {
    let instance;
    try {
      ({ instance } = await WebAssembly.instantiateStreaming(fetch(url), {}));
    } catch (e) {
      // Serwer bez typu application/wasm albo brak streamingu: zwykłe pobranie bajtów.
      const buf = await (await fetch(url)).arrayBuffer();
      ({ instance } = await WebAssembly.instantiate(buf, {}));
    }
    const x = instance.exports;

    function put(text) {
      const b = enc.encode(text);
      const ptr = x.sako_alloc(b.length);
      if (b.length) new Uint8Array(x.memory.buffer, ptr, b.length).set(b);
      return [ptr, b.length];
    }

    // opts: { data, keys ("1,5"), maxSteps (0 = domyślny), drumWords (0 = domyślny), maxOutput (bajty, 0 = 1 MB), postmortem }
    function run(source, opts) {
      opts = opts || {};
      const s = put(source), d = put(opts.data || ""), k = put(opts.keys || "");
      const flags = opts.postmortem ? 1 : 0;
      // u32 bez cichego zawijania (5000000000 → 705032704): wartości ponad 2^32−1 przycinamy.
      const u32 = (v) => Math.min(Math.max(Number(v) || 0, 0), 0xFFFFFFFF) >>> 0;
      try {
        const ptr = x.sako_run(s[0], s[1], d[0], d[1], k[0], k[1],
          u32(opts.maxSteps), u32(opts.drumWords), flags, u32(opts.maxOutput));
        const len = x.sako_result_len();
        const json = dec.decode(new Uint8Array(x.memory.buffer, ptr, len));
        x.sako_free(ptr, len);
        return JSON.parse(json);
      } finally {
        x.sako_free(s[0], s[1]); x.sako_free(d[0], d[1]); x.sako_free(k[0], k[1]);
      }
    }

    return { run };
  }

  root.Sako = { load };
})(self);
