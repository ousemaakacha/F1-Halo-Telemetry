# RIE v7.3 — V6-C: strumentazione diagnostica minima

Data: **13 dicembre 2026**, Europe/Rome. Branch **feature/swofty-telemetry**.

## 1. Baseline originale e perimetro

**Candidata diagnostica pronta per una prova reale controllata; V6-C storico
PARTIAL, Validation Gate globale CLOSED, Fase 2 CLOSED.** La nuova osservabilità
non certifica retroattivamente una riconnessione che non è stata tracciata.
Il Disabled volontario successivo del pilota resta un chiarimento acquisito.

Baseline validata: `rie-07bcea3df586-0.2.0-a50540438087317f-release`, app 0.2.0,
algoritmo `rie-deterministic-7.3`, schema Frame 2, test_sources=false.
HEAD di lavoro `36e033e9e8cc6ea0a0821e48d8c03fecc0762136`, senza commit/push.
Prima delle modifiche risultavano PROJECT_STATUS modificato e tre audit non
tracciati, relativi a V6-B, certificazione V6-C e readiness. Sono stati conservati.

Verificati prima dell'intervento **948 file originali**, inclusi **323 file exports**,
dataset protetti, configurazioni, audit precedenti e binari. I tre SHA-256
validati corrispondevano al gate. La conservazione finale è documentata in
[preservation-final.json](../.cache/rie-v7-3-v6c-diagnostics-20261213/preservation-final.json).
Le sole modifiche a originali sono cinque sorgenti/benchmark e la sezione
corrente di PROJECT_STATUS; gli altri **942 originali** restano identici anche
per dimensione, mtime e identità del file. Nessuna cancellazione o migrazione.

Fonti obbligatorie lette: [audit di osservabilità](RIE_V7_3_V6C_OBSERVABILITY_READINESS_AUDIT.md),
[certificazione e chiarimento](RIE_V7_3_V6C_AUTOMATIC_GATEWAY_RESTART_CERTIFICATION.md),
[Validation Progress](RIE_V7_3_VALIDATION_PROGRESS.md),
[piano reale](RIE_V7_3_REAL_WORLD_TEST_PLAN.md),
[stabilizzazione](RIE_STABILIZATION_GATE.json), [PROJECT_STATUS](PROJECT_STATUS.md),
[DATASET_GUIDE](DATASET_GUIDE.md), [ARCHITECTURE](ARCHITECTURE.md), [RIE_DESIGN](RIE_DESIGN.md).
Le certificazioni, i registri Protected e gli snapshot dei gate non sono modificati.

## 2. File sorgente modificati

| File | Modifica |
| --- | --- |
| [recorder_control.rs](../src/intelligence/recorder_control.rs) | Proiezione completa della chiave, provenienza delle osservazioni, ultima valutazione esistente del lifecycle, contatori Start/catture, snapshot runtime al nuovo export; quattro test nuovi |
| [intelligence/mod.rs](../src/intelligence/mod.rs) | Passaggio del flag analitico esistente e collegamento della diagnostica UDP condivisa |
| [udp/mod.rs](../src/udp/mod.rs) | Observer sul receiver esistente, accettazione derivata dal contatore parser, tick durante silenzio, reset solo osservato; un test nuovo su socket loopback |
| [udp/diagnostics.rs](../src/udp/diagnostics.rs) | Nuovo observer bounded e otto test temporali/di buffer |
| [benches/sources.rs](../benches/sources.rs) | Costo di receipt, polling e transizioni della diagnostica |
| [benches/intelligence_allocations.rs](../benches/intelligence_allocations.rs) | Contabilità delle allocazioni su 100.000 receipt e poll diagnostici |

Nessuna nuova dipendenza, modifica Cargo, nuovo thread, modifica UI, hotfix
alla policy, parsing, normalizzazione, motore o schema Frame. Nessun intervento
su source epoch, pause/flashback, riarmo, riferimenti, HUD, gateway o porte.

