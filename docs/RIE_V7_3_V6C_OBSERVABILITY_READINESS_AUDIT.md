# RIE v7.3 — V6-C: audit di osservabilità e preparazione delle evidenze

Data: **13 dicembre 2026**, Europe/Rome. Branch: **feature/swofty-telemetry**.

## 1. Executive summary

**La release attuale non consente di chiudere tutti i criteri V6-C. Non è
opportuno ripetere ora la prova definitiva con gli stessi soli strumenti.**

I tre requisiti hanno disponibilità diversa:

- **UDP Ready/Stale/Ready con timestamp: PARTIAL.** Lo stato è visibile e alcuni
  eventi sono datati, ma non esiste una traccia completa garantita dei cambi
  UDP o dei timestamp dell'ultimo/primo pacchetto accettato dopo Stop.
- **SessionKey completa e fresca dopo il ripristino: UNAVAILABLE.** Esiste
  internamente nel segnale analitico del recorder, ma non viene serializzata.
- **Journal aggiornato dopo il ripristino: AVAILABLE, entro il buffer bounded.**
  Un **nuovo Export session report da Saved** allega il journal corrente.
  Non serve una nuova cattura, un cambio di mode o Reset acquisition.

Il terzo punto distingue una prova non raccolta da una funzionalità mancante:
il vecchio export non contiene eventi futuri; un nuovo export dello stesso
dataset può contenerli. La sua analysis/acquisition resta invece congelata.
Non occorre implementare un secondo sistema di journal.

La certificazione storica resta **V6-C PARTIAL**: Stop & Save, integrità,
replay e protezione sono PASS. Il Disabled volontario **dopo** il test è un
chiarimento acquisito, non un bug o un nuovo rilievo. **Validation Gate globale
CLOSED; Fase 2 CLOSED.** Nessun test reale o comando applicativo eseguito qui.

## 2. Stato attuale dell'osservabilità e metodo

Baseline: app **0.2.0**, algoritmo **rie-deterministic-7.3**, schema frame **2**,
build **rie-07bcea3df586-0.2.0-a50540438087317f-release**, senza test_sources.
L'ispezione del sorgente è collegata alla release tramite **129 input compilati
invariati** e SHA-256 dei tre EXE ufficiali uguali al gate validato. Non è stata
ricompilata o eseguita la CLI per questo audit.

Fonti lette integralmente: [certificazione V6-C e chiarimento del pilota](RIE_V7_3_V6C_AUTOMATIC_GATEWAY_RESTART_CERTIFICATION.md),
[Validation Progress](RIE_V7_3_VALIDATION_PROGRESS.md),
[piano reale](RIE_V7_3_REAL_WORLD_TEST_PLAN.md),
[gate di stabilizzazione](RIE_STABILIZATION_GATE.json),
[PROJECT_STATUS](PROJECT_STATUS.md), [DATASET_GUIDE](DATASET_GUIDE.md).
Il DATASET_GUIDE effettivo è sotto docs/, non nella radice. Il suo V6-C storico
Live-only è distinto da questo test Automatic/gateway.

Sono stati ispezionati parser/stato, pubblicazione UDP, gestione sorgenti,
Signal/lifecycle recorder, serializzazione Diagnostics, journal, export,
CLI, launcher e gateway. Sono state lette le prove già conservate; non sono
state interrogate le applicazioni attive o raccolte nuove schermate.
**30/30 controlli statici/documentali PASS**, con estratti, numeri di riga e
hash in [observability-evidence.json](../.cache/rie-v7-3-v6c-observability-readiness-20261213/observability-evidence.json).
Non sono test Rust né validazione reale della procedura proposta.

Le superfici attuali hanno scope diversi: UI/Diagnostics mostrano uno snapshot
HUD e uno stato recorder; session-events registra alcuni eventi UI/runtime;
il report salvato mantiene l'analisi della cattura; il nuovo export aggiorna
metadati export e journal. Nessuna di queste superfici esporta attualmente
la chiave completa del Signal analitico dopo Saved.

## 3. Analisi UDP

### Stato, ricezione e contatori

