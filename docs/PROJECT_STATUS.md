# Stato Race Performance Intelligence

## Correzione del conteggio giri — 6 dicembre 2026

Segnalazione reale: Time Trial con zero giri ammessi, sette scartati e
`recording false`. L'istanza era avviata senza opzioni di registrazione.

Riprodotto e corretto un errore temporale nell'adapter: il tempo di acquisizione
e l'età di un canale venivano troncati separatamente ai microsecondi. Con più
pacchetti dello stesso frame, il timestamp ricostruito poteva arretrare di 1 µs,
invalidando il giro come `sample_gap`. La quantizzazione ora usa offset assoluti
condivisi. Le soglie per lacune, invalidità, box e pause restano applicate.

Il test con pubblicazioni distanziate di frazioni di microsecondo riproduce
zero giri ammessi prima della correzione e quattro dopo.

La successiva cattura reale ha identificato altri falsi scarti:

- La distanza quantizzata può restare uguale mentre avanza il cronometro:
  non è un giro invalido. Si conserva il primo tempo osservato alla distanza,
  senza creare punti duplicati o spostare il delta verso l'ultimo campione.
- La scadenza temporanea dei metadati durante una pausa non crea una nuova
  sessione né cancella i giri conclusi. Il descrittore conserva l'identità già
  osservata; i frame mantengono le assenze. Metadati auto/gomme mancanti durante
  la guida continuano a escludere il giro; cambi noti separano i contesti.
- Cronometro e distanza possono aggiornarsi su tick adiacenti al traguardo.
  Il motore attende il passaggio spaziale, riconosce la partenza lanciata con
  cronometro zero ed elimina i campioni oltre il tempo finale ufficiale prima
  di verificare la copertura. Nessuna estrapolazione.
- Tutti i 329 pacchetti Session History locali esaminati riportavano `199`
  in alcuni numeri dei best lap. Questi campi inutilizzati non indicizzano gli
  array locali e non devono far scartare i record. Restano validati dimensioni,
  vettura, conteggi massimi 100/8 e bit riservati.

La diagnostica mostra adesso `Last rejected lap` e `Last rejected UDP`, inclusi
tipo di pacchetto e messaggio nel JSON. Aggiunto `Avvia-registrazione.cmd`, che
attiva registrazione e report con nomi univoci senza richiedere PowerShell
manuale. Provato il blocco dell'istanza già aperta e l'avvio effettivo con gli
argomenti corretti. I dati vanno in `exports` e il report si salva con Exit.

Replay della cattura reale completa
`exports/sessione-20261206-183001-859.f1rie`: 82.635 osservazioni, due giri ammessi
da **77.134 ms** e **76.861 ms**, riferimento 76.861 ms. Tre giri parziali o
interrotti restano esclusi; nessun frame non valido. Report corretto:
`exports/sessione-20261206-183001-859-analisi-corretta.json`. Non occorre ripetere
i due giri per recuperarli. Il replay usa i frame registrati; non rilegge i raw
con il nuovo parser. Il caso `199` è coperto separatamente nei test 2025/2026.

Verifiche finali: fmt, check all-targets, Clippy con warning negati e build Release
dei due eseguibili passati. Suite seriale completa: **238 test passati**, dei
quali 21 RIE e 55 protocollo. Durante il gioco il test che scrive il mapping
Swofty era escluso (237 passati); la suite completa è stata eseguita dopo la
chiusura del gioco e dell'overlay. Il test GDI ricorrente usava una bitmap fissa
più piccola dei controlli: il solo helper di test ora usa le loro dimensioni
effettive, conservando tutte le asserzioni e il rendering di produzione.

Benchmark sintetico finale, non isolato dal carico del gioco: ingest medio
86,6 ns/frame, p95 delle medie su batch 102,5 ns/frame; normalizzazione 174,1 ns,
serializzazione 1.055,5 ns; report 175 µs. Non misura gli FPS del gioco.
Log: `.cache/rie-real-fix-tests-complete.log`,
`.cache/rie-real-fix-tests-final.log`, `.cache/rie-real-fix-build-final.log` e
`.cache/rie-real-fix-bench.log`. Le prove precedenti restano nei log
`.cache/rie-lap-fix-*`. Validazione reale limitata a questa sessione TT;
altri circuiti, condizioni e feed Swofty restano da verificare.

Riaperto l'EXE Release aggiornato tramite il launcher con registrazione e report
attivi: `exports/sessione-20261206-185737-570.f1rie` creato e processo confermato.
Il gioco era chiuso: questo ultimo avvio verifica il recorder, non nuovi giri.
I contatori live ripartono dalla nuova sessione; i giri recuperati restano nel
report corretto precedente. Sintassi Package.ps1 e `git diff --check` passati;
pacchetti dist/downloads non rigenerati.

## Stato del primo incremento

Aggiornamento: **6 dicembre 2026**. Primo ciclo delle fondamenta deterministiche completato; piattaforma estesa ancora in sviluppo.

## Funzionante

