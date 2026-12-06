# sako.rs

Interpreter języka **SAKO** (System Automatycznego KOdowania) napisany w Rust. SAKO to polski język programowania wysokiego poziomu z lat 1959–1972, używany na maszynach XYZ, ZAM-2 i **ZAM-41**. Projekt odtwarza dialekt ZAM-41 tak wiernie, jak pozwalają zachowane podręczniki, łącznie z arytmetyką maszyny i formatem wydruków.

*An interpreter for SAKO, a Polish high-level programming language from 1959–1972 (XYZ, ZAM-2, ZAM-41 computers), written in Rust. Documentation is in Polish for now.*

## Stan

Wczesny etap: gotowa jest **specyfikacja języka** odtworzona ze źródeł historycznych i projekt interpretera. Implementacja dopiero się zaczyna.

- [docs/sako/](docs/sako/README.md): język SAKO. Zacznij od [przeglądu](docs/sako/01-przeglad.md).
- [docs/zam-41/](docs/zam-41/architektura.md): maszyna ZAM-41 i [lista rozkazów](docs/zam-41/rozkazy.md).
- [docs/interpreter.md](docs/interpreter.md): projekt interpretera.
- [tests/from-books/](tests/from-books/README.md): programy z podręczników z oryginalnymi wydrukami, w tym z prawdziwej maszyny ZAM-41.

## Budowanie

```bash
docker compose run --rm dev cargo test
```

## Podziękowania

Dla **[Acrimorisa](https://github.com/Acrimoris)** za zebranie i udostępnienie skanów dokumentacji SAKO, SAS i EOL (repozytoria `Everything_about_SAKO`, `Everything_about_SAS`, `Everything_about_EOL`), bez których ten projekt by nie powstał, oraz za kompilator [Simple_SAKO_Compiler](https://github.com/Acrimoris/Simple_SAKO_Compiler).

Dla autorów SAKO i podręczników z Zakładu Aparatów Matematycznych PAN i Instytutu Maszyn Matematycznych: L. Łukaszewicza, A. Mazurkiewicza, J. Szmeltera, K. Bałińskiej-Deloff, B. Jung, K. Lewandowskiego, J. Wierzbowskiego i innych.

## Licencja

Kod: [MIT](LICENSE).
