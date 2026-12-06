// Interfejs playgroundu: edytor, przykłady, uruchamianie w Web Workerze z możliwością przerwania.
(function () {
  "use strict";
  const $ = (id) => document.getElementById(id);
  const src = $("source"), data = $("data"), out = $("output"), gutter = $("gutter");
  const msg = $("message"), status = $("status");
  const runBtn = $("run"), stopBtn = $("stop"), sel = $("example");

  let worker = null, nextId = 1, current = null;

  function updateGutter() {
    const n = src.value.split("\n").length;
    let s = "";
    for (let i = 1; i <= n; i++) s += i + "\n";
    gutter.textContent = s;
    gutter.scrollTop = src.scrollTop;
  }
  src.addEventListener("input", updateGutter);
  src.addEventListener("scroll", () => { gutter.scrollTop = src.scrollTop; });

  // Kod, nie tekst, jest źródłem wiersza błędu: zaznaczamy wiersz w edytorze.
  function gotoLine(line) {
    if (!line) return;
    const lines = src.value.split("\n");
    let start = 0;
    for (let i = 0; i < line - 1 && i < lines.length; i++) start += lines[i].length + 1;
    const end = start + (lines[line - 1] || "").length;
    src.focus();
    src.setSelectionRange(start, end);
    const lh = parseFloat(getComputedStyle(src).lineHeight);
    src.scrollTop = Math.max(0, (line - 3) * lh);
  }

  EXAMPLES_INIT();
  function EXAMPLES_INIT() {
    SAKO_EXAMPLES.forEach((e, i) => {
      const o = document.createElement("option");
      o.value = i; o.textContent = e.title;
      sel.appendChild(o);
    });
    sel.addEventListener("change", () => loadExample(+sel.value));
    loadExample(0);
  }
  function loadExample(i) {
    const e = SAKO_EXAMPLES[i];
    src.value = e.source; data.value = e.data;
    out.textContent = ""; msg.hidden = true; status.textContent = "";
    updateGutter();
  }

  function newWorker() {
    worker = new Worker("worker.js");
    worker.onmessage = (ev) => {
      const m = ev.data;
      if (!current || m.id !== current.id) return;
      finish();
      // Po błędzie modułu (np. brak pamięci) albo przekroczeniu limitu wydruku pamięć instancji
      // jest rozdęta i się nie zmniejsza: kolejne uruchomienie dostaje świeży worker.
      const recycle = m.fatal || (m.result && m.result.error && m.result.error.kind === "limit-wyjscia");
      if (m.fatal) showFatal("Błąd modułu WASM: " + m.fatal);
      else show(m.result, performance.now() - current.t0);
      current = null;
      if (recycle) { worker.terminate(); worker = null; }
    };
    worker.onerror = (ev) => {
      finish();
      showFatal("Błąd Web Workera: " + (ev.message || "nie udało się załadować sako.wasm"));
      current = null;
      if (worker) { worker.terminate(); worker = null; }
    };
  }

  function finish() { runBtn.disabled = false; stopBtn.disabled = true; }

  function showFatal(text) {
    msg.hidden = false; msg.className = "message error"; msg.textContent = text;
    status.textContent = "";
  }

  function show(r, ms) {
    out.textContent = r.output;
    if (r.console) out.textContent += "\n[konsola operatora]\n" + r.console;
    msg.hidden = true;
    if (r.ok) {
      status.textContent = "zakończono: " + r.termination + " (" + Math.round(ms) + " ms)";
    } else {
      const e = r.error;
      const phase = { translacja: "Błąd translacji", wykonanie: "Błąd wykonania", wywolanie: "Błąd wywołania" }[e.phase] || "Błąd";
      let t = phase;
      if (e.line) t += ", wiersz " + e.line;
      if (e.code) t += " [" + e.code + "]";
      t += ": " + e.message.replace(/^wiersz \d+, /, "");
      if (e.kind === "limit-krokow") t += " (zwiększ limit kroków)";
      if (e.kind === "limit-wyjscia") t += " (pokazano początek wydruku)";
      msg.hidden = false; msg.className = "message error"; msg.textContent = t;
      status.textContent = "przerwano błędem";
      if (e.phase === "translacja") gotoLine(e.line);
    }
    if (r.soft && r.soft.length) {
      const s = "Błędy miękkie: " + r.soft.map((x) => x.code + " (wiersz " + x.line + ")").join(", ");
      if (msg.hidden) { msg.hidden = false; msg.className = "message warn"; msg.textContent = s; }
      else msg.textContent += "\n" + s;
    }
  }

  runBtn.addEventListener("click", () => {
    if (!worker) newWorker();
    runBtn.disabled = true; stopBtn.disabled = false;
    out.textContent = ""; msg.hidden = true; status.textContent = "działa…";
    current = { id: nextId++, t0: performance.now() };
    worker.postMessage({
      id: current.id,
      source: src.value,
      opts: {
        data: data.value,
        keys: $("keys").value,
        maxSteps: Math.max(0, parseInt($("steps").value, 10) || 0),
        postmortem: $("postmortem").checked,
      },
    });
  });

  stopBtn.addEventListener("click", () => {
    if (!worker) return;
    worker.terminate(); worker = null; current = null;
    finish();
    status.textContent = "przerwano przez użytkownika";
  });
})();