- Contratto normalizzato indipendente da UDP, con identità, contesto, frame e anzianità dei canali; campi assenti espliciti.
- Worker RIE separato, coda da 64 elementi, `try_send`, perdite diagnosticate e giri interrotti dopo una perdita.
- Recorder manuale via CLI/opzioni app: raw UDP e osservazioni, formato v1, checksum, limite 256 MiB, nessuna sovrascrittura, footer e recupero parziale.
- Replay dello stesso motore, analisi offline, clock registrato, velocità 0,1–100, API per step e seek.
- Giri validi/completi, riferimenti nello stesso contesto, interpolazione spaziale, delta per microsettore, tracce input e separazione delle traiettorie.
- Media, mediana, MAD e deviazione standard campionaria; ricostruzione multi-giro con curvatura e curve provvisorie, ancora sperimentale.
- Stato nella diagnostica nativa e nel JSON, report esportabili e CLI di prova.
- Caricamento dei file ERS spostato dal receiver a un job dedicato: il test UDP ora conserva tutti i 108 datagrammi sintetici.

## Verifiche del primo incremento

Toolchain Rust 1.99.1 GNU, Windows, Ryzen 5 7600, 12 processori logici.

- `cargo fmt -- --check`, `cargo check --locked --all-targets` e Clippy con `-D warnings`: passati.
- `cargo test --locked -- --test-threads=1`: **231 test passati**, dei quali 16 nuovi RIE.
- Un precedente passaggio parallelo è fallito nel test grafico Win32 `switching_settings_pages_preserves_unsaved_values`, con `Control 144 ... ffffffff`. Il test isolato e l'intera suite seriale sono passati; causa grafica non stabilita.
- Build Release di entrambi gli eseguibili: passata. Sintassi di `scripts/Package.ps1`: valida; pacchetti dist/downloads non rigenerati.
- Demo matematica: 801 frame, quattro giri validi, riferimento 19.500 ms; analisi live e replay identiche nei test.
- UDP loopback: 108/108 datagrammi conservati, nessuna perdita della coda, report live/replay identici.
- Avvio nativo Release di 3 s in Demo con recorder: uscita 0, 168 frame renderizzati, zero errori di presentazione, 182 osservazioni registrate e riprodotte, cattura completa e zero perdite.
- CLI: demo, analyze, replay a 100× e acquisizione vuota controllata provati. Una cattura completa come file può contenere zero osservazioni se nessuna telemetria arriva.

Benchmark CPU sintetico finale: ingest 63,1 ns/frame medio, p95 delle medie su batch 64,7 ns/frame; normalizzazione di uno snapshot demo 98,1 ns medi; serializzazione di un'osservazione 874,3 ns medi; report con geometria 113 µs nel caso misurato. Non sono misure di FPS del gioco o latenza completa.

Log: `.cache/rie-tests-serial.log`, `.cache/rie-tests-parallel-failure.log`, `.cache/rie-release.log`, `.cache/rie-bench.log`. Prova nativa: `.cache/rie-native-final/summary.json` e relativi file. Demo esportata in `artifacts/rie-demo*`.

## Stato delle milestone e limiti

Discovery completata per questo incremento. Milestone 1–3 hanno un nucleo utilizzabile e testato con dati sintetici, ma non sono complete nell'estensione del master prompt. Mancano rotazione/compressione, SQLite, annotazioni integrate, database e correzione manuale delle curve, riferimenti fra sessioni, giro teorico e interfaccia grafica di replay/analisi. Milestone 8 ha i primi report e statistiche, senza dashboard dedicata.

Swofty-only resta acquisibile, ma il bridge corrente non fornisce al RIE cronometro e invalidità: non produce riferimenti. In modalità mista i frame Live non vengono equiparati a quelli EA. Il recorder conserva i raw UDP, non copie binarie del mapping Swofty. Le mappe sono traiettorie percorse, non mezzerie ufficiali.

La finestra di memoria conserva gli ultimi 32 giri per contesto e otto contesti; i conteggi omessi sono nel report. Configurazioni, condizioni complete e assistenze non sono ancora verificate: le differenze non costituiscono diagnosi di errore.

La validità dei nuovi riferimenti usa Lap Data osservato: manca la riconciliazione
delle invalidazioni tardive con Session History. Il tracker TT precedente rimane
invariato. La velocità passa dallo Snapshot in km/h interi; la maggiore precisione
float eventualmente disponibile in Swofty non è ancora preservata dal RIE.

Materiale ancora mancante: ulteriori sessioni reali annotate, catture UDP 2025/2026 con flashback e box, giri validi su circuito moddato e verifica della build Swofty effettivamente usata dal giocatore. La prima cattura TT reale è descritta sopra. Nessun modello ML addestrato, servizio AI o TTS attivato.

## Ripresa del lavoro

1. Leggere [uso e formato](RIE.md), [report del ciclo](RIE_CYCLE_REPORT.md), [matrice](DATA_CAPABILITIES.md) e [fonti](SOURCES.md).
2. Ampliare i due giri TT reali con almeno quattro giri puliti e casi di esclusione seguendo [DATASET_GUIDE.md](DATASET_GUIDE.md). È necessario guidare nel gioco.
3. Confrontare tempi e qualità della traiettoria con le sessioni reali. Calibrare soglie e misurare falsi positivi prima di aggiungere coaching.
4. Estendere il contratto ai canali fisici necessari e alla compatibilità di condizioni/setup. Poi implementare analisi della frenata e dell'acceleratore con evidenze.
5. Voce, strategie, profilo adattivo e LLM restano successivi. Non attivarli sopra dati non validati.

Le modifiche originali dell'integrazione Swofty sono preservate insieme al RIE
sul branch `feature/swofty-telemetry`. Catture reali, build e file di cache
restano esclusi dal repository.