In [udp::receive_loop](../src/udp/mod.rs), al successo di recv_from viene letto
Instant::now e incrementato received. Il parser/stato applica separatamente
validazione, sequenza, duplicati e reset. In
[TelemetryState](../src/telemetry/state.rs), riga 838, l'accettazione ordinaria
aggiorna last_packet e accepted. **received non equivale ad accepted**:
anche datagrammi poi rifiutati possono incrementare il primo.

[SourceManager::fuse](../src/telemetry/sources/mod.rs), riga 634, calcola:

- Ready quando l'età di udp.last_packet è **al massimo 500 ms**, FAST_TTL.
- Stale quando last_packet esiste ma è più vecchio.
- Missing quando non esiste last_packet.

La pagina **Diagnostics** include preflight con `Requested AUTO · UDP Ready`,
`UDP Stale` o `UDP Waiting`. Il nome Waiting nella riga preflight rappresenta
FeedStatus::Missing. La barra generale `AUTO · SWOFTY`, `WAITING`, `LIVE` o
`STALE DATA` descrive invece il risultato HUD e non sostituisce quel campo UDP.

Official e Live hanno stati e contatori indipendenti. official_frames,
live_frames, SDK e live_reader.reconnections non misurano il ritorno EA UDP.
Il dominio analitico EA può essere conservato mentre l'HUD passa a Live.
I contatori di source switch e quelli di analysis switch hanno significati
distinti e non sono una lista datata di ogni cambiamento.

Per epoche/reset, Diagnostics espone source_epoch dello snapshot e i contatori
network.sessions/restarts/flashbacks. Receiver::source incrementa l'epoca al
reset/cambio sorgente; il riavvio del solo relay non lo chiama. session-events
non espone l'epoca, mentre acquisition del run la congela alla cattura.
restarts è una classificazione euristica di silenzio/contatori, non prova
di un riavvio fisico del gioco. Una generation può cambiare anche con UID
invariato: questi contatori non completano la chiave mancante.

### Timestamp e freschezza effettivamente disponibili

last_packet e l'Instant ricevuto al socket sono interni. **Non sono esportati
da Diagnostics o session-events come ultimo UDP accettato**, né vengono
conservati primo pacchetto di ritorno e gap nel recorder già Saved.
Le età lap/session/telemetry dell'HUD possono riferirsi a Live e non possono
essere sottratte dall'orario del log per inventare una ricezione EA.

Il preflight UI si aggiorna nel normale update_status, circa una volta al
secondo. Un video o una lettura UI datata può conservare lo **stato osservato**,
con risoluzione di campionamento, non l'istante esatto del pacchetto o del cambio.
Prima/dopo Ready occorre anche un incremento dei contatori **accepted** EA,
non soltanto received o un contatore Live. Il report della cattura salvata
non aggiorna questi contatori dopo Stop.

Limite statico ulteriore: il marker che genera telemetry_sources_changed è
**(sources.active, sources.official, sources.bridge)**, riga 1321 di
[app/mod.rs](../src/app/mod.rs); non include sources.udp. Un cambio UDP che
non cambia quel marker può non produrre alcuna riga nel log.
I log JSONL hanno unix_time_ms, PID e contatori, ma non una copertura continua.
Ruotano a **256 KiB**: preservare anche session-events.previous.jsonl.

Inoltre il ramo WouldBlock/TimedOut del receiver, riga 427, **non pubblica da
solo uno snapshot**. Con Live attivo esistono normali pubblicazioni periodiche;
senza ulteriori pubblicazioni il valore sources.udp nell'ultimo snapshot può
rimanere quello calcolato prima. Export diagnostics serializza tale snapshot,
non richiama SourceManager::fuse per ricalcolare Ready/Stale al momento del clic.
Questo è un limite statico di osservabilità; non è una nuova anomalia del
Recorder dimostrata nella prova del pilota.

