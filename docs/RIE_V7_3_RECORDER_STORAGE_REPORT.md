# RIE v7.3 — Recorder Reliability & Storage Safety

Consegna locale dell'11 dicembre 2026, Europe/Rome. Implementazione completata;
**nuova validazione reale in gioco NOT_TESTED**. Fase 1 e Fase 2 **CHIUSE**.
415 test, 41 replay storici, 7 ulteriori replay reali, 7 scenari sorgente e
7 benchmark superati. Riferimenti: [gate](RIE_V7_3_VALIDATION_GATE.json), [piano reale](RIE_V7_3_REAL_WORLD_TEST_PLAN.md), [guida storage](STORAGE_MANAGEMENT.md), [registro BUG/IMP](RIE_V7_3_BUG_IMP_REGISTER.md).

## Root cause BUG-014 e stato della registrazione

Il codice v7.2 mostrava Stop & Save con `recording=true`, ma abilitava il
pulsante soltanto in Manual. Anche il worker filtrava Stop per Manual e
Ctrl+Shift+R applicava quel vincolo. Il manifest Test 4 documenta **Automatic**:
la combinazione spiega un comando Stop non disponibile in quella registrazione.
Source Auto è una scelta distinta dal recorder Automatic. L'indagine originale
è conservata in [BUG-014-report](../.cache/bug-014-diagnostic-20261210-3dbf8c69/BUG-014-report.md).

Il singolo clic originario non è stato osservato. Non sono dimostrati un
deadlock, una dipendenza del comando dai datagrammi UDP o una corruzione dopo
Reset acquisition. L'app era già chiusa quando l'utente lo ha confermato;
non è stato possibile fotografare lo stack del processo durante il problema.

La chiusura ordinata aveva già finalizzato
`exports/sessione-1796939061342-8384-11.f1rie`, Capture ID
`18f0028e4261cd54-20c0`: **40.680 frame, 0 UDP, 0 perdite, un segmento,
98.380.251 B (93,82 MiB), complete=true, integrity_verified=true**.
Epoca originale start/end 4; SwoftyLimited; tre giri esclusi per
`unknown_track_identity`. Il replay v7.3 conserva l'intera analysis salvo versione.
Non occorre ricostruire o riscrivere il file per recuperarlo. Conservare manifest,
segmenti, run e diagnostica originali insieme. Gli hash finali sono invariati.

Il valore REC di circa 84 MiB era una fotografia intermedia: il file finale è
più grande, senza crescita attuale dopo la chiusura. Il contatore Live 43.145 e
i frame della cattura misurano percorsi/finestre differenti; la loro differenza
non è una prova di perdita. Il contatore esplicito di input persi è zero.

## Correzione del recorder

Il nucleo minimo del fix elimina i filtri Manual da Stop e dalla hotkey durante
REC e riusa il blocco della SessionKey per impedire la riapertura immediata.
Le modifiche storage restano identificabili in moduli separati. Non sono cambiati
parser UDP/Swofty, fusione, rollback, riconciliazione dei confini o ammissione dei
giri: in `analysis.rs` cambia soltanto la costante algoritmo 7.2→7.3; schema 2.

Start manuale è accettato soltanto in Manual. Stop identifica la cattura e opera
in Manual o Automatic con UDP, Swofty, Mixed, pausa, feed assente o nessun nuovo
frame. Il worker controlla la coda comandi indipendentemente dai dati; l'attesa
della coda dati ha timeout, non richiede un successivo datagramma UDP.

Il servizio usa le fasi autorevoli Idle, Starting, Recording, StopRequested,
Draining, Finalizing, Verifying, Saved ed Error. L'ammissione viene arrestata,
si attendono gli invii già in volo e si drena la coda; seguono footer, sync,
manifest, Replay integrale e sidecar. Saved viene pubblicato dopo questi controlli.
Una cattura fisicamente verificata ma con perdite può restare esplicitamente
incompleta; un errore delle risorse non diventa una cattura completa.

