# RIE v7.3 — V6-C Final Diagnostic Evidence e auto-export

Audit del 18 dicembre 2026. **D INCONCLUSIVE. V6-C complessivo PARTIAL.**
Validation Gate globale **CLOSED**. Fase 2 **CLOSED**.

## 1. Esito e causa della lacuna osservativa

I quattro report originali sono presenti nell'archivio effettivo
`.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/`.
F2 documenta nuovi accepted EA dopo il ritorno UDP, una valutazione reale
della nuova osservazione e la stessa SessionKey bloccata. Non documenta una
valutazione fresca: `signal_age_us=1402717`, superiore a FAST_TTL 500000 us.
Anche l'EA all'export ha età 1436231 us. `valid_at_observation=true` non
sostituisce il controllo dell'età.

Il pilota dichiara che F1 25 va in pausa con Alt+Tab e può interrompere UDP.
Questo spiega la difficoltà del passaggio dal gioco al pulsante Export:
l'azione necessaria per esportare può rendere vecchia l'evidenza da misurare.
I report non contengono una traccia indipendente del focus OS o dei comandi
al gateway. La pausa è una spiegazione coerente con la testimonianza; non
si attribuisce automaticamente Stale a un difetto del relay o del Recorder.
Gli orari dei comandi gateway e dell'Alt+Tab restano non dimostrati.