## 3. Descrizione tecnica

Il Recorder riceve il medesimo snapshot **analitico** già utilizzato per Signal
e lifecycle. La sequenza cresce su ogni osservazione realmente elaborata dal
worker RIE, anche a recorder fermo. Restano distinti il timestamp della
pubblicazione, il momento di elaborazione e l'Instant EA originale opzionale.

`new_ea_receipt` deriva dal cambiamento di last_packet/accepted osservato,
non dall'ora dell'export o da una diversa chiave. `analytical_ingest_requested`
conserva il flag esistente della pubblicazione: una ripubblicazione senza
nuovo input al motore è distinta da un'invalidazione che richiede analisi
pur riutilizzando l'ultimo contesto EA. `observation_kind` distingue
NewEaPacket, RepublishedSnapshot, RepeatedEaContext, CachedSignal,
LiveObservation e Unavailable. Un nuovo pacchetto può essere già cached quando
un worker in ritardo lo osserva: kind e new_ea_receipt restano indipendenti.

Il receiver mantiene una traccia UDP propria, senza inviare eventi per frame
al journal comandi. I tick osservano il silenzio sul thread esistente e non
chiamano publish/normalize/Engine. Il journal originale resta bounded a 128 eventi.

## 4. Schema dei metadati esportati

Nuovo campo top-level **opzionale** `runtime_diagnostics`, versione propria 1.
Questa descrizione è uno schema, non una nuova evidenza di guida reale.

| Percorso | Contenuto |
| --- | --- |
| `runtime_diagnostics.scope` | `current_runtime_at_export_not_historical_capture` |
| `.observed`, `.build` | Momento di lettura e identità della candidata che esporta |
| `.recorder.applied_mode`, `.phase`, `.automatic_suspended`, `.selected_capture_id` | Stato corrente applicato e dataset selezionato |
| `.recorder.current_signal.key` | `{source_epoch, session_uid, session_generation, live_source}`, oppure null |
| `.recorder.current_signal` | Sequenza, observed/processed monotonic_us, kind, flag receipt/ripubblicazione/analisi, Instant EA originale, età, validità, freschezza, pausa/fine/provider restart |
| `.recorder.blocked_key`, `.explicit_block`, `.explicit_block_key`, `.active_capture_key` | Chiavi interne proiettate direttamente, senza ricostruzioni dall'HUD |
| `.recorder.last_lifecycle_evaluation` | Sequenza valutazioni, evaluated timestamp, observation_sequence, chiave realmente letta, validità all'osservazione, età, blocco prima della valutazione |
| `.recorder.captures_opened`, `.lifecycle_start_attempts` | Totali monotoni nella vita del servizio, utili per confrontare due export |
| `.recorder.analysis_queue_dropped_inputs` | Contatore esistente di input persi; non prova completezza di ogni polling non analitico |
| `.udp` | Missing/Ready/Stale, epoch, received/accepted, counters parser, ultimo accepted, età, deadline, ultimo gap, contatori transizioni/reset/eventi/espulsioni e buffer ordinato |
| `.udp.published`, `.publication_age_us`, `.publication_skips` | Datazione esplicita della pubblicazione UDP condivisa; un export non la rende fresca |
| `recorder_commands` | Journal corrente originale, incluso il comando Export consegnato al worker |

## 5. Provenienza e freschezza dei timestamp

Tutti i monotonic_us condividono l'origine Instant del worker RIE/Recorder.
Gli Unix ms vengono campionati all'osservazione e servono alla correlazione;
ordine e durate dipendono da Instant, non dall'orologio civile.
L'esportazione in microsecondi comporta troncamento inferiore a 1 us.

`ea_original_received_monotonic_us` deriva dall'Option last_packet dello
snapshot analitico EA supportato, non Demo e non Swofty-only. None resta null;
il fallback preesistente `last_packet.unwrap_or(now)` rimane una scelta della
policy ed è esposto separatamente come `policy_received_uses_observation_fallback`.
Un timestamp Live non viene presentato come ricezione EA.