Stop ripetuto durante chiusura è innocuo. Start concorrente è rifiutato;
Reset ed Export prematuri sono bloccati nella UI. Stop durante Starting cancella
o chiude la cattura interessata. Un target obsoleto è rifiutato senza lasciare
quella corrente in StopRequested. Nuovo Start azzera la selezione del precedente
report. Gli export verificano Capture ID, manifest, run e diagnostica; durante
REC rimangono esplicitamente provvisori per la cattura corrente. Shutdown normale
attende il salvataggio, anche con produttori ancora esistenti.

Dopo Stop esplicito Automatic resta sospeso sulla SessionKey corrente. Pausa,
perdita breve, fallback HUD, metadati transitori e riconnessione del provider non
rimuovono il blocco. Per Swofty, un cambio del producer/restart riallinea il blocco
senza inventare una nuova sessione del gioco; una nuova generazione di sessione
effettivamente osservata o una nuova epoca riabilita Automatic. Una modifica
della configurazione storage può sbloccare un errore di risorse, non uno Stop
esplicito. La modalità applicata, fase e sospensione sono nella prima riga del
pannello; i dettagli restano scorribili. Source Auto continua a essere distinta.

## Diagnostica e comunicazione

Coda dati 512, comandi 16, worker storage 8 richieste; invio interattivo con
`try_send`. Journal di **128 eventi**, dettaglio limitato a 256 caratteri e
conteggio delle omissioni. Registra ID, timestamp monotono e Unix quando
disponibile, Capture ID, epoca, modalità, origine Ui/Hotkey/Lifecycle/Shutdown/Api,
richiesta, enqueue, presa in carico, accettazione/rifiuto, transizioni e completamento.
`enqueue_failed` distingue mancata consegna da rifiuto del worker. Le latenze
partono dall'ingresso nell'API. Nessun log per frame o scansione nel rendering.

Il `.diagnostics.json` fotografa il journal durante Verifying; il completamento
Saved successivo è nel journal runtime e nell'export esplicito successivo. Non
viene presentato come già presente nel primo snapshot diagnostico. Errori di
scrittura, finalizzazione, verifica, report, budget e spazio restano distinti;
una verifica fallita non nasconde il primo errore di finalizzazione.

## Storage, budget e protezioni

Storage Management è nativo Win32. Catalogo e operazioni manuali sono su worker;
UI usa snapshot Arc, senza hashing/scansione per frame. Overview mostra percorso,
used/budget, libero del volume, numero catture, protetti/non protetti, incompleti,
non classificati e byte candidati. Session Manager associa file e report tramite
manifest e Capture ID, espone metadati osservati, ordinamento data/dimensione/stato,
apertura cartella/report e Protect. Dati mancanti restano indisponibili.

Budget globale default **20 GiB**, disattivabile con scelta esplicita, avviso 90%;
budget singola cattura e segmenti preesistenti restano rispettivamente 4 GiB e
256 MiB salvo preferenze salvate diverse. Riserva storage separata **2 GiB**;
la soglia storica 64 MiB è conservata. Il writer usa il massimo appropriato e
un margine globale di finalizzazione **64 MiB**. Preflight, ledger per record,
controlli periodici reali del volume e verifica dei byte dei sidecar precedono
le operazioni pertinenti. Nessuna cancellazione automatica su sforamento.

Il ledger aggiorna i byte esterni ogni 5 s; inventario fallito o vecchio oltre
15 s fa arrestare in sicurezza la scrittura con budget abilitato. È una politica
applicativa campionata, non una quota OS: altri processi possono consumare spazio
fra controlli. I dati recuperabili rimangono conservati. La lease copre anche
finalizzazione, verifica ed export, impedendo cleanup concorrenti.

Policy compilata: **24 Capture ID e 217 percorsi**
storici ufficiali, inclusi Test 1–4, regressioni, replay e prove reali precedenti.
La GUI aggiunge protezioni persistenti in `.f1rie-protection.json` e non offre
unprotect. I dataset ufficiali restano locked. File sconosciuti, dipendenze
irrisolte, ID duplicati e manifest non verificabili non sono eliminabili.