La Fase A è stata completata in sola lettura prima delle modifiche software.
I criteri storici non sono stati riscritti. Le soglie e la congiunzione del
[protocollo precedente, §7](RIE_V7_3_V6C_PROTECTION_AND_FINAL_TEST_READINESS.md#7-condizioni-oggettive-per-dichiarare-v6-c-pass)
restano il riferimento per i report già raccolti.

## 2. Identità e audit F0/F0b/F1/F2

Tutti i report: build `rie-c7f03e870605-0.2.0-e27cd52c15d8a4a6-release`,
PID 15896, algoritmo `rie-deterministic-7.3`, Frame 2, test-sources=false.
Capture ID **`18f2694d1700d7cc-3e18`**. SessionKey completa, letta come u64
senza arrotondamenti:

```text
source_epoch=0
session_uid=12303570368559060834
session_generation=2
live_source=false
```

In tutti: Automatic applicato, Saved, automatic_suspended=true,
explicit_block=true, captures_opened=1, lifecycle_start_attempts=1,
analysis_queue_dropped_inputs=0. Chiavi current, blocked, explicit,
last_lifecycle_evaluation e blocked_key_before coincidenti.

Orari del 18/12/2026, CET (UTC+01:00), ricavati dai campi Unix originali.
I nomi file non sono usati al posto del timestamp osservato.

| Report originale | Export CET | UDP | Accepted cumulativi / all'osservazione | EA age all'export (us) | Ultima valutazione: sequence / observation_sequence | Signal age alla valutazione (us) | EA fresco all'export |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F0 `sessione-1797615005925-15896-1.report.json` | 18:30:05.926 | Stale | 6588 / 6588 | 7236069 | 29619 / 7094 | 7204009 | false |
| F0b `sessione-1797615139809-15896-2.report.json` | 18:32:19.809 | Ready | 20594 / 20594 | 169169 | 33898 / 21231 | 135863 | true |
| F1 `sessione-1797615196623-15896-3.report.json` | 18:33:16.624 | Stale | 20594 / 20594 | 56988549 | 35705 / 21288 | 56955705 | false |
| F2 `sessione-1797615288863-15896-4.report.json` | 18:34:48.863 | Stale | 23190 / 23190 | 1436231 | 38644 / 23975 | 1402717 | false |

F0b è una prova positiva di una finestra fresca dopo precedenti ritorni UDP:
ultimo Ready osservato a 648072003 us, valutazione a 651476365 us,
EA originale a 651340501 us. Non viene scartato né chiamato anomalia.
È però anteriore a F1: non dimostra la finestra fresca dopo la successiva
interruzione F1 della sequenza controllata. F0 era già Stale; F0b fornisce
la baseline fresca che mancava in F0. Non si rietichetta retroattivamente
F0b come F2 per chiudere quella sequenza.

### Cronologia verificabile dopo Saved

- Stop #3, origine Hotkey: richiesto a 512124189 us.
  Saved verified completato a **512337182 us**, Unix **1797615000649**,
  **18:30:00.649 CET**; latenza Stop 212993 us.
- F0b precede il Ready → Stale #14 a **651901374 us**,
  Unix **1797615140201**, **18:32:20.201 CET**. F1 conserva Stale e gli
  stessi 20594 accepted di F0b.
- Dopo F1: Stale → Ready #15 a **776061571 us**, Unix **1797615264350**,
  **18:34:24.350 CET**. Primo accepted originale a **776061566 us**,
  parser_accepted=20595. Gap accepted-to-accepted **124721065 us**.
- Nuovo Stale #16 a **778197297 us**, seguito da Ready #17 a
  **793520787 us**, Unix **1797615281808**, **18:34:41.808 CET**.
  Primo accepted originale a **793520783 us**, parser_accepted=21075;
  gap **15882374 us**. Le chiavi dei due lati dei gap coincidono.
- Stale #18 osservato a **799645505 us**, Unix **1797615287932**,
  **18:34:47.932 CET**; ultimo accepted originale a **799140357 us**.
- Ultima valutazione F2 a **800543075 us**, Unix **1797615288830**,
  **18:34:48.830 CET**, observation_sequence=23975. Ricostruzione della
  ricezione valutata: `800543075 - 1402717 = 799140358 us`, entro 1 us
  dall'EA originale. È la nuova osservazione post-ritorno, ma è vecchia
  oltre 500 ms. Snapshot export a **800576588 us**.

Da F1 a F2: **2596 accepted** e **2943 ricevuti** aggiuntivi. Nessun nuovo
Start Lifecycle/Capture opened dopo Saved nel journal. Le coperture dei
quattro journal sono prefissi esatti, con 19/27/35/39 eventi e
omitted_events=0. I ring conservano 6/13/14/18 eventi, evicted_events=0;
session_reset_count=1 invariato nella finestra. Non sono un log completo
di ogni valutazione lifecycle o di ogni pacchetto dopo Stop.

I timestamp Ready indicano l'osservazione del receiver, non il riavvio del
processo gateway. La ricezione originale ha solo stamp monotono: il relativo
Unix non viene inventato. I gap non sono la durata certificata del relay spento.

### Impronte dei report originali

| Report | SHA-256 |
| --- | --- |
| F0 | `d4963c97c49c2d38a156dbfbcafc9c8af528d54c5df172c2750a62aa7da4e334` |
| F0b | `26932e78ca026f3876652d064e3b3b0b9bc005cb0df259bc2652a7291afd1026` |
| F1 | `1ed75da1839c2f47cbc7211aea02b9b47bf5543a9748b98994d8e9e528e1fd34` |
| F2 | `2eb03edeb4599e0791e7bba78cce90f0da1df777c835a07fe14bba917bee02cb` |

## 3. Verdetto D e recuperabilità delle prove

**D INCONCLUSIVE, non FAIL.** Chiave invariata, nuovi accepted, valutazione
post-ritorno, blocco e assenza di Start/ID aggiuntivi sono dimostrati.
Manca la valutazione lifecycle effettivamente fresca nella finestra di
ritorno successiva a F1. Togliere il solo requisito ea_fresh_at_export
non colmerebbe la lacuna: anche la valutazione conservata in F2 è stale.

Il campo last_lifecycle_evaluation conserva soltanto l'ultima valutazione:
una valutazione precedente fresca può essere avvenuta, ma non è conservata.
La storia dei gap non ricostruisce quale segnale il lifecycle abbia
effettivamente valutato in quel momento. Journal e sidecar già disponibili
non forniscono quella prova mancante. Nessun PASS ricavato da un replay
sintetico, da elapsed stimati o dal solo flag valid.

Il processo originale PID 15896 risultava ancora vivo all'ispezione; erano
presenti anche F1_25.exe e il gateway. Il profilo su disco adesso indica
Disabled: non si presume che il contesto Automatic della prova sia ancora
recuperabile. Non si confonde il profilo successivo con la modalità Automatic
provata dai quattro export. Non sono stati inviati comandi al processo.
La nuova opzione non può essere inserita retroattivamente in un processo
già in esecuzione. La procedura futura usa quindi un nuovo processo isolato.
I log UI ancora attivi documentano successivamente session_count=5:
non sono un nuovo snapshot Recorder e non certificano la chiave corrente.

Il comando UI Export session report e il backend export esistevano già.
WM_COMMAND/REC_EXPORT ne richiama il percorso, ma richiede una richiesta
esterna e aggiorna normalmente il journal dei comandi. Non esistevano
un'opzione V6-C, un trigger condizionato a gap/nuovo accepted/lifecycle fresco
o una hotkey Export. Ctrl+Shift+R comanda Start/Stop, non Export.
`--intelligence-report` esporta alla chiusura: non garantisce la finestra.
Inoltrare ciclicamente comandi UI produrrebbe export fuori condizione e
nuove voci nel journal. Nessuna soluzione già disponibile soddisfaceva
l'acquisizione condizionata richiesta: è stata quindi eseguita la Fase B.

## 4. Automazione diagnostica implementata

Opt-in esplicito **`--v6c-auto-export <nuovo-reason-log.jsonl>`**, disattivato
nel normale launcher Latest e non persistito nelle preferenze. `--demo` è
incompatibile. Il nuovo launcher root **`Avvia-V6C-diagnostic.cmd`** legge
la selezione Latest e la avvia con questa opzione solo su richiesta del pilota.
Verifica hash di app/CLI, target/argomenti/working directory del collegamento,
profilo già esistente e capability CLI `v6c_foreground_auto_export_v1`.
Rifiuta un'app già aperta; non la termina. `-CheckOnly` non avvia né crea log.

Sul worker recorder, un osservatore legge lo stato **dopo la normale chiamata
lifecycle**. Non ne provoca altre e non invia Configure/Start/Stop/Export.
Riusa la verifica dei sidecar e il normale writer `.report.json`, incluse
identità, integrità, spazio archivio, lock e creazione esclusiva del file.

1. Attende Automatic, Saved verified, registrazione/finalizzazione ferme,
   sospensione e blocco esplicito; un solo Capture ID e contatori 1/1.
2. Conserva **F0** soltanto con UDP Ready, EA nuovo e fresco, sessione fresca,
   chiavi complete concordi e lifecycle realmente correlato e fresco dopo Saved.
3. Conserva **F1** osservando un evento reale Ready → Stale successivo a F0.
4. Attende il reale Stale → Ready corrispondente, con stessa chiave sui due
   lati del gap e accepted avanzato. Richiede un nuovo EA, receipt originale
   senza fallback, contatore coerente col receiver, observation_sequence
   effettivamente valutata e signal_age_us <=500000. Anche l'export deve
   essere fresco e Ready. La correlazione può attendere il normale ciclo
   successivo: non si aggiunge una valutazione artificiale.
5. Dopo caricamento dei report Saved e controllo spazio, **ricontrolla lo
   snapshot** prima della serializzazione. Se è divenuto stale, non esporta.
   Al successo produce un solo F2 e termina l'osservazione.

Un cambio di modalità, Capture ID, blocco, contatori, reset o perdita degli
eventi nella finestra interrompe l'osservatore. Non corregge o impedisce
le normali decisioni Automatic. Cached, republished, fallback o valutazione
vecchia non attivano questo export. Queste condizioni diagnostiche sono
conservative; un'attesa non costituisce un FAIL del Recorder.

Il report mantiene `analysis`, `capture`, identità, export,
`recorder_commands` e `runtime_diagnostics`. Aggiunge
**`v6c_diagnostic_export`** con origine esplicita, F0/F1 incorporati,
journal F0, anchor Saved, eventi Stale/Ready, chiavi e stamp originali.
F2 è lo snapshot corrente in runtime_diagnostics. I nuovi campi recorder
verified/recording/finalizing sono osservativi. Non cambia lo schema Frame 2.
`certification_verdict=not_assigned_requires_audit`: l'osservatore non certifica.

Il journal completo resta quello dei comandi reali fino allo snapshot finale.
Non viene inventato un comando Export UI accepted per il trigger automatico:
l'origine è `opt_in_recorder_worker_observer_no_command`. Le richieste Export
manuali conservano il percorso e il journal precedenti.

Motivi d'attesa/abort/errori vengono scritti in un **nuovo file** JSONL in
`builds/local/v6c-diagnostics/`, fuori dai dataset. Create-new, deduplicazione
dei motivi, massimo 128 cambi non terminali più l'esito terminale, conteggio
dei motivi omessi. Ogni voce include lo snapshot monotono e la causa.
Nessun file esistente viene sovrascritto; un errore diagnostico è esposto
come export_error. Nessun timer nuovo forza un segnale, un Ready o un PASS.

File interessati: recorder_control e nuovo modulo/test dell'osservatore,
parsing opzione app, capability build-info CLI, launcher e relativo script,
documentazione workflow. Funzioni begin/close/lifecycle/update invariate;
engine, algoritmo, parser, UDP, normalizzazione, gateway, SessionKey,
replay, storage e rendering UI conservano i sorgenti precedenti.

## 5. Verifiche e nuova build

**QA completa PASS, promozione Latest completata.** Workflow permanente
`Build.ps1 -Test -Bench` su un target nuovo, registrazione senza promozione,
controllo capability/identità/hash, quindi `Publish-Build.ps1` esplicito.
Prima della promozione il link era ancora byte-identico alla selezione UI.

| Controllo effettivamente eseguito | Esito |
| --- | --- |
| cargo fmt --check | PASS |
| cargo check --locked --all-targets | PASS |
| Suite completa con test-sources, un thread per i test Win32 | **442 PASS**, 0 falliti, ignorati o filtrati |
| Clippy --all-targets --all-features -D warnings | PASS |
| Release GNU ordinaria, test-sources=false | PASS |
| Benchmark intelligence, intelligence_allocations, recording, sources, parser, gateway, storage | **7/7 PASS** |
| CLI build-info offline, capability e corrispondenza ricevuta/binari | PASS |
| Launcher -CheckOnly, CMD/PowerShell 5.1, percorsi con spazi, target/working directory/config reali | PASS, nessun avvio |

Otto nuovi test: parsing opt-in e rifiuto demo; gap reale e correlazione;
cached/stale/fallback/segnale o valutazione vecchi; gap precedente a F0;
cambio contesto/ID/contatori o perdita eventi; copertura journal e anchor;
ricontrollo della freschezza dopo I/O; integrazione del recorder su una sola
cattura temporanea protetta. Quest'ultima verifica Saved/sospensione,
contatori 1/1, un solo report, journal identico e file originali
identici, incluso il registro Protected temporaneo. Il caso stale non esporta.
I timer e i dati sintetici dei test appartengono esclusivamente alle fixture.
Le misure benchmark non certificano FPS o comportamento reale in F1 25.

| Identità della candidata pubblicata | Valore |
| --- | --- |
| Build ID | **`rie-c7f03e870605-0.2.0-4a6d3c8fdd624843-release`** |
| Commit / working tree | `c7f03e8706057c237d9c8cc840f02caf961fe836`, dirty=true, nessun commit nuovo |
| Applicazione / algoritmo / Frame | 0.2.0 / rie-deterministic-7.3 / 2 |
| Target / test-sources | x86_64-pc-windows-gnu / false |
| EXE | `.cache/rie-v6c-foreground-20261218/candidate/target/release/f1-halo-telemetry.exe` |
| EXE SHA-256 | `489eaafb63d963b69200b2c8556ea40b0ada54aa077cd9ac7fd06e1176bbbb1b` |
| CLI SHA-256 | `72497d26a3a12cf71e51a538f96364c6788a57ace354947a1ea3e675c8f7f2d4` |
| Compilazione Release completata UTC | `2026-12-18T18:06:12.0308988Z` |
| Scopo | V6-C foreground diagnostic auto-export |
| Publication ID / promozione UTC | `51433692cf8d45c282b984b7c2321e6e` / `2026-12-18T18:08:52.0462467Z` |

Il target diretto del collegamento root è questo EXE. Working directory:
`.cache/rie-v7-3-v6c-diagnostics-20261213/target/release`.
Argomenti Latest normali: `--config` seguito dal percorso assoluto di
`builds/local/launch-profiles/ui-usability-20261214.settings.json`.
Il profilo e l'archivio assoluto `.../rie-v7-3-v6c-diagnostics-20261213/target/release/exports`
restano quelli precedenti; recording_mode su disco è Disabled. Nessuna
opzione diagnostica nel collegamento normale. `-CheckOnly` ha rilevato
l'istanza precedente PID 15896 senza invocare Start-Process.

Ricevuta completa accanto all'EXE: `f1-halo-telemetry.validation.json`.
Registro e cronologia in `builds/local/registry.json`. Rollback:
`Aggiorna-build-latest.cmd -Rollback`, oppure ripristino esplicito della
publication UI `27a672e803c243d6919b78d00feef73e` con `-RestorePublicationId`.
Nessun rollback eseguito sui dati reali. I vecchi EXE restano nelle directory
originali; un rollback a una build senza capability viene rifiutato dal solo
launcher diagnostico. La promozione non avvia l'applicazione.

Evidenze: [ricevuta QA](../.cache/rie-v6c-foreground-20261218/candidate/target/release/f1-halo-telemetry.validation.json),
[controllo candidata](../.cache/rie-v6c-foreground-20261218/candidate-verification.json),
[link e selezione dopo promozione](../.cache/rie-v6c-foreground-20261218/latest-readonly.json),
[CheckOnly senza avvio](../.cache/rie-v6c-foreground-20261218/launcher-check-only.json).

## 6. Conservazione e limiti

Baseline preventiva: **1007 file, 18309706352 byte**, con SHA-256, dimensioni,
mtime e identità filesystem. Include working tree preesistente, dataset e
Protected, gate/audit storici, profili, report ricevuti e build precedenti.
Le modifiche UI e al workflow già presenti vengono conservate.

Confronto finale: **998 originali identici** anche per dimensione, mtime e
identità filesystem; sette modifiche autorizzate a tre sorgenti Rust,
builds/README, sezione corrente PROJECT_STATUS, registro build e Latest.
Gli altri due file variati sono i log UI **attivi**
`builds/local/launch-profiles/session-events.jsonl` e
`session-events.previous.jsonl`. Tutte le loro voci sono del PID **15896**.
L'identità filesystem del log corrente iniziale coincide con quella del
previous finale: rotazione del processo preesistente, coerente con il limite
256 KiB dell'EventLog originale invariato. L'osservatore nuovo non è abilitato
in quel processo. Nessun ripristino o riscrittura di questi log da parte
dell'audit. Il controllo grezzo segnala le due variazioni, che non vengono
nascoste né attribuite ai dataset. Nessun'altra variazione inspiegata.

**Dataset, registri Protected, settings, build precedenti, audit storici e
gate invariati.** I 138 input della candidata sono identici durante/dopo QA;
begin/close/lifecycle/update e prefisso/cronologia PROJECT_STATUS conservati.
[Confronto grezzo](../.cache/rie-v6c-foreground-20261218/preservation-final.json),
[valutazione delle variazioni](../.cache/rie-v6c-foreground-20261218/preservation-assessment.json),
[evidenza rotazione log attivi](../.cache/rie-v6c-foreground-20261218/active-log-rotation-evidence.json).

Il nuovo dataset ha 6570 frame normalizzati e 7248 datagrammi raw: quantità
diverse, non perdite equivalenti. Manifest, run e diagnostics concordano su
capture complete=true, dropped_inputs=0 e sull'ID; diagnostics conserva
integrity_verified=true. Non è stato eseguito un nuovo replay su dati reali.
L'integrità/replay già certificati per il caso precedente restano storici.

Il registro Protected nell'archivio corretto contiene ancora
`18f11405a8b93900-4fd8`; questa protezione non viene attribuita al nuovo
`18f2694d1700d7cc-3e18`. Nessun Protect/Delete, cambio registro o migrazione.
Il G operativo del precedente caso rimane risolto nel suo perimetro;
l'assenza storica durante E0/E1/E2 non viene riscritta. La protezione di
un eventuale futuro nuovo caso richiederà verifica propria a fine prova.

Nessuna modifica a impostazioni del pilota, dataset, sidecar, manifest,
audit storici o snapshot del gate; nessun processo attivo interrotto,
nessun avvio F1/Halo/gateway, nessuna cattura reale, Reset, commit o push.
Sono eseguiti soltanto test con fixture temporanee e CLI build-info offline.
Il normale Latest eredita working directory e configurazione precedenti;
la promozione non modifica l'app già in esecuzione.

## 7. Procedura minima per il pilota

La prova reale **non è stata eseguita dall'auditor**. Nessuna ripetizione di
V6-A/V6-B, replay, giri completi o benchmark in gioco è richiesta.

1. A prova precedente conclusa, chiudere **normalmente** Halo. Avviare dalla
   root `Avvia-V6C-diagnostic.cmd`. Un'istanza già aperta viene segnalata,
   senza terminarla o aprirne una seconda. Il normale Latest da solo non
   abilita l'osservatore. Conservare il percorso del nuovo reason log.
2. Nel pannello Recorder scegliere **Automatic e Apply**, se necessario:
   il profilo attuale è Disabled. Controllare `Applied recorder: Automatic`,
   archivio diagnostico esistente e registrazione automatica nella stessa
   breve sessione EA, quando F1 25 è pronto per la prova. Non cambiare
   gateway, porte, cartella o acquisizione.
3. Tornare al gioco. Durante UDP corrente, premere **una volta Ctrl+Shift+R**
   per Stop & Save. Non ripremerlo, non usare Start o Reset. Lasciare
   proseguire per alcuni secondi il flusso EA nella stessa sessione: l'osservatore aspetta Saved
   verified/sospeso e raccoglie F0 fresco senza uscire dal gioco.
4. Eseguire soltanto la consueta breve interruzione/ripartenza manuale del
   relay richiesta dalla prova, con la configurazione precedente; annotare
   azioni e orari reali. Lo script diagnostico non controlla il gateway.
   Lasciare oltre 500 ms di silenzio reale perché F1 venga osservato.
   Gli eventuali passaggi alla console possono mettere in pausa F1 25:
   non confondere la loro durata col gap UDP o con la durata del relay fermo.
5. Dopo aver ripristinato il relay, riportare **F1 25 in foreground e
   riprendere la stessa sessione**, senza nuova sessione o Reset. Mantenere
   il normale flusso per alcuni secondi. **Non fare Alt+Tab per acquisire F2**:
   il report viene scritto automaticamente quando Ready, nuovo accepted e
   valutazione fresca coincidono. Non serve premere Export session report.
6. Solo dopo l'acquisizione, leggere l'esito nel log e il normale report
   nell'archivio. Una voce `export_written:<percorso>` identifica il file;
   in assenza, consegnare il reason log, senza dichiarare PASS o ripetere
   Start. Consegnare report, log, Capture ID e annotazioni sul relay.
   Nessun Protect aggiuntivo sui dataset precedenti.

F0/F1 sono incorporati nel nuovo F2 e registrati all'acquisizione: non
richiedono esportazioni manuali. Un'eventuale pausa successiva non modifica
lo snapshot già scritto. Il log indica perché una finestra non è stata
acquisita; non ricostruisce dati che non sono stati osservati.

## 8. Condizioni di chiusura e unico prossimo passo

D può diventare PASS soltanto dopo audit del **nuovo report reale**:
F0 fresco e Saved verificato, F1 Stale successivo, ritorno autentico Ready,
EA accepted post-ritorno, ricezione originale e lifecycle correlato con
età <=500000 us, EA/sessione freschi allo snapshot, chiavi complete
invariate, Automatic sospeso, nessun Start/ID aggiuntivo e journal completo.
Identità/integrità/protezione del nuovo caso vanno verificate nel proprio
archivio senza ereditare la certificazione di un altro Capture ID.
La relazione tra il gap osservato e l'intervento sul gateway resta distinta
dalle annotazioni manuali del pilota. Una fixture sintetica non chiude D.

**Unico prossimo passo prioritario:** il pilota raccoglie un nuovo F2 reale
con il launcher diagnostico opt-in, seguendo il §7 e mantenendo F1 25 in
foreground durante l'acquisizione automatica.

V6-C rimane **PARTIAL**, D **INCONCLUSIVE**. Validation Gate globale
**CLOSED**. Fase 2 **CLOSED**, anche dopo un eventuale futuro PASS V6-C.

Evidenze locali: [audit numerico dei quattro report](../.cache/rie-v6c-foreground-20261218/four-report-audit.json),
[baseline](../.cache/rie-v6c-foreground-20261218/preservation-before.json),
[input della candidata](../.cache/rie-v6c-foreground-20261218/source-content-map.json),
[log workflow](../.cache/rie-v6c-foreground-20261218/workflow.log).