`ea_age_us`, `ea_fresh_at_observation`, `ea_fresh_at_export`,
`cached_ea_at_export`, `session_age_us`, `session_fresh_at_export`,
`valid_at_observation` e `valid_at_export` esplicitano la differenza tra una
precedente validità e una freschezza attuale. Sono metadati, non nuove condizioni
del lifecycle. FAST_TTL resta **500 ms**; DAMAGE_TTL resta **2 s**.

Per un accepted UDP, `received.monotonic_us` è l'Instant originale di recv_from,
prima di parse/apply. `received.unix_ms` è intenzionalmente null: non era stato
campionato allora. `accepted_observed` data il momento successivo ad apply,
con monotono e Unix reali dell'osservazione. I timestamp Ready/Stale sono
osservazioni effettive e non vengono retrodatati alla deadline teorica.

## 6. Chiave corrente, bloccata e valutata

La tupla privata `SessionKey(u64,u64,u64,bool)` e la sua equality sono invariate.
La proiezione nominata serializza ciascun campo senza cambiare la policy.
`blocked_key` ed `explicit_block_key` provengono direttamente da Disk.

La valutazione viene registrata solo quando il lifecycle Automatic **esistente**
legge effettivamente un Signal, prima dei controlli di blocco. Un ritorno perché
sospeso conta comunque come valutazione del segnale; Manual/Disabled o assenza
di Signal non producono una falsa valutazione. Una nuova osservazione può avere
sequence maggiore dell'ultima valutata. L'export non chiama lifecycle e non
aggiorna artificialmente tale evidenza. La sola valid_at_observation non attesta
che il segnale sia ancora fresco al momento della valutazione/esportazione.

## 7. Definizione del gap UDP

`accepted_to_accepted_us = first_accepted_after.received.monotonic_us -
last_accepted_before.received.monotonic_us`. Duplicati, riordinati, malformed,
unsupported o sola attività Live/Official non chiudono il gap.
L'accettazione proviene dall'incremento reale di TelemetryState.counters.accepted
dopo apply; il bool changed non viene usato come prova di accepted.

Il gap conserva separatamente ultimo accepted, deadline `last + 500 ms`,
Stale osservato, primo accepted al ritorno e Ready osservato. Ready vale fino
a età <= FAST_TTL, Stale oltre FAST_TTL, con confronto Instant non troncato.
Non si assume che 3–5 s di processo gateway fermo equivalgano al gap accepted.

I pacchetti conservano packet ID, frame/overall_frame, session_time finito,
format, UID nonzero opzionale, source_epoch/generation e contatori parser.
`same_session` confronta epoch/UID/generation dei due endpoint; un relay
riavviato non incrementa epoch. Un reset acquisizione già esistente viene
soltanto osservato, entra come SourceReset e cancella gli endpoint correnti,
senza inventare un gap tra epoch. Gli eventi precedenti restano nel buffer.

Ring di **32 eventi**, con event_count, transition_count, session_reset_count,
evicted_events, sequenze ordinate e ultimo gap. I contatori lifetime received e
accepted restano separati dai contatori parser relativi all'epoch. UID zero
rimane indisponibile. SessionReset documenta un cambio osservato di identità,
non attribuisce una causa al gateway.

## 8. Export Saved e compatibilità

Export session report conserva nome nuovo e create_new. Dal Saved rilegge e
verifica il dataset selezionato con gli stessi controlli di ID, manifest,
diagnostica verificata, spazio, budget, lock ed errori. Aggiunge un nuovo
runtime_diagnostics e il journal attuale. Non avvia catture, non riarma la
sessione e non riscrive report precedenti o Protected.