## Cleanup manuale e sicurezza dei dati

Selezione esplicita, anteprima con ID/file/byte e conferma irreversibile nativa
predefinita No. Nessun Cestino e nessun automatismo. Limiti anteprima: 32 catture,
128 file, 16.000 byte di nomi. Prima della prima rimozione si ricostruisce
l'inventario, si confrontano gli stamp e si bloccano directory e file. Il registro
è riletto dall'handle bloccato dopo l'anteprima, chiudendo la finestra per una
protezione esterna appena aggiunta. Protezione per percorso e hard link sono
ricontrollati anche sugli export associati dopo i manifest.

Sono rifiutati traversal, UNC/device path, percorsi esterni/ambigui, reparse,
junction, symlink e hard link. Replay completo sotto lock verifica la struttura
fisica. La rimozione usa gli handle verificati (`FileDispositionInfo`), con
scrittura/delete concorrenti negati. Errori parziali elencano file rimasti e
fallimenti; il risultato distingue byte logici rimossi da libero del volume
prima/dopo e non promette recupero fisico equivalente. I test cancellano soltanto
directory sintetiche create e possedute dal test. **Nessuna registrazione reale
cancellata, troncata o sovrascritta.**

## Problemi individuati e risolti prima della consegna

Un test con l'handle snapshot di produzione mantenuto aperto ha riprodotto
Access denied nella precedente sostituzione manifest. Il recorder ora usa
`FileRenameInfoEx` replace/POSIX, con sync e fallback solo sui codici di API non
supportata. I lettori conservano il vecchio oggetto e nuovi open vedono il nuovo.
Il test sotto handle aperto passa; il fault I/O intenzionale continua a impedire
falsa completezza. È un problema del nuovo percorso storage scoperto in sviluppo,
non una root cause retroattiva del Test 4.
[Contratto Microsoft](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_rename_info).

La prima misura reale del nuovo inventario era **19,870001 s** e superava i 15 s
del ledger, con rischio di Stop spurio su archivio sano. Le letture JSON da File
non bufferizzato causavano moltissime piccole letture. `BufReader` in storage,
registro e manifest conserva gli stessi limiti/semantica: stesso archivio sceso
a **144.072 ms**. I 20 gruppi sintetici passano da 1.559,997 ms
a 18.943 ms medi. È stata ripetuta l'intera
verifica sulla revisione congelata dopo il fix. La soluzione non richiede cache,
database o nuovi thread real-time.

I test nativi hanno corretto sovrapposizioni a finestre basse; l'ispezione visiva
ha portato modalità/fase/sospensione in testa al testo. Il test UDP che usava
direttamente `%TEMP%` ora possiede una propria sottodirectory; il limite di
scansione non è stato allentato. Il benchmark chiude il worker storage prima di
rimuovere il proprio temporaneo. Log/candidati precedenti rimangono nell'area
artefatti; solo `release-qa/` identifica la consegna finale.

## Inventario reale, duplicati e recuperabilità

Archivio configurato `exports`, **205 file e 19 gruppi con manifest**; i 24 ID
protetti comprendono anche evidenze in altri percorsi storici. Inventario ricorsivo
include gli asset estranei nelle sottocartelle, senza contarli come catture.
Libero del volume alla misura: 990.87 GiB.

| Categoria | Byte logici unici | GiB |
| --- | --- | --- |
| Totale logico unico | 13858596331 | 12.906824 |
| Protetti | 13831373273 | 12.881470 |
| Non protetti classificati | 0 | 0.000000 |
| Non classificati | 27223058 | 0.025353 |
| Incompleti (sottoinsieme) | 2188047534 | 2.037778 |
| Recuperabili con cleanup sicuro | 0 | 0.000000 |


