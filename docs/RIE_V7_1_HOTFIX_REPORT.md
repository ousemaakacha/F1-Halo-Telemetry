# RIE v7.1 — Bridge Connectivity & Runtime Reliability Hotfix

Data: **10 dicembre 2026**, Europe/Rome. App **0.2.0**, algoritmo
**rie-deterministic-7.1**, schema frame **2**. Build ID:
`rie-00f6a6f8079e-0.2.0-9475d2f1fad6689d-release`.

## Esito

Hotfix applicato e verificato localmente: **391 test**, fmt/check/Clippy con
warning negati, Release ordinaria, esempi, **6 benchmark**, **41 replay**,
**7 smoke nativi sintetici**, **6/6 analisi live/replay identiche integralmente**.
Gate complessivo **CLOSED**: nessuna nuova sessione in gioco eseguita con v7.1.
Fase 2, Driving Coach e Adaptive Learning rimangono bloccati.

BUG-013 ha una incompatibilità locale dimostrata e corretta: il layout SDK 9
non superava il limite interno 7 del reader. Gli header Live dei test originali
non furono registrati: non si attribuiscono automaticamente a questa causa
tutti i precedenti rifiuti. La prima verifica reale resta il preflight senza giri.

## Baseline e preservazione del lavoro precedente

Branch `feature/swofty-telemetry`, commit padre `00f6a6f8079e357d7149c738ccefa0611e989631`.
Working tree già modificata da RIE v7 e integrazione Swofty: preservata e
fotografata in `baseline-tree/` prima dei nuovi interventi. Nessun reset,
commit, push o sostituzione di EXE installati. La revisione è **dirty**;
il commit padre da solo non identifica questa build.

EXE v7 verificato SHA-256
`787845fc78b44bd56bb4c18b0d3f16deb41284bfa9129541739f223d7aa6ff20`,
FNV64 `de59974fbb135269`; CLI v7
`a 1b12fad97130c55f07517fcab808735bd4c374fab5b81499168cea5089160ba`.
Verificati prima degli interventi anche i 105 input della precedente revisione.
Le copie v6/v7 e i rispettivi report restano disponibili nei target precedenti.

Artefatti di questa esecuzione:
`.cache/rie-v7-1-20261210-ccbe16e6/`.
`repository-before.json`, `git-before.json`, `v7-baseline-verified.json` e
`dataset-inventory.json` conservano associazioni e fingerprint effettive.

## Dataset nuovi, distinti dai precedenti A/B v6

| Dataset | Export originale | Cattura effettiva | Frame / UDP | Report originale: ammessi/rifiutati |
|---|---|---|---:|---:|
| A | `sessione-1796898518148-14952-1.report.json` | `sessione-1796897979449-14952-0.f1rie` | 144181 / 159738 | 4/2 |
| B_first_wrong | `sessione-1796899635086-14952-3.report.json` | `sessione-1796897979449-14952-0.f1rie` | 144181 / 159738 | 4/2 |
| B | `sessione-1796899710865-14952-4.report.json` | `sessione-1796899031013-14952-2.f1rie` | 186743 / 206867 | 4/2 |
| B2_v4 | `sessione-1796900821522-20768-1.report.json` | `sessione-1796900598276-20768-0.f1rie` | 66639 / 73254 | 0/2 |
| B2_v7 | `sessione-1796901003451-20228-1.report.json` | `sessione-1796900892384-20228-0.f1rie` | 31366 / 34751 | 1/1 |

Il timestamp dell'export non identifica l'inizio della cattura. L'associazione
dei report corretti è verificata sull'intero JSON `.run.json`; il primo B è
identico byte per byte ad A: SHA-256
`0d13542f2278670afa4f9757abe021e576e9871215fa4c56e4d40390b4986f4b`.
B2 v4 è separato dai test v7; il suo manifest conserva algoritmo 4 e FNV storico
`f13658264205732f`. Nei veri dataset v7 il manifest riporta il FNV dell'EXE v7
verificato. Non è stato dedotto l'algoritmo dal nome del file.