Analysis, acquisition, acquisition_window, capture, capture_identity e
analysis_build rimangono i dati **storici** del run, non dati del nuovo export.
Il blocco runtime ha la sua identità build corrente. `.f1rie`, manifest,
run e sidecar restano immutati. I vecchi report privi del campo continuano a
essere validi; lettori dei campi storici ignorano l'estensione opzionale.
Non viene introdotto un cambiamento dello schema Frame 2.

## 9. Risultati dei test Rust

**427 PASS, 0 FAIL, 0 ignored, 1 filtered** nella suite finale con test-sources,
thread seriali. Dei 415 test precedenti ne sono eseguiti 414, più **13 nuovi**.
Il solo test `packaged_cli_reads_its_config_and_forwards_without_the_halo_process`
è escluso perché avvia l'EXE gateway, vietato dalla richiesta. I restanti test
gateway su loopback in-process passano; il modulo gateway rimane invariato.
Non si presenta il test escluso come PASS.

Formatting, check all-targets, Clippy all-targets/all-features `-D warnings`,
release isolata e quattro benchmark pertinenti: **PASS**. Serie mirata finale:
**16 PASS / 0 FAIL**, comprendente i tredici nuovi e tre controlli preesistenti.
Comandi, exit code, tempi UTC, log e TEMP/TMP sono conservati nelle
[ricevute QA](../.cache/rie-v7-3-v6c-diagnostics-20261213/qa-summary.json).
Tutti gli output temporanei e delle prove sintetiche restano nella nuova .cache.

| Requisiti della richiesta | Evidenza automatica |
| --- | --- |
| 1, 3, 4: chiave completa, cached/fresco, nuova osservazione/ripubblicazione | diagnostic_signal_preserves_complete_key_and_original_ea_receive_time; caso aggiuntivo di receipt già stale e contesto Live/Option mancante |
| 2, 9: blocco Saved e nessun nuovo Start sulla stessa chiave | diagnostic_saved_exports_refresh_runtime_and_journal_preserving_protected_history; explicit_automatic_stop_and_hotkey_cover_udp_swofty_mixed_pause_and_no_new_frames |
| 5: valutazione reale, export senza lifecycle extra | diagnostic_export_tracks_actual_evaluation_without_running_extra_lifecycle |
| 6, 7: Ready/Stale/Ready, gap accepted, clock distinti | Otto test udp::diagnostics e receiver_diagnostics_observe_silence_rejections_and_return_without_synthetic_frames |
| 8: epoch invariata con solo ritorno relay | Stessa identità nei due endpoint del test temporale e del test socket reale sintetico |
| 10: riarmo soltanto secondo regole esistenti | Test preesistenti Stop UDP/Swofty/Mixed/provider restart, automatic_start_end_and_new_session_use_distinct_recordings, temporary_disconnect_pause_and_flashback_keep_the_current_recording, long_disconnect_finalizes_and_resume_or_restart_starts_a_new_file |
| 11–14: nuovo Saved export, journal corrente, storia e Protected invariati | Test Saved su cattura sintetica temporanea protetta, confronto byte per byte di tutti i file preesistenti e comparison analysis/acquisition/ID/build |
| 15: report vecchi e campo opzionale | Stesso test Saved: rimozione dell'estensione e deserializzazione con lettore storico dei campi selezionati |

Tentativi intermedi conservati: un primo check aveva un import errato,
corretto; il primo test socket presumeva che un'invalidazione parser non
producesse osservazioni analitiche. L'aspettativa era errata per il codice
preesistente. Il test ora isola la finestra di solo silenzio dopo tali
invalidazioni. Nessuna modifica al motore è stata fatta per farlo passare.

## 10. Replay deterministici storici

**56 PASS / 0 FAIL; zero differenze nell'intero oggetto analysis**, senza
escludere versioni o campi. Sono i 41 casi storici normalizzati/raw già
referenziati dalla release v7.3, sette catture reali storiche del PID 8384,
sette catture recenti dei PID 14764/14436/4024/15624 e il raw reparse V6-C.
Le otto nuove baseline sono ottenute con la CLI validata originale; gli altri
confronti usano gli output v7.3 già conservati. Sono replay, non nuove guide.