Incompleti è un sottoinsieme, non una voce da aggiungere al totale. Le misure
deduplicano identità di file/hard link; non misurano cluster fisici allocati.
L'inventario trova **4 gruppi di due file SHA-256 identici**, rispettivamente
404.670, 1.096.713, 1.607 e 3.644.839 byte per copia: 5.147.829 byte di copie
aggiuntive teoriche, senza prova che sia sicuro rimuoverle. Nomi, hash e dipendenze
sono nell'[inventario JSON](RIE_V7_3_STORAGE_INVENTORY.json). Run/diagnostica sono
artefatti derivati solo conservando input, algoritmo e configurazione; ricrearli
non riproduce automaticamente la provenienza originale. Gli originali rimangono
protetti. **Nessuna proposta di eliminazione sicura e nessuna pulizia reale**:
spazio recuperabile autorizzabile dalla classificazione corrente **0 B**.

## Test, replay e confronto UDP/Mixed

`scripts/Build.ps1 -Test -Examples -Bench`, GNU/LLVM locale, dal
2026-12-11T10:12:20.9248408+01:00 al 2026-12-11T10:15:32.6106378+01:00: fmt, cargo check, Clippy all-target/
all-feature `-D warnings`, **415 test/0 falliti/0 ignorati**, Release ordinaria,
esempi e tutti i 7 benchmark PASS. Tutti i 393 nomi della baseline sono presenti;
22 test aggiunti, nessun filtro/esclusione. Due test lifecycle precedenti ora
attendono Saved prima del nuovo Start, mantenendo le asserzioni sui dati.

Copertura nuova: Manual/Automatic Stop, Swofty/UDP/Mixed, pausa/no nuovi frame,
Starting, duplicati, chiusura/shutdown, coda piena/disconnessa, hotkey, stessa
chiave/nuova sessione/epoca/provider restart, errori e target export; storage
multisegmento, orfani/corrotti/dipendenze/condivisioni, quote/riserva controllate,
protezione persistente, traversal/junction/hard link, modifiche concorrenti e
cleanup esclusivo. I controlli Win32 reali sono verificati a più dimensioni/DPI.

**41/41** comandi baseline v7.2 rieseguiti con gli stessi input e calibrazioni.
Intera `analysis` confrontata ricorsivamente: unica differenza ammessa
`/algorithm_version`. Nessuna tolleranza numerica, filtro di giri o altra
esclusione. Footer/recovery, manifest/header, marker, raw/parser counters e
incompletezze storiche conservati. Ulteriori **7/7** catture reali PID 8384:

| Evidenza | Capture ID | Frame | UDP | Losses | Analysis |
| --- | --- | --- | --- | --- | --- |
| Test 1 Mixed | 18f001577b7c53bc-20c0 | 72356 | 80170 | 0 | PASS |
| Intermedia | 18f001b8bf4e3ce8-20c0 | 14998 | 16636 | 0 | PASS |
| Test 2 Flashback | 18f001c72f2f74b0-20c0 | 131839 | 146020 | 0 | PASS |
| Intermedia breve | 18f0023d8a427aac-20c0 | 6235 | 6910 | 0 | PASS |
| Test 3 primo export | 18f002448bc3ed00-20c0 | 6494 | 7201 | 0 | PASS |
| Test 3 secondo export | 18f00255e0fcc560-20c0 | 7797 | 8642 | 0 | PASS |
| Test 4 transizione | 18f0028e4261cd54-20c0 | 40680 | 0 | 0 | PASS |


Test 1–3 UDP/Mixed conservano così i risultati registrati e gli
export sono collegati per Capture ID, non per somiglianza del nome. Test 4
conserva Swofty-only e tutti i tre rifiuti. Nei metadati esterni `CaptureIdentity`
del replay CLI, `source_epoch_start/end` sono null perché quel percorso li
ricostruisce dal manifest senza la finestra acquisition del run originale:
0→null per le prime sei catture e 4→null per Test 4. Differenze registrate per
esteso; epoche nei frame/analysis e nei run originali rimangono immutate.

Sette scenari Debug `test-sources` su mapping privati, tutti senza perdite,
capture complete e intera analysis live/replay uguale:

