# RIE v7.3 — V6-C Automatic Recorder: riavvio del gateway UDP

Data: **13 dicembre 2026**, fuso **Europe/Rome (UTC+01:00)**.

## 1. Decisione

**V6-C: PARTIAL. Stop & Save Automatic, replay normalizzato, integrità e
protezione della cattura selezionata: PASS. La riconnessione UDP sulla stessa
SessionKey non è certificata. Il successivo Disabled volontario non costituisce
evidenza contraria al funzionamento Automatic durante il test.**

| Decisione richiesta | Esito | Perimetro dimostrato |
|---|---|---|
| A. Automatic Stop & Save | **PASS** | Start Lifecycle, Stop Ui, drain, finalizzazione, verifica e Saved del Capture ID richiesto |
| B. Persistenza Saved dopo il riavvio gateway | **PARTIAL** | Il pilota osserva Saved e sospensione in Automatic dopo il riavvio; manca una traccia oggettiva completa della riconnessione UDP |
| C. SessionKey invariata dopo la riconnessione | **INCONCLUSIVE** | Chiave unica durante la registrazione; nessuna chiave completa e fresca conservata dopo il ritorno UDP |
| D. Assenza di nuova registrazione Automatic dopo la riconnessione | **INCONCLUSIVE** | Nessuna nuova cattura persistita nell'archivio; journal post-export e riconnessione qualificante non disponibili |
| E. Replay normalizzato | **PASS** | Intero oggetto analysis identico fra export, run e nuovo replay |
| E. Integrità | **PASS** | Manifest, header/footer, checksum, conteggi, completezza e zero dropped inputs concordanti |
| E. Protezione della cattura selezionata | **PASS** | protected=true in due inventari CLI indipendenti; registro persistente invariato |
| F. V6-C complessivo | **PARTIAL** | Il chiarimento risolve l'interpretazione di Disabled; restano i limiti sulla riconnessione, sulla SessionKey e sul journal successivo |
| G. Validation Gate globale / Fase 2 | **CLOSED / CLOSED** | Nessuna apertura o modifica dei gate storici |

L'utente dichiara di avere fermato il **processo** gateway con Ctrl+C,
riavviato il gateway con la stessa configurazione e osservato
`Applied recorder: Automatic · Saved · Automatic suspended for current session`.
Questa testimonianza resta distinta dalle evidenze oggettive seguenti.
Il mantenimento dello stato Saved, da solo, non dimostra l'intero lifecycle.
Il pilota chiarisce successivamente di avere impostato Disabled volontariamente
solo a test concluso. L'osservazione UI successiva non viene retrodatata alla
prova e non dimostra che Automatic fosse disabilitato durante la manovra.
Cronologia, attribuzione e limiti del chiarimento sono nella sezione 14.

In questo documento V6-C identifica il test richiesto del recorder Automatic.
Non certifica il diverso protocollo storico «V6-C Live senza UDP diretto app»
presente nel DATASET_GUIDE.

## 2. Identità e baseline

Algoritmo atteso e osservato: **rie-deterministic-7.3**. Build recorder,
analisi, esportatore e CLI: **rie-07bcea3df586-0.2.0-a50540438087317f-release**;
app 0.2.0, schema 2, release x86_64-pc-windows-gnu, test_sources=false.

La CLI usata è quella già validata:
`.cache/rie-v7-3-20261210-6a1e/target/release/race-intelligence.exe`.
SHA-256: `153ca90478435f9b85a669bc0d107641c7cd673a11639653ca275aa15a5c5a10`.
SHA app: `690568e9fc7d0421db30f32241fb099d83ec18e8f2ec6f0ab3fd5fbcccf2f22c`.
Tutti e tre i binari release ufficiali e i **129 input compilati** concordano
con la baseline validata. Nessuna ricompilazione.

HEAD iniziale: `36e033e9e8cc6ea0a0821e48d8c03fecc0762136`, branch
`feature/swofty-telemetry`. La build conserva la propria revisione precedente;
la differenza da HEAD non è una nuova build. La modifica preesistente a
PROJECT_STATUS.md e il documento V6-B non tracciato sono stati acquisiti prima
del lavoro e preservati nei rispettivi perimetri autorizzati.

I file sono stati associati tramite Capture ID **18f0c71f36f519d4-3d08**,
recording_id del manifest e identità dei sidecar, non tramite somiglianza dei nomi:

| Artefatto originale | Percorso |
|---|---|
| Export | [sessione-1797155250806-15624-2.report.json](../exports/sessione-1797155250806-15624-2.report.json) |
| Manifest | [sessione-1797155188181-15624-1.f1rie.manifest.json](../exports/sessione-1797155188181-15624-1.f1rie.manifest.json) |
| Unico segmento | [sessione-1797155188181-15624-1.f1rie](../exports/sessione-1797155188181-15624-1.f1rie) |
| Run | [sessione-1797155188181-15624-1.f1rie.run.json](../exports/sessione-1797155188181-15624-1.f1rie.run.json) |
| Diagnostica della cattura | [sessione-1797155188181-15624-1.f1rie.diagnostics.json](../exports/sessione-1797155188181-15624-1.f1rie.diagnostics.json) |