Confrontati anche completezza, recovery/footer, raw, loss/context marker,
header, manifest, identità e contatori parser quando presenti. Le differenze
raw/normalizzato storiche di V6-C rimangono: si confronta prima/dopo **nella
stessa modalità**, senza rendere artificialmente uguali due percorsi diversi.
[Risultati completi](../.cache/rie-v7-3-v6c-diagnostics-20261213/replays/results.json).

## 11. Confronti prima/dopo e non regressione

**124 dei 129 input originali compilati invariati**, cinque modificati e un
nuovo file: mappa finale di 130 input, SHA-256
`10080b97789fe0c34ef379b5fb3748135292cfd5239f8c54152053fe2e53a016`.
I confronti testuali verificano che Signal e lifecycle originali, rimossa la
sola assegnazione diagnostica, siano identici. Anche i controlli dell'export
restano identici dopo la rimozione della sola aggiunta runtime.
[Controlli e mappa](../.cache/rie-v7-3-v6c-diagnostics-20261213/static-checks.json).

Parser, TelemetryState, SourceManager, adapter, Frame, motore e storage
mantengono hash originali. Nessun nuovo bug o regressione dimostrato dai
controlli eseguiti; questa conclusione non estende la validazione al gioco.

## 12. Prestazioni e rischi sul percorso UDP

Benchmark sources confrontato in sequenza prima/dopo, senza replay concorrenti.
Ogni caso usa 20.000 campioni; tempi CPU sintetici, non garanzie realtime.

| Caso | Media ns | P95 ns | P99 ns |
| --- | ---: | ---: | ---: |
| udp_diagnostics_accepted | 86.5 | 100 | 100 |
| udp_diagnostics_silence_poll | 49.4 | 100 | 100 |
| udp_diagnostics_gap_transitions | 695.0 | 800 | 900 |

| Percorso sorgenti esistente | Media baseline ns | Media candidata ns | Variazione |
| --- | ---: | ---: | ---: |
| parse_official | 24.3 | 24.6 | +1.2% |
| parse_live | 345.9 | 326.4 | -5.6% |
| normalize_live | 260.9 | 268.2 | +2.8% |
| udp_only_hud_and_analysis | 522.8 | 590.8 | +13.0% |
| mixed_hud_and_analysis | 831.0 | 879.7 | +5.9% |

Il +13,0% iniziale sul percorso UDP ha motivato altre sei esecuzioni per
binario, alternando l'ordine baseline/candidata e conservando tutti i risultati.
Le mediane delle medie sono 493,65/504,40 ns per UDP (+2,18%; intervalli
492,5–531,4 / 503,0–534,4 ns) e 854,90/838,65 ns per Mixed (-1,90%).
Il sorgente di questi percorsi resta invariato; non si attribuisce al nuovo
observer una differenza causale che la misura non isola. Il primo risultato
rimane nella tabella e nei log.
[Ripetizioni complete](../.cache/rie-v7-3-v6c-diagnostics-20261213/benchmark-balanced.json).

Variazioni di una misura locale, senza una soglia di regressione prestabilita:
non costituiscono una prova statistica di assenza di regressioni prestazionali.
Il benchmark allocations verifica **0 chiamate / 0 byte / 0 live / 0 peak**
su 100.000 receipt più poll diagnostici. Engine, report e serializzazione
mantengono identici conteggi di allocazioni rispetto al benchmark originale.
[Confronto completo](../.cache/rie-v7-3-v6c-diagnostics-20261213/benchmark-comparison.json).
Anche recording e intelligence passano: rotazione 17 segmenti, simulazione
16.020 frame, Stop/Save/verify e pipeline raw/normalizzata verificati.