| Scenario sintetico | Frame | Raw | Fusioni | Parità |
| --- | --- | --- | --- | --- |
| UDP | 1904 | 1904 | 0 | PASS |
| Swofty7 | 239 | 0 | 0 | PASS |
| Mixed7 | 2109 | 2106 | 2337 | PASS |
| Swofty9 | 241 | 0 | 0 | PASS |
| Mixed9 | 2109 | 2106 | 2336 | PASS |
| Swofty10 | 239 | 0 | 0 | PASS |
| Mixed10 | 2109 | 2106 | 2336 | PASS |


La GUI effettiva è stata azionata con Computer Use su una propria istanza Debug
isolata e publisher privato SDK 10: Stop Automatic dal pulsante, hotkey inattiva
rifiutata, Reset dopo Saved, nuova epoca e nuovo file, Stop con Ctrl+Shift+R,
due export corretti, pagina Storage e Protect con Delete disabilitato. Due
catture complete/verificate da 1153 e
895 frame, zero UDP/losses, epoche 0 e 1,
nessuna riapertura sulla stessa chiave. Config/porta di test separati, HUD disattivi;
uscita normale temporizzata. È prova sintetica della UI, non prova del gioco reale. La prova funzionale precede soltanto l’aggiunta finale dell’indicatore ON/OFF del budget; backend invariato. Il toggle è verificato separatamente nella Release finale, con disattivazione e riattivazione persistite.

## Prestazioni e limiti delle misure

EXE dei sei benchmark v7.2 preservati ed eseguiti sullo stesso host prima delle
nuove misure; carico desktop, orari e cache non controllati. I numeri descrivono
queste esecuzioni e non dimostrano causalità o superiorità statistica.

| Caso | Metrica/unità | v7.2 | v7.3 |
| --- | --- | --- | --- |
| intelligence/engine | mean_ns_per_frame | 1444.0 | 794.0 |
| intelligence/normalize_snapshot | mean_ns | 481.7 | 398.5 |
| recording/single_segment | mean_write_ms | 28.314 | 21.246 |
| recording/forced_rotation | mean_write_ms | 142.57 | 181.841 |
| recording/long_simulated_session | mean_write_ms | 465.417 | 446.86 |
| sources/mixed_hud_and_analysis | mean_ns | 1237.2 | 838.7 |
| parser/parser | mean_ns | 67.24 | 48.13 |


Latenze del comando Stop correlate al suo ID; microsecondi:

| Run | Presa in carico µs | Stop→Saved µs |
| --- | --- | --- |
| command_run_0 | 39 | 11836 |
| command_run_1 | 6 | 10953 |
| command_run_2 | 5 | 11298 |


Catalogo sintetico 20 catture: picco heap Rust richiesto
404810 B,
48473 allocazioni/reallocazioni,
residui 0 B; JSON 37622 B.
Guardia per record: 26.973 ns medi su 100.000
chiamate. Heap richiesto esclude OS/COM/GPU e non equivale a working set.

Demo nativa separata, un Halo, 60 Hz configurati, 12 s per versione, recorder
Disabled e inventario reale read-only attivo in v7.3:

| Metrica/unità indicata nel nome | v7.2 | v7.3 |
| --- | --- | --- |
| draw_cpu_ms_p50 | 2.5296 | 2.5456 |
| draw_cpu_ms_p95 | 3.0176 | 3.0364 |
| frame_interval_ms_p95 | 17.081699999999998 | 17.0646 |
| frame_interval_ms_p99 | 17.135399999999997 | 17.171300000000002 |
| gpu_ms_p95 | 6.371328 | 6.025216 |
| process_cpu_percent | 1.7576336314841026 | 1.9854864600874444 |
| working_set_bytes | 70348800 | 73580544 |
| presentation_failures | 0 | 0 |


Tempi di coda/analisi del receiver e tutte le distribuzioni, allocazioni, throughput,
pipeline recorder e contatori sono nel [confronto JSON](RIE_V7_3_BENCHMARK_COMPARISON.json)
e nel [report benchmark](RIE_V7_3_BENCHMARK_REPORT.md). Nessuna scansione/hashing
si trova nei thread UI/UDP/RIE. **FPS del gioco e latenza ottica non misurati**;
receive→Present submission non è latenza producer→display. I benchmark sintetici
non sono endurance reale né validazione della guida.