Il gap effettivo al consumer va definito come intervallo fra ultimo e primo
UDP accettato, sullo stesso clock monotono. Non coincide necessariamente con
la durata del processo gateway fermo né con l'intervallo Stale visualizzato,
che dipende da TTL e aggiornamento della UI. La release non espone tutti
gli estremi per misurarlo dopo Stop: **UNAVAILABLE** nel perimetro richiesto.

### Gateway esistente

[Il gateway](../src/bin/f1-telemetry-gateway.rs) stampa ingresso, destinazioni
e riepiloghi di ricevuti/inviati/errori circa ogni **2 s**. Non scrive una
cattura, non decodifica l'UID, non stampa timestamp per pacchetto o stati RIE.
Gli invii indicano accettazione OS, non conferma del consumer.

Per un eventuale protocollo futuro la console può essere conservata con una
registrazione o redirezione esterna, senza cambiare il gateway. Un timestamp
aggiunto alla lettura di stdout data la riga, con possibile buffering, non il
datagramma. La traccia resta di supporto e non chiude SessionKey o gap RIE.
Non esistono opzioni --log, --capture o --journal nel gateway ispezionato.

Il comando documentato di avvio/ripristino è **`.\Avvia-gateway.cmd`**;
**Ctrl+C** nella sua console termina il processo. Qui non sono stati usati.
Il launcher preferisce un eventuale EXE nella radice, altrimenti target/release;
non seleziona automaticamente il gateway nella directory isolata RIE v7.3.
Il precedente audit ha rilevato un hash diverso per il gateway effettivo:
conservare percorso/hash della concreta istanza, senza attribuirgli l'identità
del diverso binario validato. Configurazione e porte restano quelle esistenti.

## 4. Analisi SessionKey

La tupla autorevole è **(source_epoch, session_uid, session_generation,
live_source)**. Non comprende player o timeline.

| Punto del codice | Responsabilità |
|---|---|
| recorder_control.rs:201–245, Signal::from_snapshot | Crea la chiave usando header, epoca, generation e analysis_active, con fallback ad active per live_source |
| recorder_control.rs:287, RecorderFeed::observe | Aggiorna il Signal sul worker RIE anche mentre il recorder non registra |
| intelligence/mod.rs:Input::Snapshot e udp::publish | Inoltrano al recorder lo snapshot **analitico**, separato da quello HUD |
| recorder_control.rs:Disk / Capture | Mantengono current.key, auto_key, blocked_key ed explicit_block |
| recorder_control.rs:1402, Command::Stop | Conserva il blocco per la chiave Automatic e imposta automatic_suspended |
| recorder_control.rs:1073, lifecycle | Confronta Signal corrente e blocco; mantiene la sospensione o la libera alle condizioni già implementate |

**blocked_key non è esposto.** È un campo privato di Disk, non serializzato
in RecorderStatus, Event, Diagnostics, manifest o report. La UI espone il
booleano automatic_suspended; non mostra la tupla bloccata. RecorderStatus.source_epoch
appartiene alla cattura selezionata e non è una nuova lettura della chiave.

Durante sospensione il lifecycle continua a confrontare il Signal. Il blocco
resta su silenzio/ritorno della stessa chiave; una nuova epoca lo libera, con
avvio comunque subordinato a segnale valido/fresco. Una chiave diversa e valida
può riarmare. Il restart del provider Swofty ha una gestione conservativa distinta.
Il gateway non è un componente della SessionKey.

| Interfaccia esistente | Quattro campi disponibili? | Freschezza dopo Saved verificabile? |
|---|---|---|
| Telemetry Recorder UI | No: mode, fase, sospensione e Capture ID; non UID/generation/live_source della chiave | Solo stato recorder corrente; nessuna chiave fresca |
| Diagnostics UI | No: preflight e riepiloghi | Stato campionato; nessuna tupla autorevole |
| Export diagnostics JSON | No: source_epoch HUD, sorgenti e recorder; nessuna session_generation del Signal | Non risolve la chiave; UID in last_fusion_evidence può essere cached |
| session-events.jsonl | No: mancano epoca e generation; eventuale UID è cached nella fusione | Timestamp dell'evento, non di una nuova osservazione EA della tupla |
| Nuovo Export session report da Saved | La vecchia analysis conserva identità della cattura, non la chiave corrente | Journal fresco, analysis/acquisition congelate |
| Recorder journal | Event ha epoca della cattura, mode e Capture ID, non UID/generation/live_source | Non contiene la tupla né l'età dell'ultimo UDP |
| Frame v2 / timeline della cattura salvata | Sì prima dello Stop: epoca, UID, generation; live_source deriva da source==Swofty | Freschezza riferita al frame registrato e agli stamp dei canali; non al periodo successivo |
| CLI analyze/timeline/reparse-udp | Solo i dati già presenti nel file | Nessuna lettura dello stato dell'app già aperta |
| RecorderService::command_diagnostics | API Rust in-process per il journal, non accesso esterno al Signal | Nessun comando CLI/IPC implementato per chiamarla sull'istanza attiva |

