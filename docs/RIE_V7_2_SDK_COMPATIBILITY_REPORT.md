# RIE v7.2 — Swofty SDK 10 Compatibility Hotfix

Data: **10 dicembre 2026**, Europe/Rome. App **0.2.0**, algoritmo
**rie-deterministic-7.2**, schema frame **2**.
Build ID: `rie-00f6a6f8079e-0.2.0-6fde12e158bcf2d1-release`.

## Esito e perimetro

Compatibilità SDK 10 implementata con il minimo intervento sul reader esistente.
**Verificata anche sul feed reale attivo**, non soltanto con fixture: la Release
legge SDK 10, Official e Live Ready, **349 frame accettati in circa 3 secondi,
117,20 Hz osservati, zero rifiuti e riconnessioni**. Nessuna azione sul gioco,
riapertura di F1/Swofty o sostituzione di componenti installati.

**393 test, 41 replay, sette scenari di sorgente isolati e sei benchmark PASS**.
I 41 interi oggetti analysis della baseline v7.1 differiscono soltanto per la
versione; parità integrale anche nei sette scenari sintetici e nelle tre
catture reali brevi. Non dichiarati giri completi o Mixed reale validati.
Gate generale Fase 1 **CLOSED**; Fase 2, Driving Coach e Adaptive Learning bloccati.

## Baseline verificata e preservata

Working tree già modificata da v7/v7.1, branch `feature/swofty-telemetry`,
commit padre `00f6a6f8079e357d7149c738ccefa0611e989631`; nessun reset, commit o push.
La copia iniziale dei **315 file** preesistenti è in `baseline-tree/`.
Verificati prima della modifica i 121 input v7.1 e i tre EXE Release.
EXE app v7.1 SHA-256:
`ddef83bbc7fadb79bdaf1197156ae6f9d9de391420f39332b7ffc032ba373e6e`;
Build ID precedente `rie-00f6a6f8079e-0.2.0-9475d2f1fad6689d-release`.

Le preferenze erano state modificate dall'utente dopo la consegna v7.1:
preservata la configurazione effettiva all'inizio di questo lavoro, senza
ripristinare una copia precedente. Porte e configurazioni non modificate.
Artefatti: `.cache/rie-v7-2-sdk10-20261210/`.

## Publisher realmente installato e osservato

- Launcher in esecuzione: `F:/SwoftyLauncher/bin/swofty-launcher.exe`, versione
  PE/Product **1.10.135**; log di aggiornamento coerente.
- Addon `zebbilemetry.telemetry` **0.1.0**, API addon 5; DLL installata invariata.
- Core distribuito con il launcher e copia installata nel gioco con **stesso
  SHA-256** `776293b045c6eff44f2ee686eead5281fbb59485cbf0927b004efa8dd909b7cc`.
  Nessuna versione PE inventata per il core, che non la espone.
- Revisione SDK trasmessa: **10**, osservata direttamente nel corpo sessione.
  Header pubblico corrispondente al tag **v1.10.135**, riferimento pubblico
  `95ef67458d3b69e535377f8b52cde324af28c7da`. I blob scaricati sono confrontati con
  l'albero Git pubblico; fingerprint registrate in `sdk-contract-evidence.json`.

## Prova read-only sui mapping reali

Accesso soltanto con `OpenFileMappingW(FILE_MAP_READ)` e viste read-only.
Nessun handle al processo F1, lettura della sua memoria o comando al gioco.
Tre copie Live coerenti: seq **110994,111008,111022**, frame **55496,55503,55510**;
seq pari e invariata prima/dopo ogni copia, quindi avanzamento del publisher.

| Campo osservato | Valore reale |
|---|---:|
| Live envelope / dimensione dichiarata | 1 / 17888 byte |
| `SwoftyLiveSession.version`, offset **40** | **10** |
| Session size, offset 44 | 440 byte |
| Car / Detail | version 10,208 /160 byte |
| Vetture / player / watched / subject | 16 /0 /-1 /0 |
| Official envelope / dimensione | 2 /6920 byte |
| Official session version | 2 |

La struttura rifiutata all'offset 40 è precisamente **SwoftyLiveSession**;
non è la versione dell'envelope e non è il numero globale `SWOFTY_API_VERSION`.
Turn non disponibile nei tre snapshot reali iniziali: il suo layout è verificato
con il compilatore C, senza dichiararlo osservato in quella cattura.
Una copia reale è conservata soltanto nella cache ignorata, separata dalla
fixture sintetica. Report aggregato: `public-mapping-evidence.json`.

## Confronto SDK 7,9,10 prima della modifica