## Identità, preservazione e file modificati

Application **0.2.0**, algoritmo **rie-deterministic-7.3**, schema **2**.
Build ID **`rie-07bcea3df586-0.2.0-a50540438087317f-release`**. Release GNU x86_64, `test_sources=false`,
HEAD `07bcea3df586ccb6a77e41e5a91d6d1ad2c51be4`, branch `feature/swofty-telemetry`,
working tree volutamente dirty, nessun commit/push. Avvio:
[Avvia-RIE-v7.3.cmd](../Avvia-RIE-v7.3.cmd), target isolato sotto
`.cache/rie-v7-3-20261210-6a1e/target/release`.

| Binario | Byte | SHA-256 |
| --- | --- | --- |
| f1-halo-telemetry.exe | 4199424 | 690568e9fc7d0421db30f32241fb099d83ec18e8f2ec6f0ab3fd5fbcccf2f22c |
| race-intelligence.exe | 3214336 | 153ca90478435f9b85a669bc0d107641c7cd673a11639653ca275aa15a5c5a10 |
| f1-telemetry-gateway.exe | 622080 | 43354dce585607bc945cbc794779c57572801e6a7dc3fd36b14a93f46c39d7ed |


Launcher: verifica esistenza, mutex istanza, SHA app+CLI e identità build/schema/
profilo/target senza fallback; **7/7** prove guard PASS, inclusi file mancanti,
hash errato, identità errata e mutex posseduto dal test. Nessun EXE non verificato
eseguito. **364 originali** invariati SHA-256, dimensioni e mtime, inclusi preferenze,
provider/addon, dataset e vecchi binari. **129 input compilati** congelati;
HEAD/branch e i **205 file exports** invariati. Evidenza:
[preservation-verified.json](../.cache/rie-v7-3-20261210-6a1e/release-qa/preservation-verified.json).

Modifiche recorder: `src/intelligence/recorder_control.rs`, nuovo
`recorder_diagnostics.rs`, integrazione `src/app/mod.rs`, `panel.rs`,
`intelligence/mod.rs`, `udp/mod.rs`. Storage separato: nuovi `storage.rs`,
`storage/platform.rs`, `storage/tests.rs`, policy
`validation/protected-datasets-v7.3.json`; collegamenti settings, pagina/theme/layout,
CLI inventario e guard writer in `segmented.rs`. Altri file: `analysis.rs`
(sola versione), `Cargo.toml` (bench), `benches/recording.rs`, nuovo
`benches/storage.rs`, `build.rs`, `scripts/Build.ps1`, helper temporaneo di
`tests/intelligence.rs`, launcher e documentazione. Nessuna nuova dipendenza.

## Limiti residui e prossimo passo

Creazione fisica di symlink non disponibile su questo host (Windows 1314):
la barriera generica FILE_ATTRIBUTE_REPARSE_POINT è implementata ed esercitata
con junction, senza attraversamento; non si dichiara eseguito il caso fisico
symlink. Filesystem alternativi, perdita alimentazione e sforamento causato da
altri processi non sono certificati. Non è stato riempito realmente il disco.
Le prove di cleanup sono su dati sintetici sacrificabili; nessuna cleanup reale.
La scansione ha limiti documentati e `verified` del catalogo si basa sui metadati
persistiti; nuova verifica integrale avviene prima del cleanup.

Rimangono i test reali **A Swofty Automatic, B Swofty Manual, C due UDP/Mixed,
D storage sacrificabile**, più **Test 5 Cold Start** e prove residue precedenti.
Non servono nuovi giri completi per ridimostrare la sola transizione già
recuperata del Test 4. Nessuna apertura del gate Fase 2, retention automatica,
compressione, coach, apprendimento o AI. Il piano operativo è nel documento
dedicato; l'utente mantiene il controllo del gioco e dei processi originali.