Nel dominio EA, Source Udp/Mixed corrisponde a live_source=false. Frame e raw
con timestamp prima dello Stop permettono quindi di verificare la chiave
**prima** della manovra. Con Saved non si aggiungono frame dopo il ritorno UDP.

**La chiave completa e fresca dopo la riconnessione è UNAVAILABLE.** Non basta
aggiungere un timestamp attuale a una chiave precedente. Non è corretto unire
UID da last_fusion_evidence, epoca HUD e generation del vecchio run.
Neppure session_count ricostruisce generation: SSTA e SEND possono incrementare
generation senza un corrispondente cambio UID/counters.sessions.

Un osservatore esterno dei pacchetti potrebbe documentare rete, UID e clock EA;
non vede la generation interna o blocked_key dell'istanza RIE. Un secondo
receiver avrebbe stato e contatori propri. Non è una soluzione sufficiente
per il requisito sulla chiave effettivamente confrontata dal Recorder.

## 5. Analisi Recorder Journal

[Journal](../src/intelligence/recorder_diagnostics.rs) registra solo comandi
e fasi, fino a **128 eventi**, con omitted_events. Ogni Event conserva
command_id, timestamp_us monotono, unix_ms opzionale, origine, mode, Capture ID,
epoca, stage, fase, detail e latency_us. Non registra ogni frame o poll.

Start Automatic compare come Lifecycle/Start e poi Capture opened con il nuovo
ID. Stop Ui, Configure e le fasi fino a Saved · verified sono documentabili.
Automatic suspended **non ha un evento autonomo** nel journal: leggere anche
il valore corrente da Telemetry Recorder o RecorderStatus nei Diagnostics.

### Export successivo senza aprire un'altra cattura

Il percorso esistente è:

**Telemetry Recorder → Export session report → export_from(Ui) → Command::Export
→ export_saved → write_export.**

export_saved legge run, diagnostica e manifest del Capture ID selezionato e
ne verifica la coerenza. write_export, riga 1200, aggiunge **al momento della
nuova richiesta** `self.journal.snapshot()` e nuovi metadati export.
Non sostituisce il journal corrente con quello congelato del sidecar.

Il nuovo report ha nome univoco nella cartella già configurata; save_report
usa **create_new(true)**. Segmenti, manifest, run, sidecar, export precedenti
e registro Protected non vengono riscritti da questo percorso. La protezione
non impedisce di aggiungere un nuovo report dello stesso dataset.
Rimangono i normali controlli di spazio, budget, lock ed errori export.
Non serve cambiare mode, scegliere una nuova cartella, fare Reset o Start.

La parte fresca è **recorder_commands**, oltre a export.exported_unix_ms e
alla build esportatrice. analysis, capture_identity e acquisition del run
restano storiche. Un nuovo export non soddisfa da solo la SessionKey fresca.
Il test sorgente export_waits_for_selected_capture_instead_of_using_previous_saved_report
copre anche export ripetuti con percorsi distinti e stessa identità/analysis;
è stato letto, **non rieseguito**.

### Dimostrare assenza di Start

