// Zrzuty ekranu po uruchomieniu przykładu: node web/test/shots.mjs WYJSCIE_BEZ_ROZSZERZENIA
const { chromium } = await import(process.env.PLAYWRIGHT || "playwright");
const base = process.argv[2];
const b = await chromium.launch({ chromiumSandbox: false });
for (const scheme of ["light", "dark"]) {
  const p = await b.newPage({ viewport: { width: 1200, height: 800 }, colorScheme: scheme, deviceScaleFactor: 2 });
  await p.goto(process.env.URL || "http://localhost:8080/");
  await p.selectOption("#example", { index: 2 });
  await p.click("#run");
  await p.waitForFunction(() => document.querySelector("#status").textContent.startsWith("zakończono"));
  await p.screenshot({ path: `${base}-${scheme}.png` });
}
await b.close();