## BUG-013 — provider, ABI e motivo di Invalid

I file `mapping.rs` e `swofty.rs` v6 al commit padre sono **identici byte per
byte** alla baseline v7. Nessuna regressione del reader v7 dimostrata; anche
il test accidentale v4 riportava Invalid. Condizioni di provider diverse non
costituiscono un confronto controllato fra release.

Launcher osservato installato **1.10.132**, addon pubblico locale
`zebbilemetry.telemetry` **0.1.0**, DLL installata 45056 byte. Non aggiornati.
Il bridge Official è creato dal servizio Telemetry pubblico Swofty; l'addon ne
richiede l'attivazione tramite l'API documentata. Il mapping Live è creato dal
nostro addon e riempito tramite le API pubbliche Live, con controllo seq prima
e dopo la copia dei gruppi. Nessuna lettura della memoria del gioco aggiunta.

| Contratto | Official | Live locale |
|---|---|---|
| Nome pubblico | `Local\SwoftyTelemetry` | `Local\F1HaloSwoftyLive` |
| Dimensione | 6920 B | 17888 B |
| Versione envelope | 2 | 1 |
| Header Live | — | 40 B; version@0, size@4, seq@8, frame@16, producer@24, epoch@32 |
| Corpi SDK | Telemetry v2 | Session 440, Car 208, Detail 160, Turn 48 B |
| Posizioni Live | — | Session 40, Cars 480, stride 544,32 vetture |
| Coerenza | seqlock seq pari/stabile | seqlock seq pari/stabile |

Gli offset nella tabella sono byte, non valori dei campi. Non esiste un magic
separato nel contratto; nessun controllo fittizio InvalidMagic. I bit HAVE non
esposti non vengono convertiti in capacità reali. Versione 0 di un gruppo
resta indisponibilità; non diventa un gruppo popolato con zeri.