[Header pubblico SDK 10](https://raw.githubusercontent.com/Swofty-Developments/SwoftyLauncher/v1.10.135/packages/sdk/include/swofty_api.h),
[SDK 9](https://raw.githubusercontent.com/Swofty-Developments/SwoftyLauncher/v1.10.132/packages/sdk/include/swofty_api.h)
e header SDK 7 già fissato nella cache di progetto. SHA dell'header SDK 10:
`f68b31b28f56772155f627aef7dfc5b826025696e406868eddd3d648c8397576`.

| Tipo | SDK 7 size/align | SDK 9 size/align | SDK 10 size/align |
|---|---:|---:|---:|
| Session | 440/8 | 440/8 | 440/8 |
| Car | 208/8 | 208/8 | 208/8 |
| CarDetail | 160/8 | 160/8 | 160/8 |
| Turn | 48/4 | 48/4 | 48/4 |
| Tabella funzioni SwoftyLive | 120/8 | 136/8 | 152/8 |

Confrontati in C **157 campi comuni** e **61 maschere HAVE/SHAVE comuni**:
offset, dimensioni e valori invariati. Envelope naturale allineato a 8 byte,
Session@40, Cars@480, stride 544,32 elementi, totale 17888. Gli offset non sono
dedotti dal reader Rust. La nuova fixture C verifica anche alignment e decode
di unità: velocità50 m/s→180 km/h, Detail.current_lap_ms27000 ms invariati.
Le maschere continuano a decidere la disponibilità; campi assenti non diventano zero.

La [implementazione del provider](https://raw.githubusercontent.com/Swofty-Developments/SwoftyLauncher/v1.10.135/native/src/core/live/live_state.cpp)
mantiene la tabella legacy a 32 veicoli; SDK 10 aggiunge `order` e `wide` in coda.
La [vista legacy](https://raw.githubusercontent.com/Swofty-Developments/SwoftyLauncher/v1.10.135/native/src/core/live/live_view.hpp)
limita conteggi e ID e nasconde player/subject fuori dal suo intervallo.
L'addon esistente usa soltanto il prefisso stabile e non invoca `wide()`.
Quindi **nessun aggiornamento addon necessario** per il mapping realmente
pubblicato. L'interfaccia wide64 resta fuori perimetro; non si aumenta la capacità
del mapping o si interpreta un array a 64 elementi come un array a 32.

Contratto di sincronizzazione controllato contro
[snapshot pubblico](https://raw.githubusercontent.com/Swofty-Developments/SwoftyLauncher/v1.10.135/native/src/core/live/live_snapshot.hpp)
e addon locale: seq prima/dopo, writer fra due incrementi, lettura coerente
soltanto a seq pari/stabile. Il reader conserva quattro tentativi al massimo.
Envelope senza magic separato: nessun controllo fittizio introdotto.

## Root cause e modifica minima

Il dato reale dell'utente era conclusivo: `UnsupportedStructVersion`, offset40,
osservato10, massimo 9. Riprodotto con il decoder v7.1 sulla copia reale e con
il SourceManager v7.1 sui mapping ancora attivi: Official Ready, Live
Incompatible,0 frame,3 aperture/2 riconnessioni in 3 secondi e tre rifiuti esatti
per quel motivo. Non attribuito automaticamente a esso il dettaglio di tutti
i1507 rifiuti storici, non fornito per causa nel messaggio.

Dopo la verifica ABI, limite massimo portato a **10**, senza cambiare layout,
indici, maschere o normalizzazione. **11 resta rifiutata**, anche nei gruppi
Car/Detail/Turn. Nessun adapter distinto necessario per la vista legacy.
Nessuna modifica a fusione, ammissione, Flashback/restart, pause, export,
Capture ID, recorder, Reset acquisition o riconciliazione del traguardo.

## Riconnessioni e diagnostica

La v7.1 chiudeva il mapping dopo il rifiuto ABI e tentava di riaprirlo dopo 1 s:
un'incompatibilità persistente produceva aperture ripetute senza nuovi dati
utilizzabili. Ora la stessa classe **Incompatible attende10 s**; Missing,
Initializing, Stale e condizioni temporanee conservano il retry preesistente
di 1 s. Il mapping viene rilasciato: al retry può essere acquisito un oggetto
nuovo dopo aggiornamento/riavvio del provider, senza mantenerlo bloccato.
Nessuna attesa bloccante aggiunta al receiver e nessun ciclo di retry illimitato.

`retry_in_us`, nullable, rende visibile il prossimo tentativo; preflight esistente
mostra SDK osservato e supportato, stato/motivo, frame/frequenza e tentativi/
successi Mixed. I contributi effettivi sono già disponibili in
`analysis.sessions[].field_capabilities[].observations_by_source` e nella
qualità/provenienza dei canali: ordine Udp,Swofty,Mixed,Demo,Synthetic.
Sono osservazioni di campo, non automaticamente misure indipendenti.

Il test di recovery pubblica SDK 11 soltanto su un mapping di proprietà:99 poll
prima della scadenza non provocano altre aperture. Sostituito quel publisher
con uno compatibile SDK 10, la riapertura a 10 s recupera i dati. I mapping
pubblici del gioco non sono stati usati per simulare errori o riavvii.

## Verifica reale della nuova implementazione

| Prova read-only | Frame normalizzati | Raw UDP | Esito |
|---|---:|---:|---|
| Debug, endpoint app 20778 | 453 | 0 | Completa,0 perdite,analysis identica al replay |
| Debug, ingresso configurato20777 | 1462 | 1615 | Completa,0 perdite,analysis identica al replay |
| Release, ingresso configurato20777 | 1465 | 1621 | Completa,0 perdite,analysis identica al replay |

Tre catture di 4 secondi, senza richiedere giri completi o comandare il gioco.
La prima dimostra veri contributi Swofty in 453 osservazioni di campi, fra cui
progressione, input, posizione, sterzo, velocità world, gomme, ERS, pausa e
metadati sessione. Le due successive ricevono anche UDP reale. Nel campione
Release: **1910 tentativi,0 fusioni**, ultimo motivo
**MissingUdpParticipants**; nel Debug diretto il motivo era
**MissingLapProgress**, con distanza EA assente. Le precondizioni mancanti
restano mancanti. Non dichiarato Mixed reale validato e non allentato il filtro.

Endpoint app 20778 senza datagrammi osservati durante il campione, mentre
l'ingresso configurato del gateway 20777 ne riceveva. Nessun gateway attivo
osservato; usato un listener temporaneo su quell'ingresso libero, senza
modificare porte del gioco, preferenze o file gateway. Questo è distinto dalla
compatibilità del bridge. Per l'uso normale resta il flusso gateway 20777 verso
app 20778/consumer20779 previsto dal progetto.

## Test e regressioni

`scripts/Build.ps1 -Test -Examples -Bench`, Rust1.99.1 GNU/LLVM:
**20:44:33–20:49:22 Europe/Rome**. Fmt,
check all-targets, Clippy all-target/all-feature `-D warnings`, **393 test
passati,0 falliti,0 ignorati**, Release ordinaria ed esempi PASS. Baseline 391
test preservata, due nuove regressioni; positive SDK 7/9/10 e future11/layout
errati verificate. Fixture C nuova con Detail e Turn popolati; vecchie fixture
SDK 7/9 e pin di build dell'addon intatti. Tentativi intermedi conservati;
il risultato autorevole è `final-build.log` sulla sorgente congelata finale.

**41/41 replay v7.1** rieseguiti con gli stessi input e calibrazioni, confrontando
l'intero analysis. Solo `algorithm_version` cambia; tutti i contatori parser,
marker, raw count e incompletezze conservati. B2 v4 resta separato. Tutti i
percorsi JSON delle differenze sono in `final-replays/`; nessuna differenza
comportamentale inspiegata. Il fix FLBK A della v7.1 resta acquisito.

Sette scenari sintetici **senza GUI** su mapping privati `test-sources`, separati
dai feed del gioco; build di validazione Debug con feature dichiarata. La
Release utente è separata e **senza test-sources**. Nessun overlay con valori
sintetici aperto sopra F1. Ogni cattura completa e senza perdite, analysis
integralmente identica al replay:

| Caso isolato | Frame | Fusioni riuscite | Parità analysis |
|---|---:|---:|---|
| UDP | 1904 | 0 | PASS |
| Swofty7 | 237 | 0 | PASS |
| Mixed7 | 2099 | 2327 | PASS |
| Swofty9 | 239 | 0 | PASS |
| Mixed9 | 2091 | 2319 | PASS |
| Swofty10 | 240 | 0 | PASS |
| Mixed10 | 2109 | 2339 | PASS |

Questi successi Mixed sono sintetici; non sostituiscono il rifiuto reale sopra
documentato. I test Win32 e di lifecycle della suite proteggono versione runtime,
export/identità, pause, primo giro, reset e confini. Nessuna nuova verifica
ottica o di sessione completa attribuita ai test di compatibilità.

## Benchmark mirati e limiti

Eseguiti anche tutti e sei i benchmark standard. EXE v7.1 preservati eseguiti
prima della build v7.2 sullo stesso host, con gioco/launcher in esecuzione:
carico reale non controllato, nessuna conclusione statistica di superiorità.

| Misura media | v7.1 | v7.2 | Unità |
|---|---:|---:|---|
| Engine | 923.1 | 900.1 | ns/frame |
| Report con pista | 134.0 | 139.0 | µs |
| Snapshot normalization | 477.7 | 402.4 | ns |
| parse_live | 346.4 | 375.1 | ns |
| normalize_live | 284.2 | 301.2 | ns |
| mixed_hud_and_analysis | 931.5 | 958.8 | ns |
| Recorder single_segment | 18.276 | 16.721 | ms |
| Recorder forced_rotation | 109.008 | 96.708 | ms |
| Recorder long_simulated_session | 329.822 | 351.734 | ms |

Contatori e diagnostica restano a dimensione fissa; nessun logging per frame,
nuova dipendenza o I/O disco nel polling. Benchmark e Stop & Save controllano
il percorso sintetico; non misurano FPS/frametime del gioco o latenza ottica.
Valori completi, heap e distribuzioni: `benchmark-comparison.json`.

## Integrità, file e binari

**268 file originali/provider/binari/preferenze invariati** per SHA-256,
dimensioni e mtime;123 input compilati uguali al congelamento e315 copie del
lavoro precedente integre. HEAD/branch invariati. Nuove catture reali e snapshot
fingerprintati separatamente. Fonte: `final-integrity.json`.
Mappa contenuti sorgente SHA-256: `99d3d5de871627159b1ca86452dfb8ff20c3c3b8f926d0cb1726d85a2377f1c1`.

Modifiche della sola v7.2, confrontate con la working tree v7.1 iniziale:

- `examples/swofty_demo.rs`
- `src/intelligence/analysis.rs`
- `src/telemetry/sources/mapping.rs`
- `src/telemetry/sources/mod.rs`
- `src/telemetry/sources/reader_diagnostics.rs`
- `src/telemetry/sources/swofty.rs`
- `tests/fixtures/swofty-live-v1-sdk10.bin`
- `tests/fixtures/swofty-sdk10-fixture.c`
- `tests/telemetry_sources.rs`

Documenti interessati aggiornati mediante nuove sezioni; report/gate/launcher
v7.1 preservati. Nuovo launcher esclusivamente sulla Release isolata, senza
fallback, con SHA-256 e mutex SingleInstance. Quattro controlli della guardia
PASS: EXE valido, assente, hash errato e istanza esistente. Nessun F1 o Swofty
terminato per queste verifiche.

Release relativa: `.cache/rie-v7-2-sdk10-20261210/target/release/`.
Percorso assoluto:

```text
C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-v7-2-sdk10-20261210\target\release
```

| Binario | SHA-256 |
|---|---|
| f1-halo-telemetry.exe | `4c2a08206029a53a59441577291b2ad6251b8d887e59d7ed48023b590fbfc3a4` |
| race-intelligence.exe | `9a8433739efb5385ec593c78bc3738e8a44b767413ab6cd502477961801a36b3` |
| f1-telemetry-gateway.exe | `0a6d1c83e958961d944c0a1246c8fca1318bf1fac927e349629216a338d2cc6d` |

## Nuova verifica senza giri completi

1. Se un vecchio HUD RIE è aperto, esci normalmente da quello. **Non serve
   riavviare F1 o Swofty.** Avvia [Avvia-RIE-v7.2.cmd](../Avvia-RIE-v7.2.cmd).
2. Verifica nel titolo/Diagnostics RIE v7.2 e il Build ID di questo report.
   Official Ready, Live Ready, SDK 10/supportati1–10, frame in crescita e
   frequenza positiva. Osserva per10–20 secondi; nessun giro completo necessario.
3. Per ricevere UDP nell'app 20778, conserva il gateway configurato20777 verso
   20778/20779. Se necessario, usa il normale [Avvia-gateway.cmd](../Avvia-gateway.cmd)
   secondo la [guida esistente](GATEWAY.md), senza cambiare porte per ottenere Ready.
4. Leggi separatamente fusion attempts/successes e motivo del rifiuto. Attendi
   osservazioni EA fresche di sessione, partecipanti e progressione per verificare
   Mixed; non basta che entrambi i feed siano Ready. Un rifiuto per dati mancanti
   non richiede una nuova modifica al decoder SDK.
5. Se serve un riscontro, registra pochi secondi, Stop & Save ed Export della
   stessa Capture ID. Il report contiene i contributi effettivi dei campi.

Le prove reali brevi di questa esecuzione verificano il decoder e la connettività,
non l'ammissione di giri o il coaching. Prove complete e passaggio alla Fase 2
restano soggetti al gate e alla decisione dell'utente.

[Gate v7.2](RIE_V7_2_VALIDATION_GATE.json). Nessun commit, push, installazione,
adapter wide64, nuova lettura della memoria del gioco o macro-funzionalità aggiunta.