Associazione riproducibile: [association-map.json](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/association-map.json).

| Dato preliminare | Riscontro originale |
|---|---|
| Recorder | **Automatic** nel manifest e negli eventi della cattura |
| Saved verified | **Sì**, journal e integrity_verified=true nel sidecar |
| Durata circa 20 s | **20.426 s** fra created_unix_ms e finalized_unix_ms; **20.269762 s** fra primo e ultimo raw; **20.269749 s** fra primo e ultimo frame normalizzato |
| Frame | **7618** |
| Datagrammi UDP | **8410** |
| Input persi | **0** |
| Segmenti | **1**, **36953393 B**; gruppo catalogo con metadati/export **37194092 B** |
| Source | **Udp** in tutti i frame normalizzati e nell'HUD registrato |
| Complete / contenuto | **true / AnalyticalFrames** |

Contesto: Practice/session_type **1**, formato **2026**, game_year **25**,
track_id **0**, lunghezza osservata **5276 m**, formula **13**, team **478**,
compound **18**, player **21**. Il solo ID standard non certifica un nome
di pista modificata. Tutti i 7618 frame hanno driving=false: **zero giri**,
nessuna nuova validazione di passo, riferimenti o accuratezza del coach.

## 3. Lifecycle Recorder Automatic

Il journal dell'export contiene **31 eventi, 0 omessi**. Conserva anche
configurazioni e una cattura precedente dello stesso PID **15624**.
La sequenza della cattura richiesta è identificata dai comandi **5, 6 e 7**.

| Fase richiesta | Evidenza |
|---|---|
| Automatic armed | Configure API #2, richiesto a 28257723 us; il successivo Start Lifecycle è in Automatic. Armed è una descrizione del comportamento, non una fase aggiunta al journal |
| Capture opened | #5 Lifecycle, accepted, Capture ID richiesto, 622610613 us |
| Recording | Fase Recording all'apertura e alla richiesta Stop |
| Stop requested | #6 Ui: requested in Recording, poi enqueued in StopRequested |
| Draining | #6, transition a 643021771 us |
| Finalizing | #6, transition a 643021778 us |
| Verifying | #6, transition a 643033238 us |
| Saved verified | #6, completed, Saved · verified a 643212474 us |
| Automatic suspended for current session | Coerente con il percorso Stop verificato nel codice; il pilota lo osserva in Automatic dopo il riavvio. La UI successiva conserva il messaggio dopo il cambio volontario a Disabled, dichiarato come post-test |

La sospensione non ha un evento autonomo nel journal esportato.
Non viene inventato un timestamp della comparsa del messaggio.
L'export #7 seleziona il medesimo ID e dichiara finalized=true.

Journal originale estratto integralmente:
[recorder-journal.json](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/recorder-journal.json).

## 4. Timeline Stop & Save

I timestamp us sono monotoni del processo. Gli orari sono quelli unix_ms
registrati nell'evento, convertiti in Europe/Rome; non sono il clock EA.

| Evento | Comando / origine | Timestamp us | 13 dicembre 2026, Europe/Rome |
|---|---|---:|---|
| Start ricevuto | #5 Lifecycle | 622579300 | 10:46:28.181 |
| Starting | #5 Lifecycle | 622579307 | 10:46:28.181 |
| Capture opened / Recording | #5 Lifecycle | 622610613 | 10:46:28.212 |
| Stop requested | #6 Ui | 642993508 | 10:46:48.597 |
| Stop enqueued / StopRequested | #6 Ui | 642993512 | 10:46:48.597 |
| Stop worker_received | #6 Ui | 643021763 | 10:46:48.625 |
| Stop accepted | #6 Ui | 643021765 | 10:46:48.625 |
| Draining | #6 Ui | 643021771 | 10:46:48.625 |
| Finalizing | #6 Ui | 643021778 | 10:46:48.625 |
| Verifying | #6 Ui | 643033238 | 10:46:48.637 |
| Saved · verified | #6 Ui | **643212474** | **10:46:48.816** |
| Export requested | #7 Ui | 685180626 | 10:47:30.787 |
| Export accepted | #7 Ui | 685198837 | 10:47:30.805 |
| Export finalized metadata | #7 Ui / export JSON | clock monotono non registrato qui | **10:47:30.806** |

Stop fino a worker_received: **28.255 ms**. Stop fino a Saved da differenza
dei timestamp: **218.966 ms**; latency_us registrata **218967**.
Il microsecondo di differenza appartiene alle due misure originali.