L'[SDK taggato 1.10.132](https://raw.githubusercontent.com/Swofty-Developments/SwoftyLauncher/v1.10.132/packages/sdk/include/swofty_api.h)
dichiara Live 9. Il
[publisher dei gruppi](https://raw.githubusercontent.com/Swofty-Developments/SwoftyLauncher/v1.10.132/native/src/core/live/live_state.hpp)
usa tale versione nei corpi, come il
[publisher Turn](https://raw.githubusercontent.com/Swofty-Developments/SwoftyLauncher/v1.10.132/native/src/core/live/live_turns.hpp).
Il reader precedente rifiutava valori maggiori di 7. Una fixture C indipendente
compilata con l'header taggato passa tutti gli assert di dimensioni e offset
esistenti; il vecchio reader la rifiuta, il nuovo la accetta.

Header scaricato soltanto nella cache di verifica: SHA-256
`6d01e3e6a8b225b37a7650e96c0ec03dc9ed4c774c9d727294ed28bc8a59387b`.
SDK/addon originali e pin di build esistenti non modificati. La documentazione
non taggata può anticipare versioni future; **10 resta rifiutata**. Dimensioni,
indici e validazione dei valori conservano i vincoli preesistenti.

Il probe read-only reale delle 12:23:22 Europe/Rome non trovava entrambi i
mapping (errore Windows 2). Nessun header reale disponibile da confrontare
contro il reader. I report B/B2 v7 registrano Official Ready, zero frame Live,
rifiuti e zero fusioni: non provano Mixed. Il corpo SDK che causò ciascun
Invalid storico è **non registrato**, quindi non ricostruibile dal solo report.

Recovery: quattro tentativi seqlock al massimo, gate polling esistente di 8 ms,
riapertura con backoff di 1 s e rilascio del mapping Stale dopo il budget
esistente di 500 ms. Nessun ciclo di retry illimitato. Test Win32 su mapping
di proprietà coprono header iniziale zero, Busy/incoerente, aggiornamento,
stale, chiusura e riapertura di un publisher. Il mapping viene chiuso per
consentire di acquisire un oggetto nuovo dopo il riavvio del provider.

## IMP-013 — diagnostica e preflight

17 reason code legati a condizioni effettive: MappingNotFound, MappingOpenFailed,
MappingViewFailed, HeaderNotInitialized, UnsupportedEnvelopeVersion,
InvalidMappingSize, SnapshotBusy, SnapshotInconsistent, StaleSnapshot,
UnsupportedStructVersion, IncompatibleStructSize, InvalidVehicle,
InvalidSessionCounts, InvalidPlayer, InvalidWatched, InvalidOfficialSession,
PublisherNotReady. ProviderRestarted è un contatore distinto.

`official_reader` e `live_reader` espongono conteggi per causa, offset e valori
osservati/attesi dove verificabili, versioni, dimensioni dichiarate, aperture,
riconnessioni, ultimo validato/rifiutato, ultima causa di validazione ed età.
Tempi relativi all'epoca del reader, in microsecondi; non timestamp del gioco.
Snapshot coerenti, validati, duplicati, frame provider duplicati, frame Live
accettati e decisioni Mixed rimangono contatori distinti. Il vecchio `rejected`
conta rifiuti di parsing e non ha il denominatore dei nuovi `rejected_reads`,
che comprendono anche tentativi di apertura e Busy.

Preflight nel pannello Diagnostics esistente: richiesta AUTO, UDP Waiting/Ready/
Stale, Official, Live, versioni, frame/frequenza, ultimo rifiuto, HUD, analysis e
successi/tentativi di fusione. Connected, validated, compatible ed effettivamente
usato nell'analisi non vengono equiparati. Array a dimensione fissa e contatori;
nessun log o allocazione nuova per singolo polling valido. La costruzione
dei report RIE rimane sul worker, fuori dai percorsi UDP/UI.

## BUG-011 — FLBK Canada con azzeramento contatori

Nel raw A: FLBK ricevuto a **892416006 µs**, header clock 308.6745 s e frame/
overall 16791, target **293.6745 s/frame 15891**. SSTA a 894032428 µs con contatori
zero e clock precedente viene scartato come riordinato. Il Session successivo,
**894032721 µs**, ha contatori **0/0** e clock **293.69305 s**, circa18.55 ms
dopo il target. Il vecchio parser applicava l'euristica restart dopo il silenzio,
incrementava generation e cancellava il target. Il probe sul rlib v7 conservato
dimostra il passaggio, non soltanto una correlazione dei report.

Il fix precede l'euristica: stessa identità EA, target osservato fresco entro 5 s,
target precedente al vecchio clock, regressione di entrambi i contatori e nuovo
clock fra target e target+500 ms. Conserva sessione/target e usa il rollback
RIE esistente. Nessun target stimato. Duplicati FLBK non rinnovano l'età e non
applicano un secondo rollback. Target scaduti o incompatibili non recuperano
il giro. Senza target resta il confine conservativo, con evidenza
`UnclassifiedCounterReset`: `restarts` storico non certifica l'azione umana.

Raw A finale: un FLBK, un reset `FlashbackTargetMatched`, zero restart, un
rollback supportato, zero irrisolti. Contesti 2→1; quattro giri puliti invariati,
un giro 4 completato ma Invalidated/flashback al posto di due frammenti esclusi.
Il replay normalizzato originale resta4/2: non può recuperare il target
cancellato a monte. L'originale non è stato riscritto.

B mantiene tre FLBK e tre rollback supportati. Il `progress_reversed` di B
resta: due raw Lap consecutivi a 1905433125/1905442573 µs riportano43019→43017 ms
con distanza2498.807617→2500.208984 m. Sono26.269 s dopo l'arrivo FLBK e24.651 s
dopo la rilevazione RIE; non è il reset iniziale. Nessuna tolleranza aggiunta
per nascondere la regressione osservata. Prova indipendente:
`B-raw-progress-reversal-proof.json`.

## BUG-012 — export della cattura precedente

Il primo B è l'intero report A. Nel codice precedente, se non vi era più una
cattura corrente, Export sceglieva implicitamente `last_saved`; la verifica
asincrona di B poteva essere ancora in corso. L'etichetta del nuovo file non
garantiva l'identità del contenuto.

Ora Capture ID/percorso selezionano sia il job di salvataggio sia l'export.
Richieste durante finalizzazione aspettano esattamente quella cattura. Nessun
fallback a `last_saved`. Il pannello mostra Capture ID, Saving/Finalizing ed
ID dell'export; disabilita Export durante la finalizzazione. Saved viene
pubblicato dopo verifica e scrittura dei report previsti. Nuovo avvio fallito
non lascia selezionata implicitamente la cattura precedente.

Regressioni: A salvata/esportata, B salvata ed export immediato in attesa,
export ripetuto e durante REC con finalized=false, riavvio servizio senza
selezione precedente, vuota, incompleta, report con ID diverso, avvio fallito,
errore di scrittura dei sidecar e Recorder Automatic. Coda recorder e massimo
due job di verifica rimangono limitati. Nessuna modifica all'ammissione dei giri.

## IMP-011/012 — versione e identità runtime

Titolo e Diagnostics derivano RIE v7.1 dall'unica costante del motore.
`runtime::identity()` conserva in OnceLock app/algoritmo, Build ID derivato dagli
input di compilazione, Git/dirty quando disponibili, percorso EXE, FNV64,
PID, configurazione, target, test-sources e schema. Hash EXE calcolata una sola
volta all'avvio, prima dei worker. SHA-256 della Release verificata separatamente.
Il comando CLI `build-info` restituisce l'identità del processo effettivo.

`running_build` identifica l'app; `capture_identity.recorder_build` chi ha
registrato; `analysis_build` chi ha analizzato; `export.exporting_build` chi ha
esportato. Capture ID, percorso/manifest, timestamp disponibili ed epoche
campionate completano il contratto. Tutto fuori dall'oggetto `analysis`, per
consentire parità deterministica integrale. I campi nuovi sono compatibili con
i record storici. Build storiche sconosciute restano null; algoritmo/FNV
originari disponibili nel manifest restano distinti dalla nuova analisi.
Offline, epoche o fine cattura non registrate nel manifest restano null;
le identità dei contesti frame conservano source/session/timeline osservate.
Nessun timestamp build, commit o dato fisico inventato.

## Stato dei sei interventi

| ID | Implementazione | Locale | Nuove prove reali |
|---|---|---|---|
| BUG-011 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED |
| BUG-012 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED |
| BUG-013 | PARTIAL | VERIFIED_LOCAL | NOT_TESTED |
| IMP-011 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED |
| IMP-012 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED |
| IMP-013 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED |

PARTIAL di BUG-013 riguarda la conferma della connettività reale e l'assenza
degli header storici. Nessuna configurazione esterna è dichiarata causa certa
senza prova. Le disponibilità SDK mancanti non autorizzano un ciclo di
riscritture o l'avvio del coach.

## Controlli automatici sulla revisione finale

Comando `scripts/Build.ps1 -Test -Examples -Bench`, Rust 1.99.1 GNU/LLVM,
**14:21:48–14:27:39 Europe/Rome**. Target
isolato; Release utente senza test-sources. **391 passati,0 falliti,0 ignorati**;
fmt/check all-targets/Clippy all-target/all-feature `-D warnings` PASS.


La prima suite completa ha rilevato un test d'integrità con byte 200 fissato:
il nuovo header build ha spostato il primo frame. Il test ora trova il frame
dopo la lunghezza effettiva dell'header, conserva la corruzione intenzionale
e la verifica d'integrità. Regressione mirata e intera suite poi passate.
Tentativi intermedi e red test SDK 9 precedente al fix sono conservati nei log;
il risultato finale è `final-build-second.log`, non i tentativi iniziali.

## Replay e protezione delle correzioni v7

Suite completa necessaria perché cambia il lifecycle del parser UDP condiviso:
33 casi precedenti, sei nuovi A/B/B2 v7 e due B2 v4 separati. Totale25
normalizzati e16 reparse UDP. I replay Swofty riusano soltanto osservazioni
normalizzate effettivamente registrate; non ricreano shared memory storica.

**40/41** interi oggetti analysis uguali alla baseline v7 dopo il solo cambio
`algorithm_version`. Nessuna proiezione sui soli contatori principali. Raw A
ha12305 percorsi comportamentali differenti: contesto riunito, giro FLBK
ricomposto, reference condiviso sul quinto giro più veloce, geometria e
comparazioni ricalcolate, scope di qualità/capacità e tentativi History continui.
Non sono12305 errori ignorati. Per i giri puliti1/2/3/5 sono uguali tutti i
campi eccetto sequenza, comparazione derivata e contatori di tentativi History;
tempi72858/72463/72395/71640 ms, campioni e conferme invariati. Nessun giro
FLBK diventa riferimento. Ogni differenza integrale è archiviata e la revisione
è in `final-replays/reviewed-verdicts.json`; zero differenze inspiegate.

| Gruppo / caso | Percorso | Ammessi/rifiutati v7 di confronto | v7.1 | Delta comportamentali |
|---|---|---:|---:|---:|
| prior-historical / A | analyze | 7/1 | 7/1 | 0 |
| prior-historical / A | reparse-udp | 7/1 | 7/1 | 0 |
| prior-historical / B | analyze | 2/24 | 2/24 | 0 |
| prior-historical / B | reparse-udp | 4/5 | 4/5 | 0 |
| prior-historical / C | analyze | 0/4 | 0/4 | 0 |
| prior-historical / D | analyze | 0/5 | 0/5 | 0 |
| prior-historical / sessione-1796721560028-6404-0 | analyze | 8/8 | 8/8 | 0 |
| prior-historical / sessione-1796721560028-6404-0 | reparse-udp | 8/8 | 8/8 | 0 |
| prior-historical / sessione-1796724333869-6404-1 | analyze | 3/11 | 3/11 | 0 |
| prior-historical / sessione-1796724333869-6404-1 | reparse-udp | 3/11 | 3/11 | 0 |
| prior-historical / sessione-20261206-182923-392 | analyze | 0/0 | 0/0 | 0 |
| prior-historical / sessione-20261206-183001-859 | analyze | 2/3 | 2/3 | 0 |
| prior-historical / sessione-20261206-183001-859 | reparse-udp | 2/3 | 2/3 | 0 |
| prior-historical / sessione-20261206-185737-570 | analyze | 0/0 | 0/0 | 0 |
| prior-historical / sessione-20261206-194452-698 | analyze | 2/0 | 2/0 | 0 |
| prior-historical / sessione-20261206-194452-698 | reparse-udp | 2/0 | 2/0 | 0 |
| prior-historical / sessione-20261206-221600-056 | analyze | 0/0 | 0/0 | 0 |
| prior-historical / sessione-20261206-221724-164 | analyze | 0/0 | 0/0 | 0 |
| prior-historical / sessione-20261206-223928-550 | analyze | 3/1 | 3/1 | 0 |
| prior-historical / sessione-20261206-223928-550 | reparse-udp | 3/1 | 3/1 | 0 |
| prior-historical / sessione-20261206-230605-591 | analyze | 1/2 | 1/2 | 0 |
| prior-historical / sessione-20261206-230605-591 | reparse-udp | 1/1 | 1/1 | 0 |
| prior-historical / sessione-20261207-104549-890 | analyze | 1/2 | 1/2 | 0 |
| prior-historical / sessione-20261207-104549-890 | reparse-udp | 1/1 | 1/1 | 0 |
| prior-historical / sessione-20261207-225209-255 | analyze | 11/3 | 11/3 | 0 |
| prior-historical / sessione-20261207-225209-255 | reparse-udp | 11/3 | 11/3 | 0 |
| prior-new / A | analyze | 3/5 | 3/5 | 0 |
| prior-new / A | reparse-udp | 3/5 | 3/5 | 0 |
| prior-new / B | analyze | 3/2 | 3/2 | 0 |
| prior-new / B | reparse-udp | 3/2 | 3/2 | 0 |
| prior-new / C | analyze | 0/0 | 0/0 | 0 |
| prior-new / C2 | analyze | 0/2 | 0/2 | 0 |
| prior-new / C3 | analyze | 0/4 | 0/4 | 0 |
| new-real-v7 / A | analyze | 4/2 | 4/2 | 0 |
| new-real-v7 / A | reparse-udp | 4/2 | 4/1 | 12305 |
| new-real-v7 / B | analyze | 4/2 | 4/2 | 0 |
| new-real-v7 / B | reparse-udp | 4/2 | 4/2 | 0 |
| legacy-v4-separate / B2_v4 | analyze | 2/0 | 2/0 | 0 |
| legacy-v4-separate / B2_v4 | reparse-udp | 2/0 | 2/0 | 0 |
| new-real-v7 / B2_v7 | analyze | 1/1 | 1/1 | 0 |
| new-real-v7 / B2_v7 | reparse-udp | 1/1 | 1/1 | 0 |

B2 v4: il report originale0/2 e la rianalisi v7/v7.1 entrambi2/0 sono livelli
distinti. Il delta rispetto a v4 è ereditato dalla baseline v7, non attribuito
all'hotfix. Incompletezze storiche, raw count, marker e integrità preservati in
tutti i casi. Nei nuovi A/B normalizzati l'intera analisi v7 era già stata
riconfrontata con il report originale. Primo giro/partenza, pause, input unici,
restore, confini Swofty e rifiuti per condizioni restano protetti dai33 casi e
dalle regressioni della suite.

## Smoke nativi e parità

| Caso sintetico | Frame analizzati | Presentazione fallita | CPU processo % | Working set MiB |
|---|---:|---:|---:|---:|
| Waiting | — | 0 | 0.564 | 61.30 |
| Udp | 2884 | 0 | 2.669 | 74.93 |
| Swofty | 373 | 0 | 2.972 | 72.08 |
| Mixed | 3180 | 0 | 2.950 | 74.70 |
| Demo | 362 | 0 | 3.210 | 83.40 |
| Swofty9 | 368 | 0 | 2.929 | 72.23 |
| Mixed9 | 3189 | 0 | 3.233 | 74.52 |

Sette processi app con configurazioni temporanee/porte effimere; mai modificati
settings reali. Sei catture complete senza perdite, intero `analysis` identico
al replay della stessa versione. Verificati app Release 7.1, Build ID, FNV reale,
identità recorder distinta da CLI e SDK interno9 nei due casi nuovi. Mixed 7/9
hanno successi effettivi e analysis Mixed sintetico; Demo include ricreazione
device. Queste misure non sono guida reale, prova ottica o impatto FPS nel gioco.

## Benchmark comparati

Sei EXE benchmark v7 preservati eseguiti sullo stesso host prima dei controlli
v7.1, senza altro carico agente pesante. Tutti i benchmark v7.1 sono quelli
della suite finale, eseguiti prima di smoke/replay. Numeri sintetici, non
confronto statistico di superiorità.

| Misura media | v7 | v7.1 | Unità |
|---|---:|---:|---|
| Engine | 1239.7 | 1120.1 | ns/frame |
| Report con pista | 161.0 | 193.0 | µs |
| Normalizzazione snapshot | 467.1 | 516.4 | ns |
| parse_live | 369.5 | 352.2 | ns |
| normalize_live | 284.7 | 462.9 | ns |
| udp_only_hud_and_analysis | 498.0 | 754.2 | ns |
| swofty_only_hud_and_analysis | 897.1 | 1204.5 | ns |
| mixed_hud_and_analysis | 1122.6 | 1126.8 | ns |
| Recorder single_segment | 26.622 | 23.485 | ms |
| Recorder forced_rotation | 141.378 | 144.708 | ms |
| Recorder long_simulated_session | 481.673 | 486.270 | ms |
| Parser UDP | 69.26 | 67.6 | ns/pacchetto |

Heap Rust Engine:37 chiamate, picco 174939 B, zero residui in entrambe le
versioni. Report:71 chiamate, picco 94794→94796 B; serializzazione Frame invariata
5 chiamate/picco 2048 B. Non misurano heap OS/COM/GPU. Alcuni percorsi snapshot
crescono di circa0.05–0.31 µs; altri oscillano in senso opposto. Diagnostica e
code restano limitate; nessuna affermazione di overhead nullo.

Stop & Save verificato v7:19.452/25.456/24.001 ms; v7.1:23.623/25.865/24.262 ms.
Richieste Start/Stop v7.1:0.4–0.9 µs, escludono lavoro disco asincrono. Gateway
locale due consumer:21.628–23.037 µs medi, zero errori di uscita. Le durate di
rotazione e replay includono cache/disco e non sono una prova endurance.
CPU/working set/rendering sono campionati negli smoke; nessuna misura FPS o
frametime del gioco. Dettagli: `benchmark-comparison.json`, sei log baseline
e `final-build-second.log`; tempi worker/coda nelle diagnostiche native.

Tempi worker campionati negli smoke, distinti dai benchmark CPU:

| Caso | Coda media / max µs | Analisi media / max µs | Render Hz | Receive → present submit medio / p95 ms |
|---|---:|---:|---:|---:|
| Udp | 42.12 / 1598.0 | 5.49 / 448.9 | 60.05 | 9.906 / 20.644 |
| Swofty9 | 75.55 / 2937.4 | 36.73 / 1230.2 | 59.84 | 8.696 / 19.933 |
| Mixed9 | 73.44 / 1555.5 | 6.44 / 417.6 | 60.03 | 11.051 / 15.482 |
| Demo | 116.88 / 3495.1 | 48.94 / 1575.1 | 57.48 | 6.400 / 10.102 |

Present submit non misura latenza ottica o FPS del gioco. `timings.recorder`
con zero campioni nel percorso controllato significa **non strumentato**, non
latenza disco nulla; la finalizzazione è misurata separatamente dal benchmark
Stop & Save. Non dichiarata una misura per-evento disco non raccolta.
Evidenza `native-stage-summary.json`; contesa/endurance e carico reale restano
da misurare. I test Win32 verificano controlli e shutdown, non la risposta
ottica dell'interfaccia durante una gara.

## Integrità finale

**252 file protetti invariati** per SHA-256, dimensioni e
mtime:249 originali/report/binari/prompt e3 configurazioni/addon provider.
**121 input compilati invariati** dal congelamento finale;308 file della
copia del lavoro precedente integri. HEAD e branch invariati.
Fingerprint SHA-256 della mappa contenuti sorgente:
`7b7dcd3084d032cd0c64c77d551ad614a1c6752b4b71664ac5bc7e510785743c`. Metodo: JSON compatto ordinato
per path relativo normalizzato, valore SHA-256 del file, senza timestamp.


Preferenze reali preservate: app `127.0.0.1:20778`, Recorder Manual; gateway
20777 verso20778/20779. Porta nel menu del gioco non osservata. Config Swofty,
addon manifest e DLL installati invariati. Nessun segmento originale usato
come destinazione. Evidenza `final-integrity.json`, `protected-before.json`,
`provider-protected-before.json`, `source-freeze-second.json`.

## Binari e avvio affidabile

Release relativa: `.cache/rie-v7-1-20261210-ccbe16e6/target/release/`.
Percorso assoluto:

```text
C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-v7-1-20261210-ccbe16e6\target\release
```

| Binario | SHA-256 |
|---|---|
| f1-halo-telemetry.exe | `ddef83bbc7fadb79bdaf1197156ae6f9d9de391420f39332b7ffc032ba373e6e` |
| race-intelligence.exe | `d167f7ef829236115f584697c020cb48926fa0bb8c6fd7b68221185258b85eda` |
| f1-telemetry-gateway.exe | `6b77249a247ad6221add24b214214b513f6562b78d99ef4bacd72947cdff1a66` |

FNV64 app eseguita: `12d1844c2fc45239`; CLI: `cf08795567f9a565`.


Esci normalmente dalla precedente istanza; avvia
[Avvia-RIE-v7.1.cmd](../Avvia-RIE-v7.1.cmd). Il launcher seleziona esclusivamente
questo EXE, controlla SHA-256 e mutex SingleInstance, mostra la build prevista,
interrompe con errore chiaro e non contiene fallback. Testata la guardia estratta
dal launcher reale: target valido 0, assente 1, hash errato 3, istanza esistente 2.
Non è stato avviato il gioco né terminata un'istanza dell'utente per questi test.
Il launcher v7 originale rimane immutato. Nessun flag o configurazione UDP nuova
nel launcher; la Release utente non contiene test-sources.

## File interessati dalla sola v7.1

Questa lista confronta la copia della working tree v7 iniziale, non il solo
commit padre. Le modifiche v7 preesistenti non sono attribuite all'hotfix.

- `Avvia-RIE-v7.1.cmd`
- `build.rs`
- `docs/ARCHITECTURE.md`
- `docs/CHANGELOG.md`
- `docs/DATASET_GUIDE.md`
- `docs/DATA_CAPABILITIES.md`
- `docs/DECISIONS.md`
- `docs/PROJECT_STATUS.md`
- `docs/RIE_DESIGN.md`
- `docs/RIE_V7_1_HOTFIX_REPORT.md`
- `docs/RIE_V7_1_REAL_WORLD_TEST_PLAN.md`
- `docs/RIE_V7_1_VALIDATION_GATE.json`
- `docs/ROADMAP.md`
- `docs/SOURCES.md`
- `docs/TESTING.md`
- `docs/TROUBLESHOOTING.md`
- `examples/swofty_demo.rs`
- `src/app/mod.rs`
- `src/app/panel.rs`
- `src/bin/race-intelligence.rs`
- `src/intelligence/acquisition.rs`
- `src/intelligence/analysis.rs`
- `src/intelligence/mod.rs`
- `src/intelligence/raw_replay.rs`
- `src/intelligence/recorder_control.rs`
- `src/intelligence/recording.rs`
- `src/intelligence/segmented.rs`
- `src/intelligence/validation.rs`
- `src/lib.rs`
- `src/main.rs`
- `src/runtime.rs`
- `src/telemetry/protocol.rs`
- `src/telemetry/sources/mapping.rs`
- `src/telemetry/sources/mod.rs`
- `src/telemetry/sources/reader_diagnostics.rs`
- `src/telemetry/sources/swofty.rs`
- `src/telemetry/state.rs`
- `tests/fixtures/swofty-live-v1-sdk9.bin`
- `tests/foundation.rs`
- `tests/protocol.rs`
- `tests/telemetry_sources.rs`


I documenti storici v7, gate e launcher precedenti non sono stati riscritti.
La fixture SDK 9 è nuova; la fixture SDK7 originale resta intatta.

## Prove reali ancora necessarie

Segui il [piano minimo v7.1](RIE_V7_1_REAL_WORLD_TEST_PLAN.md): **Test0 senza
giri**, quindi due giri Mixed soltanto con Live disponibile, FLBK mirato Canada
ed export A/B breve. Non ripetere indiscriminatamente tutte le sessioni già
riuscite. Riprendi poi le sole prove aperte del piano precedente.

Le conferme v7 di quattro giri puliti A/B, pause, tre FLBK di B e72069 ms di
B2 restano evidenze storiche, preservate dai replay. Non sono `VERIFIED_REAL`
della v7.1. Cold start/giri Swofty-only, transizioni, Automatic in gioco,
interruzioni, online UDP, endurance, modded e prestazioni reali restano da
valutare nel loro contesto. Capacità non esposte dal provider restano mancanti.

[Gate formale](RIE_V7_1_VALIDATION_GATE.json): locale completato, gate reale
chiuso, Fase2 non autorizzata. Nessun coach, cloud o AI generativa implementato.
