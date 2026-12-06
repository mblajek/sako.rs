// Test w przeglądarce: JL-106 w playgroundzie daje ten sam wydruk co CLI (web/test/jl106.expected,
// wygenerowany: sako -d jl106.dane jl106.sako). Uruchomienie przy działającym podglądzie (web/README.md):
//   node web/test/playground.mjs   (zmienne URL i PLAYWRIGHT opcjonalne)
const { chromium } = await import(process.env.PLAYWRIGHT || "playwright");
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const url = process.env.URL || "http://localhost:8080/";
const expected = readFileSync(new URL("./jl106.expected", import.meta.url), "utf8");
const browser = await chromium.launch({ chromiumSandbox: false });
const page = await browser.newPage();
const errors = [];
page.on("pageerror", (e) => errors.push(String(e)));
await page.goto(url);

const label = await page.$$eval("#example option", (o) => o.find((x) => x.textContent.startsWith("JL-106")).textContent);
await page.selectOption("#example", { label });
await page.click("#run");
await page.waitForFunction(() => document.querySelector("#status").textContent.startsWith("zakończono"), null, { timeout: 15000 });
const out = await page.textContent("#output");
assert.equal(out, expected, "wydruk z przeglądarki różni się od CLI");
console.log("OK: JL-106, wydruk identyczny z CLI (" + out.length + " znaków); status:", await page.textContent("#status"));

// Błąd translacji: wiersz w komunikacie.
await page.fill("#source", "p:sako,program,zako;\nwy:0=pdw(dx,ddx1);\nt:x.\ntranslacja\nrozdzial:0\n@@@\nkoniec:0\n");
await page.click("#run");
await page.waitForFunction(() => !document.querySelector("#message").hidden, null, { timeout: 15000 });
const m = await page.textContent("#message");
assert.match(m, /Błąd translacji, wiersz \d+/);
console.log("OK: komunikat błędu:", m);

// Przerwanie pętli nieskończonej.
await page.fill("#source", "p:sako,program,zako;\nwy:0=pdw(dx,ddx1);\nt:x.\ntranslacja\nrozdzial:0\n1)skocz do 1\nkoniec:0\n");
await page.fill("#steps", "4000000000");
await page.click("#run");
await page.waitForTimeout(500);
assert.equal(await page.isDisabled("#stop"), false);
await page.click("#stop");
assert.match(await page.textContent("#status"), /przerwano przez użytkownika/);
assert.equal(await page.isDisabled("#run"), false);
console.log("OK: przerwanie działa");

// Limit wydruku: pętla z TEKST kończy się błędem, a następne uruchomienie działa (nowy worker).
await page.fill("#steps", "50000000");
await page.fill("#source", "1) TEKST\nAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\nSKOCZ DO 1\nKONIEC\n");
await page.click("#run");
await page.waitForFunction(() => !document.querySelector("#message").hidden, null, { timeout: 30000 });
assert.match(await page.textContent("#message"), /pokazano początek wydruku/);
console.log("OK: limit wydruku:", await page.textContent("#message"));
await page.fill("#source", "DRUKUJ (3) : 7\nLINIA\nSTOP 1\nKONIEC\n");
await page.click("#run");
await page.waitForFunction(() => document.querySelector("#status").textContent.startsWith("zakończono"), null, { timeout: 15000 });
assert.equal(await page.textContent("#output"), "   7\n");
console.log("OK: po limicie kolejne uruchomienie działa");

// ZMIEN: komunikat na konsoli operatora, nie w wydruku programu.
await page.fill("#source", "CALKOWITE : T\nT = 0\nZMIEN T\nTEKST\nok\nLINIA\nSTOP 1\nKONIEC\n");
await page.click("#run");
await page.waitForFunction(() => document.querySelector("#status").textContent.startsWith("zakończono"), null, { timeout: 15000 });
const zm = await page.textContent("#output");
assert.match(zm, /^ok\n[\s\S]*\[konsola operatora\]\nZMIEN SZPULE NA 1 - 00/);
console.log("OK: ZMIEN na konsoli operatora");

// Wstawka SAS (kod maszynowy ZAM-41) z listy przykładów.
const sasLabel = await page.$$eval("#example option", (o) => o.find((x) => x.textContent.startsWith("Wstawka SAS")).textContent);
await page.selectOption("#example", { label: sasLabel });
await page.click("#run");
await page.waitForFunction(() => document.querySelector("#status").textContent.startsWith("zakończono"), null, { timeout: 15000 });
assert.equal(await page.textContent("#output"), "SUMA  30\nX+Y+3.750\n");
console.log("OK: wstawka SAS w przeglądarce");

assert.deepEqual(errors, []);
await browser.close();