Primo raw: **622627204 us**; ultimo raw conservato: **642896966 us**,
packet_id=16, game frame/overall frame **1219/1219**, clock EA
**20.363170623779297 s**. Ultimo normalizzato: **642896969 us**.
Questi sono gli ultimi dati della cattura fermata, **non** gli ultimi pacchetti
prima dell'interruzione del gateway, il cui momento non è registrato.

## 5. Evidenze del riavvio gateway

Sono stati consultati i log runtime esistenti in
`%LOCALAPPDATA%/F1HaloTelemetry/`, le copie storiche e i candidati log/diagnostica
nel progetto. La ricerca ha catalogato **271 file candidati**, senza trovare
un log del processo gateway relativo alla prova. Il gateway documentato
stampa contatori sulla console e dichiara «Nessuna registrazione su disco».
Nessun output console storico è stato ricostruito o attribuito alla prova.

Il log session-events.jsonl consultato contiene **31 eventi del PID 15624**,
di cui **6 posteriori all'export**. Sono quindi disponibili osservazioni
successive; non sono un journal del recorder o una traccia continua UDP.
L'ultimo evento è stato aggiunto dal RIE in esecuzione durante l'audit;
il prefisso acquisito all'inizio è conservato integralmente.

| Ora Europe/Rome | Evento / osservazione | UDP | HUD / analisi | Datagrammi cumulativi |
|---|---|---|---|---:|
| 10:46:28.340 | telemetry_sources_changed | Ready | Udp / EaActive | 65 |
| 10:46:49.364 | telemetry_sources_changed, dopo Saved | Stale | Swofty / SourceTransitionPending | 8441 |
| 10:48:41.884 | settings_applied, dopo export | Stale | Swofty / SourceTransitionPending | 8441 |
| 10:49:22.760 | telemetry_sources_changed | Stale | Waiting / EaPaused | 8484 |
| 10:49:37.781 | telemetry_sources_changed | Stale | Waiting / EaPaused | 8484 |
| 10:49:38.782 | telemetry_sources_changed | Stale | Waiting / EaPaused | 8484 |
| 10:50:33.929 | telemetry_sources_changed | Stale | Waiting / EaPaused | 8494 |
| 11:05:32.582 | controller_removed, aggiunto durante l'audit | Stale | Waiting / EaPaused | 8494 |

Il contatore aumenta di **53 datagrammi** rispetto agli 8441 della finestra
congelata. Dimostra ulteriori ricezioni a monte dell'osservazione, senza
identificare il primo pacchetto del ripristino, il suo UID, una durata del gap
o un ritorno Ready. Nessun evento post-export osserva UDP Ready.
L'assenza di tale evento non prova che Ready non sia mai comparso fra eventi:
il logger viene attivato da cambi di sorgente/visibilità, non da ogni pacchetto.

Il campo session_paused è true nelle osservazioni riportate dopo Saved.
Non è dimostrato un clock EA in avanzamento durante la manovra del gateway.
Il passaggio dell'HUD a Live/Waiting non è un blackout completo del RIE.
Il contatore live_reader.reconnections che passa da 8 a 9 riguarda il mapping
**Swofty**, non il processo gateway UDP.

L'osservazione read-only di processi e socket alle **10:54:47.022** mostra:

- RIE **PID 15624**, creato alle **10:36:05.417005**, medesimo EXE validato;
  socket app 127.0.0.1:20778.
- Gateway **PID 3976**, creato alle **10:47:19.109126**, socket
  127.0.0.1:20777 e comando con il gateway.json di questo repository.
- Configurazione su disco invariata: 127.0.0.1:20777 verso
  127.0.0.1:20778 e 127.0.0.1:20779. Questo descrive il file corrente,
  non dimostra le preferenze del gioco o la precedente istanza del relay.

**Discrepanza temporale non risolta:** l'istanza gateway attualmente presente
è nata **11.696874 s prima dell'export**, mentre la sequenza dichiarata pone
l'export prima dell'interruzione. Il suo avvio è successivo a Saved, ma non
documenta da solo Ctrl+C, la precedente istanza o il ripristino del flusso.
Non si attribuisce questo avvio alla sequenza dichiarata senza ulteriori prove.

Il gateway in esecuzione è `target/release/f1-telemetry-gateway.exe`, SHA-256
`4effa9e21e99c2f6c8b96723318cc134f9f7e84ebea8b576a4ef509512bd4b0d`.
È distinto dal gateway nella directory della release RIE validata;
non gli viene attribuita automaticamente l'identità di quel binario.
Entrambi sono stati soltanto letti e preservati.

Timestamp ultimo UDP prima dello stop gateway, durata perdita, primo UDP dopo
il riavvio e sequenza Ready/Stale/Ready qualificante: **non disponibili**.
Non sono stati avviati, chiusi o riavviati F1 25, RIE, Swofty o gateway.

