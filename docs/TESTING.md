# Verifica RIE

## Verifica della correzione TT reale

Fmt, check all-targets, Clippy con `-D warnings` e build Release dei due binari
passati. Suite seriale completa: **238 test passati** (21 RIE, 55 protocollo).
Il test che scrive il mapping Swofty è stato eseguito solo dopo la chiusura del
gioco e dell'overlay; mentre il gioco era aperto, 237 test passati e uno escluso.

Le regressioni coprono timestamp ripubblicati, distanza quantizzata ripetuta,
metadati temporaneamente assenti, partenza lanciata e campioni oltre il tempo
finale ufficiale. Il parser verifica i numeri best lap inutilizzati `199` nei
formati 2025/2026 senza indebolire i controlli su conteggi e flag riservati.
Replay di 82.635 osservazioni reali: ammessi 1:17.134 e 1:16.861; tre giri parziali
o interrotti esclusi. Dettagli, limiti, benchmark e log in PROJECT_STATUS.md.

Il difetto GDI ricorrente è stato riprodotto anche in serie: la bitmap fissa
del test era più piccola dei controlli effettivi. L'helper ora ne legge le
dimensioni; asserzioni e rendering di produzione restano invariati. La suite
completa è passata dopo questa correzione del test.

## Esito del primo ciclo

Su Windows i test Win32/GDI condividono risorse del processo e desktop. In questo
ciclo `switching_settings_pages_preserves_unsaved_values` è fallito una volta in
parallelo (`Control 144 ... ffffffff`) ed è passato isolato. La suite finale è
stata verificata con `cargo test --locked -- --test-threads=1`: 231 test passati.
La causa esatta dell'intermittenza grafica non è stata stabilita; il relativo
codice di rendering non è stato modificato per aggirare il controllo.
`Build.ps1 -Test` usa la stessa esecuzione seriale per i test Win32/GDI.

## Strategia

I test sintetici devono coprire confronto spaziale con campionamenti diversi, delta di segmento, niente estrapolazione, ammissione dei giri e statistiche con outlier. Verificare anche pause, box, invalidità persistente, contatore TT invariato, flashback, cambio sorgente/circuito e perdita di campioni.

Il formato richiede round trip, versioni sconosciute, record sovradimensionati, dati non finiti, cattura troncata, limite di spazio e rifiuto della sovrascrittura. Il replay deve produrre lo stesso report degli stessi frame live.

Eseguire `cargo fmt -- --check`, `cargo check --locked --all-targets`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --locked --release --bins` e il benchmark RIE. Su Windows usare ambiente e toolchain indicati in `scripts/Build.ps1`. Non esiste un frontend web da compilare: pannello e HUD vengono compilati e testati con Rust.

Registrare i risultati effettivi in [PROJECT_STATUS.md](PROJECT_STATUS.md). Benchmark CPU sintetici non misurano gli FPS del gioco, la latenza ottica o precision/recall delle diagnosi. Prima di attivare coaching, raccogliere sessioni reali e confrontare gli eventi con annotazioni umane.
