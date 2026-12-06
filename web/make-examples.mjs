// Generuje web/examples.js z programów w tests/from-books/programy/ i examples/ (sekcje „Kod” i „Dane”).
// Uruchomienie: node web/make-examples.mjs
import { readFileSync, writeFileSync } from "node:fs";

const dir = "tests/from-books/programy/";
const list = [
  ["jl-106-przyklad01", "JL-106: iloczyn i iloraz (czytaj, drukuj)"],
  ["jl-110-przyklad02", "JL-110: przykład 2"],
  ["jl-143-przyklad10", "JL-143: podprogram i tabela kątów"],
  ["sb-070-silnia", "SB-70: silnia (podprogram, powtórz)"],
  ["sb-022-rownanie-kwadratowe", "SB-22: równanie kwadratowe"],
  ["wstawka", "Wstawka SAS: kod maszynowy ZAM-41", "examples/"],
];

function section(md, name) {
  const m = md.match(new RegExp("^## " + name + "\\n```[^\\n]*\\n([\\s\\S]*?)\\n```", "m"));
  return m ? m[1] : "";
}

const out = list.map(([file, title, from = dir]) => {
  const md = readFileSync(from + file + ".sako.md", "utf8");
  return { id: file, title, source: section(md, "Kod"), data: section(md, "Dane") };
});
const body = "// Wygenerowane przez web/make-examples.mjs z tests/from-books/programy/ i examples/. Nie edytuj ręcznie.\n" +
  "var SAKO_EXAMPLES = " + JSON.stringify(out, null, 1) + ";\n";
writeFileSync("web/examples.js", body);
console.log("web/examples.js:", out.length, "przykładów");