Confrontare export prima/dopo dello stesso processo e dello stesso Capture ID.
La richiesta Export successiva deve essere presente nel journal e datata dopo
la finestra osservata; l'export stesso aggiunge eventi attesi, non uno Start.
Controllare **tutti** gli eventi della finestra: Start Lifecycle e Capture opened,
inclusi ID null/precedenti all'apertura. Non filtrare soltanto l'ID salvato.

Per una verifica semplice richiedere omitted_events=0 e presenza dell'anchor
Saved nel journal finale. Se il buffer ha omesso eventi, una copertura parziale
non diventa completa per assenza di righe Start: serve provare esplicitamente
la conservazione dell'intera finestra con gli export intermedi sovrapposti.
In assenza di tale prova il criterio resta INCONCLUSIVE. Nessuna promessa di
copertura illimitata o di recupero retroattivo di eventi già espulsi.

La procedura è disponibile nella release; **non è stata eseguita ora**.
Potrebbe recuperare il journal della vecchia prova senza ripeterla solo se
il medesimo processo, il Capture ID e la finestra nel buffer esistono ancora.
Non recupererebbe comunque la SessionKey storica post-ripristino non registrata.

## 6. Matrice di osservabilità

AVAILABLE indica un dato ottenibile con le interfacce attuali nello scope
descritto, non un test reale già superato. PARTIAL indica campionamento,
freschezza o componenti mancanti. UNAVAILABLE indica assenza dell'uscita
necessaria. Le procedure sono descritte, non eseguite.

| Evidenza richiesta | Strumento esistente | Comando o procedura esatta | Freschezza verificabile | Persistenza | Disponibile |
|---|---|---|---|---|---|
| A. UDP Ready prima dello stop | Diagnostics, preflight | Leggere `Requested AUTO · UDP Ready`; acquisire video/lettura datata e contatori accepted | Stato dell'ultima pubblicazione; controllare nuovi accepted, non solo il label | Registrazione esterna; JSONL solo se genera un evento | **PARTIAL** |
| B. UDP Stale durante interruzione | Diagnostics; session-events | Leggere `UDP Stale`; conservare JSONL corrente e previous | Non garantita dal solo timeout o dal marker del log | Campione/video; eventi eventualmente presenti | **PARTIAL** |
| C. UDP Ready dopo ripristino | Diagnostics e contatori EA | Nuova lettura `UDP Ready` con incremento accepted dopo il gap | Campionata; distinguere da Live e da un vecchio Ready | Campione/video, non traccia garantita | **PARTIAL** |
| D. Durata effettiva del gap | Nessuna uscita completa dopo Stop | Nessun comando corrente esporta i due estremi accepted della stessa app | No | Nessuna dopo Saved | **UNAVAILABLE** |
| E. SessionKey completa prima | Frame v2 e CLI timeline | `race-intelligence.exe timeline <capture.f1rie> <new-timeline.csv>`; usare l'ultima osservazione prima di Stop | Sì al timestamp del frame, con UID/epoca/generation/source e age conservati | Originale e nuovo CSV offline | **AVAILABLE** |
| F. SessionKey completa dopo | Signal interno, senza uscita pubblica | Nessun pulsante o comando supportato | No; report/UID cached non sono una lettura fresca | Non conservata fuori dal processo | **UNAVAILABLE** |
| G. Automatic applicato | Telemetry Recorder; journal | Leggere `Applied recorder: Automatic`; confrontare mode negli eventi aggiornati | Sì per lo stato letto, non la sola scelta nel combo box | Video/lettura UI e nuovo report | **AVAILABLE** |
| H. Saved e sospeso | Telemetry Recorder; Diagnostics recorder | Leggere Saved, verified, sospensione e stesso Capture ID | Sì per lo stato recorder; non prova il ritorno UDP | UI; Diagnostics se prodotto e preservato | **AVAILABLE** |
| I. Assenza nuovi Start Lifecycle | Journal corrente | Da Saved, nuovo `Export session report`; controllare tutti gli eventi della finestra e omitted_events | Sì entro la finestra integralmente conservata | Nuovo report, massimo 128 eventi per snapshot | **AVAILABLE** |
| J. Assenza nuovi Capture ID | Journal, Storage, inventario CLI | Confrontare Capture opened/ID e `storage-inventory <archive-directory> <new-inventory.json>` | Sì per nuovi file/ID persistiti e finestra journal coperta | Report e nuovo inventario | **AVAILABLE** |
| K. Stessa sessione EA con clock in avanzamento | Raw/frame prima; osservazione gioco | Conservare clock gioco prima/dopo; confrontare UID solo se fresco | Il clock visivo non completa la chiave RIE post-ripristino | Video e dati originali; nessun export corrente completo post-Saved | **PARTIAL** |