Ricevute: [runtime-evidence.json](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/runtime-evidence.json),
[processi e socket](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/process-and-socket-observation.json),
[ricerca log](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/runtime-evidence-search.json).

## 6. Continuità della SessionKey

Il codice validato definisce SessionKey come
**(source_epoch, session_uid, session_generation, live_source)**.
La timeline e il player non fanno parte di questa tupla.
Durante tutti i 7618 frame la chiave è:

**(0, 13451050074993649664, 2, false)**, dominio EA; timeline **0**, player **21**.
Tutti gli 8410 datagrammi conservati hanno lo stesso UID EA.

La sospensione esplicita è associata alla chiave: Stop conserva un Signal
in explicit_block e la chiave in blocked_key. automatic_suspended è lo stato
esposto alla UI, non l'unico vincolo globale. lifecycle mantiene il blocco
in assenza di una nuova identità valida; una nuova epoca lo libera, mentre
l'avvio richiede comunque un segnale valido e fresco. Un cambiamento valido
della chiave può riarmare Automatic. Il caso speciale di restart del provider
Swofty conserva il blocco; non equipara il restart del provider a nuova sessione
di gioco. Il silenzio o il solo restart del relay non costituiscono una nuova
chiave osservata. Riferimenti: [Signal e SessionKey](../src/intelligence/recorder_control.rs),
metodi from_snapshot, lifecycle e gestione Command::Stop.

**È un riscontro statico del meccanismo, non prova dell'esecuzione richiesta.**
Dopo l'export il log conserva session_count=2 e lo stesso UID nel campo
last_fusion_evidence. Quest'ultimo è un riscontro **memorizzato**, non una nuova
lettura fresca. Mancano source_epoch e session_generation negli eventi runtime.
Le età session_age_ms possono appartenere allo snapshot Live dell'HUD.
Non vengono usate per ricavare il timestamp di un pacchetto UDP.

La chiave durante la cattura è verificata; quella dopo la riconnessione è
**indisponibile**. Nessun reset indesiderato è dimostrato, ma l'assenza di reset
post-riavvio non riceve PASS sulla sola stabilità di un contatore o UID cached.

## 7. Assenza di nuove catture e stato attuale

Due inventari indipendenti osservano **41 catture / 323 file** nell'archivio.
Non compare alcuna cattura con created_unix_ms successivo a Saved o all'export
della cattura selezionata. Esistono esattamente due gruppi manifest del PID 15624:

- **18f0c71e66155e28-3d08**, avviato prima: **311 frame Swofty / 1 raw UDP**,
  chiuso dal Lifecycle #4; UID provider 27321921340361,
  generation 9223372036854775810, epoch 0, timeline 0.
- **18f0c71f36f519d4-3d08**, la cattura EA richiesta: Start Lifecycle #5,
  Stop Ui #6 ed Export Ui #7.

Lo Start #5 segue il passaggio dal contesto Swofty al dominio EA e precede
Stop & Save. Non è un nuovo Start dopo il riavvio del gateway.
Le identità e le finestre dei frame registrati sono distinte e disgiunte;
il replay del secondo file parte da zero e non incorpora i 311 frame Live.

Nel journal conservato non esiste Start successivo allo Stop #6.
Il journal termina però a **685198837 us**, nel trattamento dell'export #7.
Non può certificare l'assenza di comandi successivi.

L'audit ha letto la finestra nativa già aperta, selezionando soltanto le pagine
per la lettura e tornando a Storage Management. Alle **10:55:52.313** la pagina
recorder mostra oggettivamente:

`Applied recorder: Disabled · Saved · Automatic suspended for current session`

Inoltre: Saved · verified, stesso Capture ID, 7618 frame, 8410 UDP, report corretto
e ultimo comando **9 Api accepted**. L'osservazione non è una schermata storica
della manovra. Il mode **Disabled** era già nel settings.json acquisito prima
dell'interazione dell'auditor; mtime **10:48:41.883060**, coerente con
settings_applied del log. Non è stato applicato dall'auditor.

Il chiarimento successivo del pilota attribuisce quel cambio a un proprio
intervento volontario, eseguito soltanto dopo la conclusione di tutti i test.
La schermata successiva appartiene quindi allo stato post-test secondo tale
dichiarazione; non è una prova di Disabled durante la riconnessione e non
segnala un cambio inatteso del Recorder.

Saved e il testo di sospensione sono confermati dalla lettura UI successiva.
Il pilota riferisce di averli già osservati dopo il riavvio con Automatic
applicato. È una prova osservativa utile, distinta da un journal completo.
Nessun nuovo ID persistito è osservato; l'assenza completa di nuovi Start
Automatic dopo un ritorno UDP qualificante resta **INCONCLUSIVE** per il
journal post-ripristino mancante, indipendentemente dal successivo Disabled.

