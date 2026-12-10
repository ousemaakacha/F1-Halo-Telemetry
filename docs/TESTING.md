# Verifica RIE

## Compatibilità v7.2 — 10 dicembre 2026

Baseline 391 test/41 replay v7.1 preservata. Risultato finale:393 test passati,
0 falliti/ignorati, fmt/check/Clippy `-D warnings`, Release/esempi e6 benchmark.
Fixture SDK 10 indipendente generata con il C pubblico; SDK 7/9 conservati.
Negative future11/layout/wide incompatibili e recovery temporizzato10 s.
Tutti41 analysis confrontati integralmente, solo versione diversa.

Sette test sorgente headless su mapping privati test-sources: UDP e Swofty/Mixed
7/9/10.7 parità live/replay; build Debug di test separata dalla Release utente
senza test-sources. Tre catture reali read-only con altre3 parità integrali.
Nessun overlay sintetico sopra il gioco, nessuna interruzione di F1/Swofty.
Mixed reale non certificato: precondizioni EA mancanti restano rifiuti.
[Risultati, hash e limiti](RIE_V7_2_SDK_COMPATIBILITY_REPORT.md).

## Verifiche hotfix RIE v7.1 — 10 dicembre 2026

Eseguito `scripts/Build.ps1 -Test -Examples -Bench` con
`CARGO_TARGET_DIR=.cache/rie-v7-1-20261210-ccbe16e6/target` e toolchain GNU/LLVM
documentata: fmt/check/391 test seriali/Clippy `-D warnings`/Release/esempi e
6 benchmark PASS. La Release è senza test-sources; test su mapping isolati
mediante la feature documentata.121 input sorgenti/fixture/script/asset congelati.

Nuove regressioni per SDK 9 e rifiuto10/layout errato, reason code esatti,
mapping zero/Busy/incoerente/stale/riconnessione, FLBK con contatori azzerati,
target scaduto/incompatibile, duplicati, export A/B durante finalizzazione e
fallimenti di avvio/salvataggio. Il test corruzione localizza il frame dopo
l'header variabile, mantenendo la verifica d'integrità.

41 replay finali (25 normalizzati,16 raw; B2 v4 separato),40 interi analysis
uguali salvo versione; solo raw A cambia con il fix FLBK. Ogni differenza è
salvata e revisionata. Sette smoke nativi sintetici e sei catture complete con
parità dell'intero analysis. Due smoke aggiunti usano la fixture C SDK 9 tramite
il terzo argomento dell'esempio `swofty_demo`; `-` come destinazione disabilita
UDP. Il simulatore rifiuta mapping reali già esistenti.

Evidenze, hash, risultati e limiti: [report v7.1](RIE_V7_1_HOTFIX_REPORT.md).
Test reali minimi: [preflight e sequenze mirate](RIE_V7_1_REAL_WORLD_TEST_PLAN.md).
Nessuna prova sintetica/replay equivale a VERIFIED_REAL o impatto FPS nel gioco.

## Revisione v7 — 10 dicembre 2026

Target isolato: `.cache/rie-v7-20261210-1004dc83/target`. Esecuzione richiesta:
`$env:CARGO_TARGET_DIR = Join-Path $PWD '.cache/rie-v7-20261210-1004dc83/target'`,
poi `./scripts/Build.ps1 -Test -Examples -Bench`. Mantiene GNU/LLVM documentati,
formatting, check, suite seriale `test-sources`, Clippy `-D warnings`, Release
senza simulatori abilitati ed esempi/benchmark separati.

`tests/v7.rs` copre preparazione negativa e primo giro parziale reale, ordine dei
gruppi al traguardo e scadenza, perdita/clock assente/numero incoerente,
invalidità/box durante l'attesa, History tardiva/duplicata/invalidante,
episodi ripetuti, campi opzionali e metadati con valori/stamp. Le suite esistenti
mantengono pause, rewind, cambio epoca, parser, recorder Manual/Automatic,
rotazione, budget, shutdown e parità. I test Mixed distinguono duplicati ghost
inattivi da nomi realmente duplicati fra partecipanti attivi.

Replay storico, riparsing UDP, prova routing/fusione e smoke nativo sono livelli
distinti. Gli input Live originari non sono presenti in B normalizzato: quel
replay non dimostra la correzione upstream. Controlli finali, hash, differenze
complete e benchmark v6/v7 sono descritti nel [report v7](RIE_V7_STABILIZATION_REPORT.md).
Le prove in gioco restano separate nel [piano reale](RIE_V7_REAL_WORLD_TEST_PLAN.md).

## Isolamento dei test dal gioco