## 7. Limiti della release attuale

- **Export session report** può raccogliere un journal aggiornato. Non gli va
  attribuita anche un'acquisition corrente: questa arriva dal run salvato.
- **Export diagnostics** scrive `diagnostics.json` accanto al config; nel caso
  ordinario è `%LOCALAPPDATA%\F1HaloTelemetry\diagnostics.json`. Non presenta
  un selettore di destinazione e usa fs::write: sovrascrive il precedente.
  Non è stato premuto nell'audit. Copiare un vecchio diagnostics.json non lo
  aggiorna, e non va scambiato per un nuovo snapshot.
- `--diagnostics <output.json>` è un'opzione di startup con export all'uscita,
  non un comando per interrogare l'app aperta. Una seconda istanza viene
  respinta dal mutex e mostra il pannello esistente senza inoltrare quel flag.
- La CLI offre analyze, timeline, reparse-udp, storage-inventory e gli altri
  comandi dichiarati nel sorgente, ma nessun attach/watch/session-key/journal
  rivolto all'istanza attiva. `record` creerebbe un altro receiver e una nuova
  cattura: non soddisfa i vincoli né misura la generation del Recorder originale.
- Il Raw UDP del dataset finisce con Stop. Un nuovo CSV/reparse di quel file
  non inventa il periodo successivo. Swofty-only non aggiunge UID/clock EA
  che l'interfaccia non fornisce.
- La disponibilità interna di Signal, Snapshot o command_diagnostics non è
  una superficie esterna già eseguibile. Non vengono proposte API inesistenti.

## 8. Procedura eseguibile senza modifiche: perimetro parziale

**Una procedura completa sufficiente non esiste ancora. Non viene prescritta
una nuova interruzione del gateway per produrre di nuovo prove incomplete.**
È invece disponibile la seguente raccolta mirata del journal, senza ripetere
il test reale. È una procedura futura per il pilota, non svolta durante l'audit.

1. Nell'istanza già aperta, pagina **Telemetry Recorder**, leggere il Capture ID
   selezionato e Saved verified. Annotare il mode effettivamente applicato;
   non cambiarlo per recuperare un journal. Per una futura prova in Automatic
   la riga applicata dovrà già indicare Automatic.
2. Premere **Export session report**, senza Start, Stop o Reset. Attendere
   l'aggiornamento della riga Report e assenza di errore/pending export.
   Il file è nuovo nella cartella già configurata, qui exports/. Questo crea
   un ulteriore report; non sovrascrive il report precedente o la cattura protetta.
3. Conservare il percorso mostrato. Un nome diverso del report non è un nuovo
   Capture ID: controllare export.capture_id e capture_identity.capture_id.
4. Se si dispone già di un export contemporaneo prima del ritorno UDP,
   consegnarlo insieme al nuovo. Il nuovo journal può mostrare Start,
   Configure e salvataggi successivi; non garantire in anticipo il loro esito.
5. Richiedere copertura del periodo fino al nuovo Export accepted, sullo
   stesso PID. Con omitted_events=0 e anchor Saved conservato, verificare
   assenza di nuovi Start Lifecycle/Capture opened dopo quell'anchor.
   Se la copertura manca, fermarsi alla classificazione INCONCLUSIVE.

Comandi di sola lettura dei file e creazione di nuovi output diagnostici,
da eseguire eventualmente in PowerShell dalla radice indicata. Non sono stati
eseguiti dall'auditor. Non avviano, fermano o configurano gioco e gateway:

```powershell
Set-Location -LiteralPath 'C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY'
$rieEvidencePath = Join-Path (Get-Location).Path ('.cache\v6c-pilot-evidence-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $rieEvidencePath | Out-Null
$rieReportPath = Read-Host 'Percorso completo del nuovo report mostrato da RIE'
$rieReport = Get-Content -LiteralPath $rieReportPath -Raw | ConvertFrom-Json
$rieReport.export | Format-List capture_id,exported_unix_ms,finalized
$rieReport.recorder_commands | Select-Object omitted_events
$rieReport.recorder_commands.events |
    Select-Object command_id,timestamp_us,unix_ms,origin,mode,phase,detail,capture_id |
    Format-Table -AutoSize
Copy-Item -LiteralPath $rieReportPath -Destination $rieEvidencePath
& '.\.cache\rie-v7-3-20261210-6a1e\target\release\race-intelligence.exe' storage-inventory '.\exports' (Join-Path $rieEvidencePath 'inventory.json')
```

La destinazione nuova evita sovrascritture. Per verifiche definitive di UID
u64 conservare i JSON originali e usare un lettore che mantenga gli interi
esatti; il riepilogo sopra serve a leggere journal e ID testuali.
La stessa [procedura in file PowerShell](../.cache/rie-v7-3-v6c-observability-readiness-20261213/pilot-journal-procedure.ps1)
ha superato il solo parsing sintattico, senza esecuzione:
[ricevuta](../.cache/rie-v7-3-v6c-observability-readiness-20261213/procedure-parse.json).

I file da consegnare per questa raccolta parziale sono: entrambi gli export
disponibili, inventario nuovo, manifest/run/diagnostica e segmenti originali
come riferimenti, copie dei due session-events, video/note originali con
orari gateway e stato applicato. L'audit precedente conserva già gli originali:
non è necessario duplicare o migrare l'intero archivio.

I punti mancanti del protocollo definitivo sono **come ottenere la chiave
fresca completa dopo il ripristino e come datare i pacchetti accepted estremi**.
Nessuna sequenza di pulsanti attuali colma questi punti. Ctrl+C e
`.\Avvia-gateway.cmd` restano i comandi documentati per una futura manovra,
ma non vengono proposti qui come un nuovo test sufficiente.

## 9. Strumentazione minima mancante — proposta non implementata

Un osservatore esterno in sola lettura della UI può datare campioni di stato
e del recorder. Una cattura passiva esterna può eventualmente datare pacchetti
di rete. Nessuna delle due ricostruisce la generation/blocked_key interna
dell'app RIE: **la sola soluzione esterna non soddisfa tutti i requisiti**.

La modifica minima proposta è un'**estensione dei soli metadati diagnostici
esportabili**, riusando l'export e il journal attuali. Non serve cambiare
Engine, parser, regole SessionKey, policy Automatic o Frame v2.

| Lacuna | Componente responsabile | Aggiunta minima proposta |
|---|---|---|
| Tupla analitica corrente non esportata | recorder_control::Signal, RecorderFeed, Disk | Copiare ed esportare current_signal_key con i quattro campi, validità, sequenza osservazione, observed_us, received_us ed età originali |
| Chiave bloccata e valutazione non osservabili | Disk::lifecycle / Command::Stop / write_export | Esportare blocked_key/explicit block e ultimo segnale valutato dal lifecycle con sequenza/tempo; mode, phase e automatic_suspended correnti |
| Timestamp accepted e transizioni UDP mancanti | udp::receive_loop e pubblicazione diagnostica | Conservare bookkeeping bounded di ultimo accepted, primo accepted dopo Stale, counter/frame/UID/clock EA e transizioni Ready/Stale/Ready datate |
| Mancata osservazione Stale senza nuove pubblicazioni | Ramo timeout e snapshot diagnostico | Valutare la scadenza per la sola diagnostica anche in silenzio; non modificare l'ammissione dei frame o il lifecycle per far apparire un evento |