Letture conservate: [UI recorder](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/ui-recorder-observation.json),
[UI Storage](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/ui-storage-observation.json).
Non sono stati premuti Start, Stop, Reset, Export, Apply, Protect o Delete.

## 8. Integrità e replay

La lettura indipendente del segmento verifica magic, un header, un footer,
dimensioni, ordine temporale e checksum di **tutti i 16030 record**.
FNV-1a64 dell'intero segmento: **3c1f58f75a65b585**, uguale al manifest.
SHA-256: `41d6afc9d07184b7d90e1a6de0e52521d893e93012a330b5465baf46b885a7b9`.
Lo SHA-256 dell'export è
`b57b9104b24ffab27fe8d5194b278243cd555652c0e495d57d39056d8b636824`.

Replay completo: **7618 frame / 8410 raw**, footer identico al manifest,
capture_complete=true, truncated_tail=false, nessun segmento mancante o
unfinished, missing_manifest=false. recording_error e analysis_error null.
**Intera analysis export = run = nuovo replay**, senza tolleranze o campi esclusi.
La timeline conserva source, UID, epoca, generation, timeline ed età dei canali;
non sono stati riempiti campi indisponibili.

Sono stati eseguiti soltanto sette comandi offline con la CLI release esistente:
build-info; analyze della cattura selezionata; timeline; reparse-udp;
analyze della cattura precedente per separare i contesti; due storage-inventory.
**Tutti exit 0**. Il secondo replay verifica anche il piccolo file precedente,
senza includerlo nell'analisi della cattura richiesta.

Il reparse raw verifica 8410 pacchetti e 7618 frame, un UID, zero loss marker,
senza reset o errori parser osservati. **Non è uguale all'intera analysis
normalizzata: 321 differenze JSON conservate**, fra generation 1 del nuovo
parser e generation 2 originale, età, copertura, dichiarazioni di routing e
contatori. Esempio verificabile: il primo normalizzato conserva l'input EA
frame 0 con age 50133 us, mentre il primo raw conservato è già frame 1;
il reparse non ricrea lo stato precedente all'avvio. Gli unique input sono
1220 nell'originale e 1219 nel reparse. Questo non introduce frame della
precedente cattura Swofty nell'analisi. Nessuna equivalenza integrale raw/live
o recupero retroattivo di dati mancanti viene dichiarato.

**45/45 controlli diagnostici PASS** nel loro perimetro documentato.
Non sono 45 nuovi test Rust né una certificazione del riavvio.
Fmt, cargo check, Clippy, test, build release e benchmark non sono stati
rieseguiti: l'incarico vieta build/modifiche e richiede la CLI già validata.
I risultati storici restano attribuiti ai relativi audit; nessuna nuova
validazione sintetica viene presentata come sessione reale.

Output: [replay](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/replay.json),
[ispezione](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/capture-inspection.json),
[differenze raw](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/raw-analysis-differences.json),
[comandi](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/commands.json),
[controlli](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/audit-evidence.json).

## 9. Protezione e conservazione

Due processi CLI nuovi rileggono il catalogo e il registro su disco:
**protected=true, protection_locked=false, complete=true, verified=true,
deletion_block=Protected dataset, dependencies=[]** per il Capture ID richiesto.
La protezione è persistente e modificabile dall'utente, non un vincolo locked.
Il registro ha schema_version=1 e **21 ID distinti**, incluso quello selezionato.
SHA-256 invariato:
`cd76269e9e64dfc06ea1494394d7d5b1ac17b968aa4a41460fe0735217dd2da7`.

**Rilievo separato:** il precedente ID **18f0c71e66155e28-3d08** risulta
**protected=false** in entrambi gli inventari. È preservato senza modificarlo.
Il suo deletion_block è Unresolved metadata dependencies in archive:
non equivale a protezione persistente e non altera il PASS della cattura richiesta.

Riscontri: [inventario 1](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/inventory.json),
[inventario 2](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/inventory-fresh.json).