La suite completa usa `cargo test --locked --features test-sources -- --test-threads=1`.
La feature sostituisce entrambi i nomi Shared Memory Swofty con nomi riservati
ai test, anche nella libreria compilata per i test di integrazione. Questi non
leggono una sessione reale aperta. `scripts/Build.ps1 -Test` abilita la feature
soltanto per la suite; la successiva build Release usa i nomi Swofty reali.
La feature non va abilitata per usare l'app con il gioco.

## Gateway UDP

I test del gateway usano esclusivamente porte loopback effimere e un processo
CLI con durata limitata. Verificano forwarding completo su due porte, payload
opachi/EA/Swofty, datagrammi vuoti e grandi, uscita assente/riaperta, isolamento
degli errori, porta occupata, rilascio e validazione della configurazione.
Il benchmark `gateway` verifica i byte a entrambi i destinatari per tre dimensioni
di payload e misura separatamente l'attesa senza dati. Nessuna prova sintetica
viene presentata come validazione live del gioco. [Esiti](PROJECT_STATUS.md).

## Prove libere con Swofty

Tre regressioni aggiunte: frazione di metro oltre la lunghezza EA nominale
attraverso adapter/worker/recorder/replay, continuità del dominio Mixed/UDP
senza inventare input allineati e separazione di dieci cambi reali di identità
o metadati. I primi due casi fallivano sulla build precedente. Suite finale:
259 test passati; fmt/check/Clippy/Release e benchmark intelligence passati.
Quattro giri recuperati dai due file reali di prove libere, con incompletezza
dei file preservata. Esiti e limiti in PROJECT_STATUS.md.

## Audit post implementazione

Suite seriale completa: **254 test passati**, zero falliti/ignorati, inclusi
26 RIE e 11 del validatore. Fmt, check all-targets, Clippy `-D warnings` e
Release dei due binari passati. Benchmark intelligence, allocations, sources e
parser passati. Ambiente GNU/LLVM come in Build.ps1; build Release isolata in
`.cache/rie-audit/target` perché l'EXE dell'utente era in esecuzione.
Quando l'istanza risultava chiusa, copiati anche i binari verificati in
`target/release`, con hash identici.
Risultati, numeri, variabilità e log: [PROJECT_STATUS.md](PROJECT_STATUS.md).

Regressioni: ordine delle perdite nel canale, marker di contesto assente e
parità live/replay, cattura incompleta su frame invalido, creazione senza
sovrascrittura, clock arretrato al traguardo, curvatura firmata/scala/traslazione,
deviazione campionaria e microsettori non lineari. Geometria sintetica identica
anche all'artefatto preesistente. Test mapping isolati dal bridge reale.
Verificato che giri ammessi senza coordinate non gonfino il supporto della pista.

Validatore: TP/FP/FN/TN e metriche note, denominatori assenti, MAE, offset evento,
fingerprint/ancore, scope/config, leakage per gruppo/UID, rollback profilo,
confronto versioni, canali assenti e CSV. Osservazioni manuali di guida non
diventano l'output di un coach inesistente.

Self-check end-to-end, senza gioco e con artefatti nuovi conservati in cache:

```powershell
.\scripts\Test-RieValidation.ps1 -Executable '.\.cache\rie-audit\target\release\race-intelligence.exe'
```

Passato: fixture 801 frame, quattro tempi noti, batch ripetuto identico, CSV,
protezione sovrascrittura, leakage per gruppo/impronta e UID anche con
file/gruppi differenti. Tutti gli script PowerShell sottoposti a parsing.

Due catture reali rianalizzate e riprodotte, ancora senza etichette indipendenti:
nessuna metrica di accuratezza reale disponibile. Piano in
[DATASET_GUIDE.md](DATASET_GUIDE.md), procedura in [RIE_VALIDATION.md](RIE_VALIDATION.md).
Concluse anche due matrici native sintetiche (TT e gara UDP), sette casi da 5 s
ciascuna: layout invisibili, singoli HUD, tutti e recorder; zero errori di
presentazione/perdite e catture native live/replay identiche. Tyres nascosto in
TT verificato, poi renderizzato in gara. Audio muto, nessuna misura FPS del
gioco; test brevi non equivalgono alle ripetizioni lunghe del piano reale.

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

Eseguire `cargo fmt -- --check`, `cargo check --locked --all-targets`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --features test-sources -- --test-threads=1`, `cargo build --locked --release --bins` e il benchmark RIE. Su Windows usare ambiente e toolchain indicati in `scripts/Build.ps1`. Non esiste un frontend web da compilare: pannello e HUD vengono compilati e testati con Rust.

Registrare i risultati effettivi in [PROJECT_STATUS.md](PROJECT_STATUS.md). Benchmark CPU sintetici non misurano gli FPS del gioco, la latenza ottica o precision/recall delle diagnosi. Prima di attivare coaching, raccogliere sessioni reali e confrontare gli eventi con annotazioni umane.
