# Fonti e ricerca RIE

## Verifica stabilizzazione — 9 dicembre 2026

Ricontrollati gli allegati ufficiali
[EA 2025, packet v1](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/5/F1%2025%20Telemetry%20Output%20Structures.txt)
e [EA 2026, packet v1](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/8/2026%20Season%20Pack%20Telemetry%20Output%20Structures%20%281%29.txt):
networkGame a offset payload 125; consenso telemetria Participants a 39/42,
stride 57/60 byte. 0 Restricted, 1 Public; nessuna disponibilità fisica dedotta.

Ricontrollate [Live API](https://launcher.swofty.net/reference/std/live.html)
e [Telemetry API](https://launcher.swofty.net/reference/std/telemetry.html).
Le durate/countdown Session non costituiscono un clock EA, in particolare TT
non è una base provata per questo uso. Il bridge locale v1 non esporta History
completa, target FLBK o key stabile del tracciato. Il lap timer già normalizzato
resta distinto dal clock necessario per verificare la ripresa. Questi limiti
sono del percorso usato, non affermazioni su futuri SDK.

Copia SDK confrontata: `packages/sdk/include/swofty_api.h` in
`.cache/swofty-reference`, SHA-256
`b8a15b0157370e6dbd0dbd7aac14c4ad4f9e7320e663ccf946627c69b8469e1a`.
Session 440, Car 208, CarDetail 160 byte, tabella Live 7; nessun aggiornamento ABI
o codice esterno incorporato, nessuna nuova dipendenza. Le licenze SDK MIT e
launcher PolyForm restano distinte. [Esiti](RIE_STABILIZATION_REPORT.md).

Consultazione: **6 dicembre 2026**, salvo la precedente ricerca conservata nei
documenti PROTOCOL e SWOFTY. Nessun codice di prodotti concorrenti è stato copiato
nel nuovo motore. I risultati sintetici non dimostrano validità in gioco.

## Protocolli e librerie impiegati

| Fonte | Versione verificata | Rilevanza e limiti |
|---|---|---|
| [EA, pagina UDP F1 25 / Season Pack](https://forums.ea.com/blog/f1-games-game-info-hub-en/ea-sports%E2%84%A2-f1%C2%AE25-2026-season-pack-udp-specification/12187347) | Pagina 11.0; allegati 2025 e 2026 | Conferma i due formati selezionabili. Non dimostra comportamento di una build locale o di una mod. |
| [Strutture EA F1 25](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/5/F1%2025%20Telemetry%20Output%20Structures.txt) | Pacchetti v1, formato 2025 | Campi e layout di Lap Data, telemetria e Motion. Gli offset erano già coperti dai test del repository. |
| [Strutture EA Season Pack](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/8/2026%20Season%20Pack%20Telemetry%20Output%20Structures%20%281%29.txt) | Pacchetti v1, formato 2026 | Cronometro, invalidità, box, coordinate e unità; nessuna equazione fisica o aderenza viene dedotta dai soli input. |
| [PDF EA Season 8](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/10/Data%20Output%20from%20F1%2025%202026%20Season%20Pack%20%28Season%208%29.pdf) | v1.2, cache e hash già documentati in PROTOCOL.md | Riferimento ereditato dalla verifica del parser; per questo ciclo riletti pagina e TXT ufficiali. |
| [Swofty Telemetry API](https://launcher.swofty.net/reference/std/telemetry.html) | Documentazione corrente: API 5, shared feed 2 | Espone dati verificati dalla memoria e dati UDP. Non è corretto trattare ogni campo come indipendente da UDP. |
| [Swofty Live API](https://launcher.swofty.net/reference/std/live.html) | Documentazione corrente: tabella Live 7; ABI bridge già verificata | Maschere `have`, distinzione vehicle ID/participant e capacità per build. Lap timer opzionale già normalizzato; clock di sessione confrontabile non esposto dal percorso usato. |
| [Swofty SDK](https://github.com/Swofty-Developments/SwoftyLauncher/blob/baacfce18bb1dcf7da01c1d89a3e9ec98acfe184/packages/sdk/include/swofty_api.h) | Commit della precedente integrazione: `baacfce18bb1dcf7da01c1d89a3e9ec98acfe184` | L'integrazione esistente e i suoi test ABI restano il punto di partenza. Nessuna nuova lettura della memoria nel RIE. |
| [Rust `sync_channel`](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html) | Documentazione stable consultata: 1.100.1; toolchain locale 1.99.1 | Canale limitato della libreria standard. Nel percorso UDP si usa `try_send`, non il metodo bloccante `send`. |
| [serde_json](https://docs.rs/serde_json/1.0.154/serde_json/) | 1.0.154, versione nel lockfile | Serializzazione tipizzata e feature `float_roundtrip`; necessità verificata dal test di uguaglianza live/replay. |

## Metodologia matematica e statistica

- [NIST, Measures of Scale](https://www.itl.nist.gov/div898/handbook/eda/section3/eda356.htm): definizioni di MAD e deviazione standard campionaria. La MAD del RIE è non scalata e conserva i millisecondi; non rappresenta una probabilità o un punteggio di guida.
- Interpolazione lineare fra campioni adiacenti: formula elementare implementata internamente e verificata contro delta sintetici noti. Nessun estrapolatore o algoritmo proprietario riutilizzato.
- Curvatura di Menger planare: `2 cross(AB,BC) / (|AB| |BC| |AC|)`, equivalente all'inverso del raggio della circonferenza per tre punti. La formula è verificata con circonferenza e punti degeneri. Il segno viene esposto nel piano XZ; non si assegna una numerazione ufficiale.
- Mediana coordinata per coordinata su più traiettorie e dispersione mediana: ricostruzione della linea percorsa, non una misura dei limiti o della mezzeria della pista. Soglie di segmentazione non calibrate su sessioni reali.

## Riferimenti funzionali

| Riferimento | Materiale effettivamente consultato | Elemento utile; limite |
|---|---|---|
| Track Titan | [Guida all'analisi](https://www.tracktitan.io/post/how-to-analyse-telemetry-for-sim-racing) | Tracce di freno/acceleratore su distanza. Nessun accesso al prodotto a pagamento o riuso di algoritmi e contenuti. |
| Garage61 | [Filtri dei giri](https://garage61.net/docs/usage/filtering), [line distance](https://garage61.net/whatsnew/202010260101) | Confrontare contesti e traiettorie. Il supporto al simulatore e i dati disponibili non equivalgono a quelli di F1 25. |
| Driver61 | [Articolo frenata](https://driver61.com/uni/threshold-braking/), non accessibile; [video individuato](https://www.youtube.com/watch?v=sZG1P5hS5u4) | Ricerca preliminare sulle tecniche; nessuna soglia tecnica estratta dal materiale non accessibile. |
| VRS | [FAQ](https://virtualracingschool.com/faq/), [funzionalità dichiarate](https://virtualracingschool.com/pricing/) | Confronto di telemetria e riferimenti. Nessun abbonamento, test autenticato o confronto prestazionale. |
| Crew Chief | [Repository storico](https://github.com/mrbelowski/CrewChiefV4); sito thecrewchief.org non accessibile | Riferimento per ingegnere deterministico e comunicazione. Non dimostra compatibilità della versione corrente con F1 25. |
| SimHub | [Sito e documentazione collegata](https://www.simhubdash.com/) | Separazione fra dati e dashboard. Nessun componente o layout importato. |

Questi materiali guidano le funzioni desiderate; non validano le diagnosi del RIE.

## Regole e voce: ricerca preliminare, implementazione rinviata

- [Indice FIA regolamenti F1](https://www.fia.com/regulation/category/2182): l'indice consultato elenca, fra le revisioni 2026, Section C Technical Issue 21 del 19 ottobre 2026. Non si presume che tutte le regole reali siano presenti nel gioco. L'implementazione iniziale non calcola strategie o modelli energetici nuovi.
- [Microsoft SpVoice, SAPI 5.3](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/ms723602(v=vs.85)): API Windows candidata per TTS locale. Disponibilità e lingua dipendono dalle voci installate; nessuna prova audio eseguita.
- [Piper, licenze](https://github.com/OHF-Voice/piper1-gpl/blob/main/docs/LICENSING.md): motore corrente GPL-3.0-or-later; modelli vocali con condizioni proprie. Nessun componente o modello installato.
- [whisper.cpp](https://github.com/ggml-org/whisper.cpp): candidato STT locale, repository MIT; nessun benchmark audio, microfono attivato o modello scaricato.

## Licenze verificate

Il crate locale resta MIT. `serde` e `serde_json` erano già dipendenze del
progetto; non sono stati aggiunti pacchetti. Il nuovo codice matematico e il
formato a record sono implementazioni interne.

Il [repository Swofty](https://raw.githubusercontent.com/Swofty-Developments/SwoftyLauncher/main/LICENSE)
riporta **PolyForm Noncommercial 1.0.0**, mentre il suo
[SDK pubblico](https://github.com/Swofty-Developments/SwoftyLauncher/blob/main/packages/sdk/LICENSE)
riporta **MIT**, verificato anche nella copia locale. Le due licenze non sono
intercambiabili. Il RIE usa la precedente integrazione delle interfacce pubbliche
senza incorporare altro codice del launcher. Crew Chief storico e whisper.cpp
riportano MIT; Piper corrente e modelli richiedono una valutazione separata prima
di qualsiasi integrazione. Nessun riuso di quei componenti è avvenuto qui.