L'audit verifica prima/dopo **869 originali distinti**: **867 invariati**,
una modifica autorizzata alla sezione corrente di PROJECT_STATUS.md e
un append al log da parte del RIE in esecuzione, non dell'auditor.
Tutti i **323 file exports/** mantengono elenco, SHA-256, dimensioni, mtime e
identità fisica. Sono preservati anche sorgenti, configurazioni, registri,
audit precedenti, 129 input compilati, tre EXE release validati
e il gateway effettivamente in esecuzione. La cronologia di PROJECT_STATUS.md
da «Recorder e storage RIE v7.3» in poi e il prefisso del file restano identici
byte per byte. Il documento V6-B inizialmente non tracciato rimane invariato.

Il solo file runtime cresciuto è session-events.jsonl: **223208 diventa
228245 B**, append di **5037 B** contenente un evento controller_removed del
PID 15624 alle 11:05:32.582. Identità fisica e tutti i 223208 byte iniziali
sono invariati; nessuna riscrittura del prefisso. Il nuovo evento conserva
UDP Stale e received_packets=8494. Le copie prima/dopo e la
[ricevuta dell'append](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/runtime-append.json)
documentano la variazione senza attribuirla a un riavvio gateway.

Ricevute: [baseline](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/before.json),
[baseline supplementare log/gateway](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/supplemental-before.json),
[verifica finale](../.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/preservation-final.json).
Output diagnostici soltanto nella nuova directory
`.cache/rie-v7-3-v6c-gateway-restart-20261213-15624/`.

## 10. Limiti delle evidenze

- L'export non è una registrazione della manovra successiva dichiarata. La sua
  acquisition è congelata a **643029277 us**, circa alla chiusura della cattura;
  il valore UDP Ready presente lì non descrive lo stato al momento dell'export.
- Esistono sei eventi runtime dopo l'export, ma nessuno contiene recorder
  phase, Capture ID, journal comandi, source_epoch o session_generation.
- Il vecchio diagnostics.json in AppData è del **11 dicembre 2026,
  11:44:33.781445**, PID **21880**: non è uno snapshot post-riavvio di questa prova.
- Lo snapshot UI successivo mostra Saved con Disabled volontario post-test,
  secondo il chiarimento del pilota. Non dimostra Disabled durante la prova
  e non sostituisce la traccia mancante di riconnessione e comandi successivi.
- Il nuovo processo gateway e il socket bound non dimostrano il ritorno della
  telemetria EA; il suo avvio precede l'export e non risolve l'ordine dichiarato.
- UID cached, session_count costante e assenza di file nuovi non sostituiscono
  una SessionKey fresca e un journal post-riconnessione completo.
- Zero dropped inputs appartiene alla cattura conservata. Non certifica ogni
  possibile perdita a monte né la qualità del collegamento dopo lo Stop.

## 11. Eventuali bug confermati

**Nessun nuovo bug confermato. Nessun hotfix giustificato da queste evidenze.**
Lacune di osservabilità e sequenza temporale non verificata impediscono il PASS
completo, senza dimostrare un riavvio Automatic indesiderato. Disabled è
attribuito dal pilota a un proprio intervento volontario dopo il test:
non è un'anomalia del Recorder. La precedente cattura non protetta resta
un riscontro storage distinto, senza modifica delle protezioni.
Nessuna modifica Rust/UI, build, porta, relay, gateway.json, registro Protected
o dataset; nessuna cancellazione/migrazione, Reset acquisition, commit/push,
sviluppo v7.4 o apertura Fase 2.

## 12. Criteri chiusi e aperti

**Chiusi nel campione:** Start Automatic e Stop Ui sul corretto ID; fasi complete
fino a Saved verificato; export finalizzato; integrità; replay normalizzato
esatto; protezione persistente del dataset richiesto; separazione dalla cattura
Swofty precedente; assenza di ulteriori catture persistite nell'archivio letto.

**Aperti:** interruzione e ripristino gateway con orari affidabili e UDP fresco;
durata del gap; SessionKey completa prima/dopo; assenza di nuovi Start dopo
la riconnessione qualificante. Automatic durante la prova e Saved/sospensione
dopo il riavvio sono dichiarati dal pilota; Disabled post-test non li smentisce.
Manca ancora una traccia strumentale completa di quella sequenza.
Hotkey a Saved in Automatic e le altre combinazioni non osservate
rimangono aperte. Gli esiti precedenti V6-A e V6-B, inclusa la revoca di un
riferimento già Confirmed ed eligible, restano validi nei rispettivi perimetri.

Restano anche i requisiti residui di modalità/piste, online/traffico/privacy,
endurance, FPS/frametime/latency indipendenti, annotazioni coach e limiti storage
già documentati. I criteri obbligatori **7–8** del gate di stabilizzazione non
sono tutti soddisfatti. **Validation Gate globale CLOSED. Fase 2 CLOSED,
non autorizzata.** Nessun gate JSON o audit storico è stato aggiornato.

Documenti consultati: [Validation Progress](RIE_V7_3_VALIDATION_PROGRESS.md),
[piano reale](RIE_V7_3_REAL_WORLD_TEST_PLAN.md),
[gate di stabilizzazione](RIE_STABILIZATION_GATE.json),
[audit V6-B](RIE_V7_3_V6B_ELIGIBLE_REFERENCE_REVOCATION_AUDIT.md),
[DATASET_GUIDE](DATASET_GUIDE.md), [stato progetto](PROJECT_STATUS.md),
[architettura](ARCHITECTURE.md), [progetto RIE](RIE_DESIGN.md).

## 13. Un solo prossimo passo prioritario

**Colmare soltanto l'evidenza post-ripristino mancante per il PASS completo.**
Non occorre ripetere il test per chiarire Disabled: il pilota ne ha spiegato
la causa e la collocazione dopo la prova. I log già disponibili, inclusa
la lettura aggiuntiva della sezione 14, non recuperano SessionKey fresca,
timestamp del ritorno UDP o journal recorder completo della riconnessione.

Un'eventuale traccia contemporanea alla prova già esistente, per esempio
video o log prima/durante/dopo con quei campi, va valutata prima di una nuova
esecuzione. Non è stata trovata nei percorsi esaminati. Se non esiste,
per il PASS completo serve una ripetizione mirata che conservi proprio
le prove mancanti. Non serve ripetere le verifiche di Stop & Save, integrità,
replay o protezione già concluse.

Prima di un'eventuale ripetizione, verificare che la raccolta disponibile
conservi davvero identità/epoca/generation fresche e comandi del recorder,
oltre a orari gateway e UDP Ready. Ripetere con i soli export congelati
non chiuderebbe i criteri C e D. Non viene richiesta una nuova build per
supplire ai dati mancanti; ciò che non è osservabile resta INCONCLUSIVE.

L'eventuale protocollo futuro resta nella stessa sessione EA, Automatic
applicato, Stop & Save verificato, solo gateway interrotto per 3–5 s,
almeno 10 s di osservazione dopo il ritorno Ready, senza Reset acquisition
o riavvio di F1/RIE/Swofty. Il successivo passaggio volontario a Disabled
non è parte della prova di riconnessione. Nessuna nuova prova è stata
eseguita o avviata durante questa correzione.

## 14. Chiarimento successivo del pilota — cambio volontario a Disabled

Il pilota precisa: **«Ho impostato io Disabled soltanto DOPO aver finito tutti
i test richiesti.»** Durante la prova dichiara Automatic applicato, apertura
automatica della registrazione, Stop & Save, interruzione e riavvio del processo
gateway, quindi osservazione di Saved con Automatic suspended for current
session. Solo dopo la conclusione del test dichiara di avere applicato Disabled.

La precisazione è accolta come testimonianza osservativa utile. Corregge
l'interpretazione temporale dello snapshot UI; non è una prova di anomalia,
disattivazione autonoma o Disabled durante il test. La testimonianza non
equivale a un journal completo e non assegna un timestamp alla riconnessione.

### Cronologia verificabile e ordine dichiarato

Tutti gli orari seguenti appartengono al **13 dicembre 2026, Europe/Rome**.

| Riscontro | Ora | Cosa documenta |
|---|---|---|
| Saved · verified, Stop #6 | **10:46:48.816** | Journal: mode Automatic, stesso Capture ID |
| Creazione gateway PID 3976 | **10:47:19.109126** | Nascita del processo rilevata dall'OS; non il primo pacchetto UDP ripristinato |
| Export #7 accepted, 685198837 us | **10:47:30.805** | Ultima osservazione del journal: **mode Automatic e phase Saved** |
| Export finalized metadata | **10:47:30.806** | Export finalizzato per lo stesso Capture ID |
| settings.json con recording_mode=Disabled | **10:48:41.883060600** | mtime originale conservato: **1797155321883060600 ns** |
| settings_applied PID 15624 | **10:48:41.884** | Applicazione/salvataggio impostazioni correlata; il payload non contiene il mode del recorder |
| Snapshot UI conservato | **10:55:52.313** | Disabled applicato, Saved verificato, sospensione e stesso Capture ID; ultimo comando 9 Api accepted |
| Fine del test dichiarata dal pilota | **Orario assoluto non fornito** | Collocata dal pilota prima del proprio cambio a Disabled |
| Ritorno UDP della prova | **Timestamp non disponibile** | Dichiarato dal pilota; non ricavabile dalla sola nascita del processo gateway |

Il passaggio a Disabled è ricondotto al salvataggio delle **10:48:41.883060600**
e al settings_applied delle **10:48:41.884**, sulla base del contenuto e della
mtime originali già acquisiti. Non è conservato il timestamp preciso di
accettazione del comando Configure che applica Disabled; non viene sostituito
con quello della scrittura del file. Il precedente audit riportava la mtime
fino a 10:48:41.883060: il valore completo sopra deriva dal mtime_ns conservato.

L'ordine oggettivo fra le osservazioni è Saved, creazione dell'istanza gateway,
export ancora in Automatic, salvataggio correlato a Disabled e snapshot UI
successivo. La sequenza relativa «test concluso, poi Disabled volontario»
è dichiarata dal pilota; non assegna un'ora assoluta alla fine del test.
Né la fine del test né la riconnessione vengono automaticamente datate alle
10:48:41.884. La discrepanza già registrata in sezione 5 fra nascita del gateway
ed export resta conservata: il nuovo chiarimento non determina l'ordine
assoluto di Ctrl+C, precedente istanza, export e ritorno effettivo UDP.

### Ulteriori evidenze già presenti

La rilettura read-only dei log corrente e ruotato aggiunge **22 eventi**
successivi all'ultima osservazione del primo audit, fino alle
**11:16:36.357**. Unendo le copie senza duplicare eventi risultano **53 eventi
del PID 15624**, di cui **28 dopo l'export**. Nessuno di questi ultimi osserva
UDP Ready o conserva source_epoch, session_generation o comandi recorder.
L'ultima osservazione ha UDP **Stale**, session_count **2**, received_packets
**8621**. Le ricezioni aggiuntive non identificano la riconnessione della prova.
La ricerca aggiornata nel progetto non trova altri log/diagnostiche runtime
successivi al primo audit, escludendo le copie prodotte dagli audit stessi.

Le copie originali del primo audit rimangono intatte anche dopo la rotazione
del log attivo. Nella nuova acquisizione iniziale il settings.json era stato
risalvato alle **11:15:44.395399700**, con lo stesso SHA-256 del file originale
Disabled: **e9bc23e61861f80fe6a858c8eddba19f0ffa228fdbbbca903b4752410d1628f1**.
La copia successiva durante la lettura conserva Disabled e differisce soltanto
nei campi del layout. Le mtime successive non vengono attribuite al primo cambio
di mode e non sostituiscono il riscontro originale delle 10:48:41.
Nessuna impostazione o programma è stato azionato dall'auditor.

I due inventari originari non mostrano nuovi Capture ID persistiti dopo Saved.
Non sono comparsi nuovi file di cattura nel confronto read-only dell'archivio.
Questo sostiene l'osservazione del pilota, senza trasformarla nella prova
dell'assenza di qualsiasi nuovo comando Start nel periodo non journalizzato.

### Affermazioni corrette e rivalutazione

- **Sezioni 1 e 3:** esplicitata l'osservazione del pilota di Saved/sospensione
  in Automatic dopo il riavvio; Disabled successivo non è controprova.
- **Sezioni 7, 10 e 11:** sostituita l'associazione ambigua tra Disabled letto
  dopo e mode durante il test. Il cambio è volontario e post-test secondo
  il pilota; non è un'anomalia del Recorder.
- **Sezione 12:** i criteri aperti dipendono da riconnessione, SessionKey fresca
  e journal successivo mancanti, non dalla presenza successiva di Disabled.
- **Sezione 13:** eliminata la ripetizione incondizionata. Non occorre ripetere
  per chiarire Disabled. I log esistenti non colmano le altre prove; serve
  materiale contemporaneo aggiuntivo, oppure una ripetizione mirata se assente.

**A PASS; B PARTIAL; C INCONCLUSIVE; D INCONCLUSIVE; E replay/integrità/protezione
PASS; F V6-C PARTIAL; G Validation Gate e Fase 2 CLOSED.** Il motivo residuo di
B non è Disabled, ma l'assenza della traccia strumentale del ripristino UDP.
Per C e D restano assenti chiave completa e journal post-ripristino.
Non sono emersi nuovi bug confermati. Nessun requisito viene promosso per
ottenere una classificazione desiderata.

### Conservazione della correzione

Le sezioni 2, 4–6 e 8–9 conservano i riscontri dell'audit iniziale, compresi
la cronologia, le **321 differenze raw/normalizzato**, i **45 controlli**,
integrità, protezione e relative ricevute. La verifica corrente aggiunge
**18 controlli documentali read-only**, senza nuovi comandi CLI, Cargo, build,
test Rust o benchmark. Nessuna nuova osservazione UI o interrogazione dei
processi viene presentata come uno snapshot contemporaneo alla prova.

La versione precedente di questo stesso documento è preservata come
[copia diagnostica prima del chiarimento](../.cache/rie-v7-3-v6c-disabled-clarification-20261213/CERTIFICATION.before.md).
Le **59 evidenze del primo audit** rimangono immutate. Le sole modifiche
documentali sono questa certificazione esistente e la sezione corrente di
PROJECT_STATUS.md; la cronologia precedente dello stato rimane identica.
Log e impostazioni attivi possono essere aggiornati dal RIE in esecuzione:
la nuova ricevuta distingue tali variazioni dalle scritture documentali
autorizzate, senza alterare gli originali o le copie già conservate.

Ricevute della correzione: [riesame cronologico e dichiarazione del pilota](../.cache/rie-v7-3-v6c-disabled-clarification-20261213/clarification-evidence.json),
[ricerca aggiuntiva](../.cache/rie-v7-3-v6c-disabled-clarification-20261213/additional-evidence-search.json),
[baseline prima della correzione](../.cache/rie-v7-3-v6c-disabled-clarification-20261213/before.json),
[conservazione finale](../.cache/rie-v7-3-v6c-disabled-clarification-20261213/preservation-final.json).