I nomi sopra sono **campi proposti, non opzioni o API già esistenti**.
L'osservazione deve provenire dallo stesso snapshot **analitico** che alimenta
il Signal, non dal solo HUD. received_us/accepted devono provare una nuova
ricezione EA, con age entro il budget e contatore avanzato rispetto a prima.
Un observed_us attuale applicato a un vecchio UID non è freschezza.
Signal::from_snapshot usa attualmente last_packet.unwrap_or(now) per received:
il nuovo metadato deve preservare separatamente l'**Option originale del tempo
EA accettato**, senza trasformare quel fallback in una ricezione dimostrata.
Questo non richiede di cambiare il valore usato dalla policy esistente.
La sequenza dell'ultimo Signal valutato permette di distinguere dato ricevuto
da dato già valutato dal lifecycle, senza invocare extra lifecycle per esportare.

Per il tempo UDP conservare distinti received e accepted, identità dell'ultimo
pacchetto accettato prima del gap e del primo dopo, expiry teorica FAST_TTL e
istante osservato di Stale. Calcolare durate soltanto su clock monotono dello
stesso processo; usare unix_ms e PID per correlare file/console. Campi mancanti
restano null/unavailable. Espulsioni dal buffer devono avere contatori espliciti.

Il bookkeeping dev'essere limitato e senza disco sul receiver o UI; la copia
del Signal resta breve sul worker RIE. Serializzazione e scrittura aggiuntive
devono usare il worker recorder/export esistente. Una traccia UDP separata
non deve riempire il journal di soli comandi con eventi per-frame/poll.

Effetti attesi della proposta, da verificare prima dell'uso:

- Nessuna modifica alla tupla, ai confronti o alle condizioni di riarmo.
- Nessuna nuova registrazione implicita, Reset o cambio di sorgente.
- Nessuna modifica a raw, Frame schema 2, manifest/sidecar storici o analysis;
  solo nuovi metadati esterni all'analysis nei futuri output diagnostici.
- Necessaria **una nuova build con identità propria**, non contenuta nella
  release validata indicata sopra. Non può essere presentata come lo stesso EXE.
- Prima di usarla come prova: check richiesti dal progetto, parità deterministica
  e verifica della strumentazione, poi una prova reale mirata con tale identità.
  I controlli sintetici non sostituiscono la riconnessione reale.

Questa è una proposta tecnica concreta, **non implementata**. Nessuna build,
nuova versione v7.4 o apertura del gate è stata eseguita o autorizzata qui.

## 10. Raccomandazione conclusiva e conservazione

**Un solo prossimo passo prioritario: definire e validare l'estensione
diagnostica minima per SessionKey autorevole e tempi/transizioni UDP, prima
di pianificare una nuova prova definitiva.** Il recupero del journal già
supportato è descritto e può evitare di perdere eventi ancora nel buffer;
non risolve da solo la lacuna bloccante sulla SessionKey.

L'attuale V6-C resta PARTIAL. Le prove PASS esistenti non vengono ripetute
o invalidate. Disabled post-test resta chiarito. Gate globale e Fase 2 CLOSED.
La certificazione V6-C precedente, gli audit storici e tutti i gate JSON sono
preservati integralmente; il nuovo risultato precisa la disponibilità degli
strumenti senza riscrivere quanto era stato effettivamente raccolto.

Baseline di conservazione: **936 originali**, inclusi 323 file exports e tutte
le evidenze precedenti considerate. Le sole scritture documentali richieste
sono questo nuovo report e la sezione corrente di PROJECT_STATUS.md; nuovi
file di analisi soltanto nella directory
`.cache/rie-v7-3-v6c-observability-readiness-20261213/`.
Nessuna modifica Rust/UI/gateway, nessuna CLI applicativa, Cargo/check/test,
build, apertura cattura, Reset, cambio porta, cancellazione o commit/push.
I risultati storici di replay/benchmark restano attribuiti ai relativi audit.

Ricevute: [baseline](../.cache/rie-v7-3-v6c-observability-readiness-20261213/before.json),
[analisi statica e matrice](../.cache/rie-v7-3-v6c-observability-readiness-20261213/observability-evidence.json),
[verifica finale](../.cache/rie-v7-3-v6c-observability-readiness-20261213/preservation-final.json).