Il percorso caldo non esegue I/O disco, allocazioni o lock bloccanti nuovi.
Un buffer locale fisso conserva gli eventi anche se il try_lock di pubblicazione
fallisce; publication_skips e l'età pubblicata rendono visibile il ritardo.
La copia condivisa avviene sulle transizioni o circa ogni 16 ms; il reader
copia il buffer sotto lock e costruisce il Vec/serializza dopo averlo rilasciato.
Nessun nuovo thread. L'export scrive solo sul worker recorder già esistente.

Durante silenzio l'osservazione dipende dalla pianificazione e dal timeout socket
esistente di 50 ms o dai poll Live; non è una garanzia realtime di 500 ms esatti.
La deadline teorica resta separata dall'ora osservata. In caso di contesa si
conservano gli eventi locali fino alla capienza; le espulsioni sono esplicite.
CPU sintetica e heap Rust non misurano FPS, latenza di rete/ottica, memoria
OS/COM/GPU o comportamento in gioco. Questi limiti restano aperti.

## 13. Build candidata isolata

Build ID **`rie-36e033e9e8cc-0.2.0-64b66b41be7078a3-release`**, GNU x86_64-pc-windows-gnu, release, dirty=true,
app 0.2.0, algoritmo rie-deterministic-7.3, Frame 2, test_sources=false.
L'identità distinta è generata dal meccanismo build.rs esistente e dalla
mappa dei sorgenti; build.rs non è stato modificato.

Directory: `.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/`.

| Binario candidato | SHA-256 |
| --- | --- |
| [f1-halo-telemetry.exe](../.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/f1-halo-telemetry.exe) | `4f195366017f9e454d0f5b707df2954e57199061aa4537200041a64f40f72a7b` |
| [race-intelligence.exe](../.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/race-intelligence.exe) | `194a4619dc2dcf78816969d2d16ce36e36da1f4823838d920f85d4b227277f21` |
| [f1-telemetry-gateway.exe](../.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/f1-telemetry-gateway.exe) | `cab7066c84e6bcf09b5130207051c52d9bb5ce66b9a348d4ff72673228592730` |

[Build-info e dimensioni](../.cache/rie-v7-3-v6c-diagnostics-20261213/candidate-build.json).
Il gateway è soltanto prodotto dalla build ordinaria; non è stato modificato,
distribuito o avviato. Gli SHA della release validata restano rispettivamente:

- Halo: `690568e9fc7d0421db30f32241fb099d83ec18e8f2ec6f0ab3fd5fbcccf2f22c`.
- CLI: `153ca90478435f9b85a669bc0d107641c7cd673a11639653ca275aa15a5c5a10`.
- Gateway: `43354dce585607bc945cbc794779c57572801e6a7dc3fd36b14a93f46c39d7ed`.

Nessuna sostituzione del binario del pilota, distribuzione, avvio/riavvio dei
programmi in uso o cattura reale. Eseguite soltanto CLI headless di verifica,
test Rust e benchmark sintetici. Nessuna modifica di settings/gateway/porte.

## 14. Limiti ancora aperti

La strumentazione non recupera eventi passati non conservati. I timestamp
della riconnessione storica restano sconosciuti. V6-C non diventa PASS.
I metadati sono asincroni: controllare publication_age_us, osservazione/evaluation
sequence, età EA e contatori. Un vecchio stato Ready pubblicato non equivale
a Ready osservato ora; una key uguale con EA stale non dimostra un ritorno EA.

Ring 32, journal 128, restart del processo e ritardi di osservazione limitano
la copertura. Eventi espulsi/omessi, chiavi null o UID zero richiedono evidenze
aggiuntive; non vengono convertiti automaticamente in PASS. I contatori sono
lifetime del servizio, non un inventario persistente di tutti i file.
Il test CLI gateway escluso e l'assenza di una prova reale della candidata
sono dichiarati, non nascosti dai test sintetici.

## 15. Procedura esatta per il futuro V6-C

Procedura futura, **non eseguita** in questo intervento. Usare manualmente la
candidata identificata al §13, senza sostituire automaticamente la validata.

