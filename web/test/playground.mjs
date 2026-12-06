// Test w przeglądarce: JL-106 w playgroundzie daje ten sam wydruk co CLI (web/test/jl106.expected,
// wygenerowany: sako -d jl106.dane jl106.sako). Uruchomienie (serwer: cbox serve web 8080):
//   cbox browser node web/test/playground.mjs
import { chromium } from "/opt/shot/node_modules/playwright/index.mjs";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const url = process.env.URL || "http://web:8080/";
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

assert.deepEqual(errors, []);
await browser.close();