1. Verificare Build ID/SHA e impostazione Automatic applicata. Non cambiare
   sorgente, mode o acquisizione nel corso della prova. Entrare in una vera
   sessione EA con UID nonzero e clock/frame in avanzamento; non usare Live
   o Official come conferma UDP.
2. Attendere Start Automatic e identificare il Capture ID. Eseguire Stop & Save,
   attendere Saved/verified e Automatic suspended. Fare **Export E0**, nuovo
   nome, stesso ID, finalized=true. Conservare file, percorso e hash.
3. In E0 verificare mode Automatic, phase Saved, suspended/explicit_block=true,
   chiave corrente/bloccata completa e uguale, campo live_source=false,
   chiave realmente valutata e sequenza. Annotare captures_opened e
   lifecycle_start_attempts, ultimo accepted EA e journal con anchor Saved.
4. Interrompere manualmente solo il relay gateway, senza Reset o restart RIE.
   Aspettare UDP Stale oltre la deadline di 500 ms. Mentre il gateway resta
   fermo per la finestra prevista di 3–5 s, fare **Export E1** da Saved.
   Controllare transizione osservata, ultimo accepted, deadline e age crescente.
   L'esportazione non deve modificare il Capture ID o avviare un nuovo Start.
5. Ripristinare manualmente solo il gateway. Attendere nel receiver un nuovo
   accepted EA e UDP Ready. Aspettare che il worker analitico e il lifecycle
   abbiano osservato tale ritorno; fare **Export E2** da Saved, senza Start.
6. In E2 richiedere accepted aumentato, primo accepted dopo il gap con
   frame/session_time EA in avanzamento, Ready recente, endpoint prima/dopo e
   gap accepted-to-accepted. Verificare transizioni Ready/Stale/Ready ordinate,
   evicted_events=0 e pubblicazione recente: received da solo non basta.
7. Confrontare tutti i quattro campi della SessionKey E0/E2, blocked ed explicit
   block; richiedere chiave post-rientro fresca, EA age <=500 ms e ultima
   valutazione riferita alla nuova observation_sequence, con timestamp dopo
   il ritorno EA. Se è ancora la sequenza precedente, attendere un normale
   ciclo esistente e fare un ulteriore export; non provocare lifecycle/Reset.
8. Richiedere mode Automatic, Saved/verified e sospensione ancora presenti;
   stesso Capture ID, captures_opened e lifecycle_start_attempts invariati.
   Controllare journal aggiornato fino alla consegna del nuovo Export, anchor
   Saved e assenza di Start Lifecycle/Capture opened nell'intera finestra,
   omitted_events=0 oppure copertura sovrapposta dimostrata. Verificare anche
   inventario degli ID persistiti, integrità/replay e hash degli originali.
9. Conservare E0/E1/E2 e i rispettivi orari. Valutare i criteri A–G sulla nuova
   prova e sulla build candidata, mantenendo distinti testimonianza, UI e log.
   Soltanto dopo la raccolta finale il pilota può cambiare volontariamente mode:
   il Disabled successivo già chiarito non è un difetto da riaprire.

Se mancano freschezza, valutazione, endpoint accepted, copertura o identità,
conservare PARTIAL/INCONCLUSIVE motivato. Non inventare l'orario di rientro e
non usare una nuova data dell'export come prova di ricezione.

## 16. Decisione finale

**READY_FOR_CONTROLLED_REAL_V6C**, con le limitazioni dei §§12 e 14.
È una candidata diagnostica isolata, non una nuova release certificata.
La prova reale è **NOT_TESTED**. V6-C storico **PARTIAL**; Stop & Save e
replay/integrità/protezione restano PASS nei rispettivi perimetri.
Validation Gate globale e Fase 2 Driving Coach rimangono **CLOSED**.

Un solo prossimo passo prioritario: **eseguire il V6-C controllato sulla
candidata, conservando i nuovi export E0/E1/E2 e i criteri del §15**.
