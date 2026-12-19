# RIE v7.3 — V6-C: audit finale E0/E1/E2, Gateway UDP Restart

Data: **14 dicembre 2026**, Europe/Rome, UTC+01:00.

## 1. Executive summary

**V6-C complessivo PARTIAL. Validation Gate globale CLOSED. Fase 2 CLOSED.**

La nuova prova dimostra un ritorno UDP EA accepted e Ready dopo un gap reale
di **113,154353 s**, mantenendo Saved, sospensione Automatic, stessa SessionKey
e un solo Capture ID. Il journal copre integralmente la finestra e non contiene
nuovi Start. È dimostrata anche una valutazione del lifecycle post-ritorno.

E2 è però **nuovamente Stale**: l'ultimo accepted risale a oltre 4,22 s prima
dell'export. Il segnale valutato dal lifecycle post-ritorno è aggiornato rispetto
a E1, ma già cached; non è conservato uno snapshot Recorder/lifecycle fresco
nella finestra Ready. La causa fisica della seconda cessazione del flusso non
è determinata. Non si confondono interruzione della telemetria e riarmo Recorder.

**Integrità e replay normalizzato PASS. Protezione persistente FAIL:** il nuovo
dataset è nell'archivio della candidata, privo di registro Protected, ed è
classificato non protetto/eliminabile da due inventari indipendenti. Nessuna
protezione è stata applicata durante l'audit e nessun originale è stato riscritto.

## 2. Identificazione dei tre export e baseline

Branch `feature/swofty-telemetry`, HEAD `c7f03e8706057c237d9c8cc840f02caf961fe836`.
Git inizialmente pulito. Algoritmo `rie-deterministic-7.3`, app 0.2.0, Frame 2.
Build recorder/analisi/esportatore verificata:
**`rie-36e033e9e8cc-0.2.0-64b66b41be7078a3-release`**, release GNU, test_sources=false.
La revisione precedente nel Build ID identifica l'artefatto compilato, non una
nuova build dopo il commit/merge. Non è stato ricompilato nulla.

I percorsi relativi exports/ nella richiesta sono risolti tramite i percorsi
assoluti forniti e capture_identity: gli originali effettivi sono sotto
`.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/`.
Non sono i file nell'archivio omonimo exports/ della radice del progetto.

| Export originale | Ora export, Europe/Rome | Byte | SHA-256 |
| --- | --- | ---: | --- |
| [E0: sessione-1797239771675-20440-1.report.json](../.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/sessione-1797239771675-20440-1.report.json) | 2026-12-14T10:16:11.675+01:00 | 118516 | `9cbb06ef0b135a8f79eed90f6680cd1a6c3e885dbc744b8b28fc0277e0ae92d5` |
| [E1: sessione-1797239844217-20440-2.report.json](../.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/sessione-1797239844217-20440-2.report.json) | 2026-12-14T10:17:24.217+01:00 | 122377 | `4460f4748ba1aa5a6e514573b47b524907786a214669bfeccbfa19e904003687` |
| [E2: sessione-1797239892852-20440-3.report.json](../.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/sessione-1797239892852-20440-3.report.json) | 2026-12-14T10:18:12.852+01:00 | 127525 | `2645e797d6fedd8e6ae799a14754b2fc34d8727d36aedc88eb27205010c7b384` |

Associazione oggettiva comune: **Capture ID `18f11405a8b93900-4fd8`**,
PID recorder/esportatore/runtime **20440**, manifest.recording_id e identità
dei sidecar concordanti; finalizzazione dichiarata true in tutti e tre gli export.
L'identità completa capture_identity è identica, non soltanto il nome del file.
Anche i timestamp numerici nei tre nomi coincidono con export.exported_unix_ms.

Capture path: [sessione-1797239740833-20440-0.f1rie](../.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/sessione-1797239740833-20440-0.f1rie).
[Manifest](../.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/sessione-1797239740833-20440-0.f1rie.manifest.json),
[run](../.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/sessione-1797239740833-20440-0.f1rie.run.json),
[diagnostica](../.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/sessione-1797239740833-20440-0.f1rie.diagnostics.json).

SHA app candidata `4f195366017f9e454d0f5b707df2954e57199061aa4537200041a64f40f72a7b`,
FNV effettivo `fccdc4b82471314f`, uguale all'identità registrata. CLI offline:
SHA `194a4619dc2dcf78816969d2d16ce36e36da1f4823838d920f85d4b227277f21`.
La release storica `rie-07bcea3df586-0.2.0-a50540438087317f-release` e i suoi tre
binari sono verificati e conservati separatamente. Nessuna attribuzione della
nuova prova alla precedente build. I 130 input compilati della candidata concordano
con la mappa sorgenti validata; tutti gli UID sono confrontati come interi esatti
Python, senza conversioni double. Nei derivati di audit l'UID è una stringa decimale.

## 3. Confronto E0/E1/E2

La notazione **K** indica la tupla completa **`(0, 8771691521105201819, 2, false)`**.
Tutti i monotonic_us seguenti appartengono al clock del medesimo processo 20440.

| Campo | E0 | E1 | E2 |
| --- | --- | --- | --- |
| Export unix_ms | 1797239771675 | 1797239844217 | 1797239892852 |
| Snapshot runtime monotonic_us | 663690621 | 736232317 | 784867620 |
| Build ID | Build candidata §2 | Build candidata §2 | Build candidata §2 |
| Capture ID | 18f11405a8b93900-4fd8 | 18f11405a8b93900-4fd8 | 18f11405a8b93900-4fd8 |
| Applied mode | Automatic | Automatic | Automatic |
| Phase / verified | Saved / finalizzazione verificata | Saved / finalizzazione verificata | Saved / finalizzazione verificata |
| Automatic suspended / explicit block | true / true | true / true | true / true |
| Current Signal key | K | K | K |
| Blocked key | K | K | K |
| Explicit block key | K | K | K |
| Last lifecycle key | K | K | K |
| Last lifecycle: numero valutazione | 18605 | 20882 | 22412 |
| Last lifecycle: observation_sequence | 8257 | 8329 | 9810 |
| Last lifecycle: evaluated monotonic_us | 663657961 | 736198865 | 784834317 |
| Last lifecycle: signal_age_us | 167080 | 72707983 | 4189478 |
| Last lifecycle: valid_at_observation | true | false | false |
| Current observation sequence | 8258 | 8329 | 9810 |
| Current observed / processed us | 663673998 / 663674016 | 736006569 / 736006586 | 783878100 / 783878115 |
| Observation kind | RepublishedSnapshot | CachedSignal | CachedSignal |
| New receipt / republished snapshot | false / true | false / true | false / true |
| Original EA received monotonic_us | 663490881 | 663490881 | 780644839 |
| EA accepted al Signal | 7615 | 7615 | 9049 |
| EA age_us al nuovo export | 199740 | 72741436 | 4222780 |
| EA fresh at observation / export | true / true | false / false | false / false |
| Valid at observation / export | true / true | false / false | false / false |
| Session age_us | 199915 | 72741611 | 4520862 |
| Paused / ended nel Signal | false / false | false / false | false / false |
| UDP stato | Ready | Stale | Stale |
| UDP received / accepted | 8525 / 7615 | 8525 / 7615 | 10115 / 9049 |
| Ultimo accepted mono us | 663490881 | 663490881 | 780644839 |
| Ultimo accepted: frame / packet | 1216 / 16 | 1216 / 16 | 1445 / 16 |
| TTL deadline mono us | 663990881 | 663990881 | 781144839 |
| Stale osservato mono us | null | 664051771 | 781206997 |
| Pubblicazione UDP mono us | 663673959 | 736198871 | 784834324 |
| Età pubblicazione UDP us | 16662 | 33446 | 33296 |
| Eventi / transizioni / espulsioni | 7 / 5 / 0 | 8 / 6 / 0 | 10 / 8 / 0 |
| SessionReset lifetime / epoch | 1 / 0 | 1 / 0 | 1 / 0 |
| Captures opened / Lifecycle attempts | 1 / 1 | 1 / 1 | 1 / 1 |
| Journal eventi / omessi | 23 / 0 | 31 / 0 | 35 / 0 |
| Primo accepted dopo gap oggetto del test | Non ancora avvenuto | Non ancora avvenuto | 776645234 us; accepted 7616; frame 1217; packet 3 |
| Gap accepted-to-accepted oggetto del test | Non ancora chiuso | Non ancora chiuso | 113154353 us |

E0/E1 conservano anche un last_gap precedente di **10.186.218 us**, interno alla
cattura e anteriore a Saved. Non viene scambiato con la riconnessione richiesta.
Nessuna espulsione del ring, nessuno skip di pubblicazione, nessun input perso
nella coda analitica e nessuna omissione journal in E0/E1/E2. In E0 l'ultima
valutazione è una osservazione indietro: normale distinzione tra lettura e
valutazione, senza promuovere automaticamente la sequenza più recente a valutata.

## 4. Timeline cronologica completa conservata

La tabella unisce tutti i **35 eventi journal** e i **10 eventi UDP** di E2,
più gli estremi accepted e le osservazioni runtime utili. I prefissi UDP e
journal di E0/E1 sono identici e integralmente conservati in E2. L'ora civile
proviene dal campo originale unix_ms, quando disponibile; non è ricostruita dal
nome del file. La data di tutte le righe è 14 dicembre 2026, Europe/Rome.

| Ora osservata | Monotonic us | Evidenza |
| --- | ---: | --- |
| 10:05:07.985 | 753 | UDP #1 Missing → Missing · ReceiverStarted |
| 10:05:47.620 | 39635560 | Journal #1 Configure · Api · requested · Idle |
| 10:05:47.620 | 39635562 | Journal #1 Configure · Api · enqueued · Idle |
| 10:05:47.639 | 39654739 | Journal #1 Configure · Api · worker_received · Idle |
| 10:05:47.639 | 39654740 | Journal #1 Configure · Api · accepted · Idle |
| 10:12:49.596 | 461612139 | Journal #2 Configure · Api · requested · Idle |
| 10:12:49.596 | 461612143 | Journal #2 Configure · Api · enqueued · Idle |
| 10:12:49.621 | 461636710 | Journal #2 Configure · Api · worker_received · Idle |
| 10:12:49.621 | 461636711 | Journal #2 Configure · Api · accepted · Idle |
| 10:14:33.315 | 565330503 | UDP #2 Missing → Ready · AcceptedPacket |
| 10:14:33.877 | 565892895 | UDP #3 Ready → Stale · SilenceObserved |
| 10:15:40.505 | 632520751 | UDP #4 Stale → Stale · SessionReset |
| 10:15:40.505 | 632520751 | UDP #5 Stale → Ready · AcceptedPacket |
| 10:15:40.833 | 632848217 | Journal #3 Start · Lifecycle · worker_received · Idle |
| 10:15:40.833 | 632848222 | Journal #3 Start · Lifecycle · transition · Starting · Starting |
| 10:15:40.846 | 632861629 | Journal #3 Start · Lifecycle · accepted · Recording · Capture opened |
| 10:15:47.144 | 639159216 | UDP #6 Ready → Stale · SilenceObserved |
| 10:15:56.767 | 648783071 | UDP #7 Stale → Ready · AcceptedPacket |
| 10:16:07.261 | 659277080 | Journal #4 Stop · Hotkey · requested · Recording |
| 10:16:07.261 | 659277083 | Journal #4 Stop · Hotkey · enqueued · StopRequested |
| 10:16:07.265 | 659280242 | Journal #4 Stop · Hotkey · worker_received · StopRequested |
| 10:16:07.265 | 659280243 | Journal #4 Stop · Hotkey · accepted · StopRequested |
| 10:16:07.265 | 659280245 | Journal #4 Stop · Hotkey · transition · Draining · Draining |
| 10:16:07.265 | 659280337 | Journal #4 Stop · Hotkey · transition · Finalizing · Finalizing |
| 10:16:07.297 | 659312515 | Journal #4 Stop · Hotkey · transition · Verifying · Verifying |
| 10:16:07.430 | 659445922 | Journal #4 Stop · Hotkey · completed · Saved · Saved · verified |
| Unix non campionato / deadline teorica | 663490881 | Ultimo accepted prima del gap; frame 1216, packet 16 |
| 10:16:11.651 | 663666573 | Journal #5 Export · Ui · requested · Saved |
| 10:16:11.651 | 663666576 | Journal #5 Export · Ui · enqueued · Saved |
| 10:16:11.673 | 663689023 | Journal #5 Export · Ui · worker_received · Saved |
| 10:16:11.673 | 663689025 | Journal #5 Export · Ui · accepted · Saved |
| 10:16:11.675 | 663690621 | E0 · snapshot runtime del nuovo export |
| Unix non campionato / deadline teorica | 663990881 | Deadline teorica FAST_TTL del gap principale |
| 10:16:12.036 | 664051771 | UDP #8 Ready → Stale · SilenceObserved |
| 10:16:16.100 | 668115639 | Journal #6 OpenFolder · Ui · requested · Saved |
| 10:16:16.100 | 668115642 | Journal #6 OpenFolder · Ui · enqueued · Saved |
| 10:16:16.122 | 668137470 | Journal #6 OpenFolder · Ui · worker_received · Saved |
| 10:16:16.122 | 668137473 | Journal #6 OpenFolder · Ui · accepted · Saved |
| 10:17:24.193 | 736208135 | Journal #7 Export · Ui · requested · Saved |
| 10:17:24.193 | 736208138 | Journal #7 Export · Ui · enqueued · Saved |
| 10:17:24.215 | 736230994 | Journal #7 Export · Ui · worker_received · Saved |
| 10:17:24.215 | 736230996 | Journal #7 Export · Ui · accepted · Saved |
| 10:17:24.217 | 736232317 | E1 · snapshot runtime del nuovo export |
| Unix non campionato / deadline teorica | 776645234 | Primo accepted al ritorno; frame 1217, packet 3 |
| 10:18:04.630 | 776645240 | UDP #9 Stale → Ready · AcceptedPacket |
| Unix non campionato / deadline teorica | 780644839 | Ultimo accepted prima del secondo Stale; frame 1445, packet 16 |
| Unix non campionato / deadline teorica | 781144839 | Deadline teorica FAST_TTL del secondo Stale |
| 10:18:09.191 | 781206997 | UDP #10 Ready → Stale · SilenceObserved |
| Unix non campionato / deadline teorica | 783878100 | Nuova osservazione analitica 9810, già CachedSignal |
| 10:18:12.819 | 784834317 | Lifecycle valutazione 22412 dell’osservazione 9810, blocco presente |
| 10:18:12.844 | 784859467 | Journal #8 Export · Ui · requested · Saved |
| 10:18:12.844 | 784859470 | Journal #8 Export · Ui · enqueued · Saved |
| 10:18:12.851 | 784866414 | Journal #8 Export · Ui · worker_received · Saved |
| 10:18:12.851 | 784866416 | Journal #8 Export · Ui · accepted · Saved |
| 10:18:12.852 | 784867620 | E2 · snapshot runtime del nuovo export |

L'ultimo accepted prima del gap è osservato a **10:16:11.475** (1 us dopo
l'Instant socket); il primo al ritorno è osservato a **10:18:04.630** (6 us
dopo l'Instant socket). Le deadline civili corrispondono circa a 10:16:11.975
e 10:18:09.129; sono correlazioni teoriche, non nuove osservazioni Unix.

Ulteriore riscontro OS acquisito durante l'audit: gateway **PID 7364**, creato
alle **10:17:52.295011**, ancora presente alla lettura; RIE PID 20440 creato
alle 10:05:07.850488. Il gateway effettivo è `target/release/f1-telemetry-gateway.exe`,
non il diverso EXE prodotto nella directory candidata. La creazione precede il
primo accepted di circa 12,335 s: non è il timestamp della riconnessione.
La lettura attuale non ricostruisce Ctrl+C, la precedente istanza o l'esatta
durata del processo fermo. Nessun programma è stato avviato o riavviato qui.

## 5. Certificazione delle transizioni UDP

Il percorso qualificante è **Ready in E0; Stale evento 8; Ready evento 9**.
L'evento 9 è causato da accepted reale, con contatore 7615 → 7616 e received
8525 → 8526. I due endpoint hanno identici epoch 0, UID 8771691521105201819
e generation 2. È prova EA UDP, indipendente da Live/Official.

Il gap è **776645234 − 663490881 = 113154353 us = 113,154353 s**. Misura il
tempo monotono fra due pacchetti accepted al consumer RIE. Non misura soltanto
la permanenza del processo gateway chiuso, il periodo di Stale, il tempo del
gioco o una finestra di 3–5 s dichiarata a priori. Parte già circa 200 ms prima
di E0. La prima osservazione Stale è 60.890 us dopo la deadline teorica.

Il ritorno non è un singolo pacchetto isolato: entro l'ultimo accepted la
ricezione aumenta di **1.590** e accepted di **1.434** rispetto a E1. Il tratto
tra primo e ultimo accepted al ritorno dura **3,999605 s**. I frame avanzano
1216 → 1217 → 1445 e il clock EA 20,31902503967285 → 24,137157440185547 s.
Il primo evento di ritorno conserva ancora il clock precedente; l'avanzamento
è dimostrato dai pacchetti successivi, non inventato nel primo.

L'unico SessionReset del ring avviene molto prima di Start, passando dall'UID
iniziale null/generation 1 alla sessione valida/generation 2. Rimane 1 in tutti
gli export; nessun SourceReset o cambio epoch viene osservato nella manovra.

## 6. Perché E2 è nuovamente Stale

**Meccanismo dimostrato:** l'ultimo accepted è a 780644839 us, osservato alle
10:18:08.629. La deadline è 781144839 us. Il secondo Stale è osservato a
781206997 us, **10:18:09.191**, 62.158 us dopo la deadline. E2 arriva alle
10:18:12.852, con EA age **4.222.780 us** nel Signal e **4.222.781 us** nella
traccia UDP. La differenza di 1 us è la quantizzazione/copia dei metadati.

La pubblicazione UDP di E2 è recente: **33.296 us** prima dell'export, zero
publication_skips. Al suo cutoff, received=10115 e accepted=9049 coincidono
esattamente con i contatori riportati nell'ultimo accepted. Non risultano
datagrammi ulteriori ricevuti e scartati dopo quel pacchetto; non è soltanto
un'etichetta Stale rimasta indietro per secondi. Il limite temporale della
conclusione è la pubblicazione: gli ultimi 33,296 ms prima del clic non sono
una cattura separata di rete.

| Ipotesi | Riscontro / limite |
| --- | --- |
| Gateway nuovamente terminato/riavviato | Nessun evento contemporaneo che lo dimostri; il PID 7364, nato prima del ritorno, è ancora presente nella successiva lettura OS. Non si attribuisce una nuova terminazione al secondo Stale |
| Gioco in pausa o telemetria sospesa | Signal paused=false, ended=false e log session_paused/network_paused=false; sono ultimi valori ricevuti. Non dimostrano lo stato fisico del gioco dopo l'ultimo pacchetto né escludono una sospensione esterna |
| Nessun nuovo datagramma al receiver | Dimostrato fino alla pubblicazione UDP E2 dai contatori dell'ultimo accepted uguali ai totali correnti |
| Ricevuti ma non accepted dopo l'ultimo accepted | Non osservato: i due totali received coincidono. I 156 received senza accepted nell'intero intervallo E1/E2 non vengono attribuiti alla fase finale senza dati per-pacchetto |
| Pubblicazione diagnostica in ritardo | Non spiega la stale age di oltre 4 s: pubblicazione vecchia di soli 33,296 ms e nessuno skip |
| Fine/cambio sessione EA | Nessun cambio chiave, epoch o generation, nessun nuovo reset; ended=false. Un evento futuro non ricevuto non è conoscibile |
| Altra causa fisica | Perdita upstream, sospensione dell'invio o del relay non sono distinguibili dai soli tre export. Nessuna causa unica viene scelta |

Il log già presente del PID 20440 aggiunge Ready/EaActive alle **10:18:05.218**,
received=8690, e Stale/EaTemporarilyUnavailable alle **10:18:10.220**,
received=10115. In entrambi i flag pausa sono false. Sono osservazioni di
sorgente, non un journal delle chiavi valutate dal Recorder. Il diagnostics.json
AppData è del 13 dicembre e non viene usato come snapshot di questa prova.

## 7. SessionKey e freschezza

Tutte le chiavi corrente, blocked, explicit_block e last lifecycle sono
**(0, 8771691521105201819, 2, false)** in E0/E1/E2. Anche tutti i 6016 frame
normalizzati hanno la medesima chiave, source Udp, timeline 0 e car 21.
Non viene combinato un UID HUD con un'epoca o generation del vecchio run.

E2 non contiene soltanto la vecchia ricezione di E1: original EA receipt passa
663490881 → **780644839 us**, accepted osservato 7615 → **9049**, observation
sequence 8329 → **9810**. Il timestamp originale e il contatore coincidono
con l'ultimo accepted effettivo della traccia UDP. Questo dimostra un contesto
EA post-ritorno arrivato sul percorso analitico autorevole del Recorder.

La ripubblicazione 9810 avviene tuttavia a **783878100 us**, quando il suo
ultimo EA è già vecchio di oltre 3,23 s. kind=CachedSignal,
new_ea_receipt=false, republished_snapshot=true, valid_at_observation=false;
al momento E2 anche fresh_at_export e valid_at_export sono false. Il flag
new_ea_receipt=false della ripubblicazione non annulla le ricezioni precedenti.

**Criterio D INCONCLUSIVE:** identità invariata dimostrata, freschezza E2
esplicitamente assente. Un precedente snapshot Recorder completo e fresco nel
tratto Ready non è conservato. Il Ready del receiver o il log HUD non vengono
promossi a prova di un Signal/lifecycle fresco. E0 era fresco (199.740 us),
E1 era cached (72.741.436 us); nessun timestamp corrente ringiovanisce E2.

## 8. Lifecycle post-riconnessione e blocco Automatic

**La valutazione post-ritorno è dimostrata, nel suo preciso perimetro.**
Last lifecycle evaluation 22412 riferisce observation_sequence **9810**,
identica al Current Signal, evaluated=**784834317 us / 10:18:12.819**.
È successiva alla ricezione di ritorno 776645234 us di **8,189083 s** e alla
nuova osservazione 783878100 us. La sua età 4.189.478 us permette inoltre di
ricostruire il received valutato: **784834317 − 4189478 = 780644839 us**, proprio
il nuovo EA post-ritorno, non la ricezione di E1.

La chiave valutata è K; blocked_key_before=K, explicit_block_before=true e
lo snapshot finale conserva explicit_block/automatic_suspended=true. Nel codice
validato la valutazione diagnostica è registrata soltanto quando il lifecycle
esistente legge davvero un Signal; l'export non invoca lifecycle aggiuntivi.
La sequenza e il timestamp danno quindi una prova più forte della sola key uguale.

**E PASS per valutazione post-ritorno e mantenimento del blocco.** Questo PASS
non certifica una valutazione fresca durante Ready: il segnale valutato è già
cached e valid_at_observation=false. Quel sottorequisito resta non provato in D;
non viene usato il PASS E per dichiarare il PASS complessivo.

## 9. Assenza di nuovi Start e registrazioni

Il journal finale conserva **35 eventi, omitted_events=0**, dal Configure #1
al nuovo Export #8 accepted; i journal E0/E1 sono prefissi esatti di 23/31 eventi.
Anchor **Saved · verified #4, Hotkey, 659445922 us / 10:16:07.430** presente.
Start Lifecycle #3 e Capture opened sono unici e precedono lo Stop.
Sono stati controllati anche eventi con Capture ID null e gli eventi precedenti
all'apertura; nessun filtro ristretto al solo ID selezionato nasconde Start.

Dopo Saved compaiono soltanto Export #5, OpenFolder #6, Export #7 ed Export #8,
con consegna/accettazione conservate. captures_opened=1 e lifecycle_start_attempts=1
restano invariati. Mode Automatic, phase Saved, sospensione e ID restano uguali.
La finestra Saved–E2 dura **125,421698 s**. Stop–Saved richiede **168,842 ms**.

L'archivio effettivo contiene **una cattura, sette file**, nessun altro ID;
l'archivio exports/ della radice contiene le 41 catture precedenti, nessuna nuova
creata dopo Saved di questa prova. Il confronto non trova catture persistite
successive e i contatori lifetime del medesimo servizio escludono ulteriori
aperture interne nella finestra. Non è una promessa sull'intero filesystem o
su futuri processi differenti. Criterio F PASS nel perimetro documentato.

## 10. Integrità, replay e protezione

Un segmento completo di **29.151.704 B**, 6016 frame, 6641 raw, zero input persi;
header/footer/manifest/diagnostica concordanti, integrity_verified=true.
Verificati indipendentemente tutti i **12.659 record** e checksum, ordine
monotono, identità, dimensioni e FNV-1a64 segmento **65c6ded3fdede34d**.
Nessun footer mancante, coda troncata, segmento mancante o unfinished.

SHA-256 segmento: `777fa0a5209a06398c2433476a8c8e163674f12a92a22688dda40f0a89ffaf60`.

**Intera analysis E0 = E1 = E2 = run = nuovo replay normalizzato**, senza
tolleranze o campi esclusi. Anche l'intero payload storico degli export,
rimossi solo export/recorder_commands/runtime_diagnostics, è identico al run.
Manifest uguale al manifest riletto dal replay. La differenza nota esterna
all'analysis è source_epoch_start/end null nella capture_identity ricostruita
dalla CLI, contro 0 nei run/export; tutti i frame mantengono epoch 0.

Raw reparse: 6641 raw, 6016 accepted del parser offline, un solo UID, zero
loss/context marker registrati. **307 differenze JSON raw/normalizzato**
conservate, fra cui generation 1 contro 2, unique_input_samples 962 contro 963
e routing dichiarato assente nel raw reparse. Non vengono cancellate o rese
equivalenti; il parser nuovo parte dallo stato presente nel file, senza
ricreare lo stato prima di Start. Il raw si ferma a 659280207 us: non può
contenere i pacchetti del ritorno dopo Saved. Nessun recupero fittizio di quel periodo.

**Protected FAIL, fatto operativo separato dall'integrità.** Due processi CLI
indipendenti rileggono lo stesso dataset con complete=true, verified=true,
protected=false, protection_locked=false, deletion_block=null, dependencies=[].
Tutti i **29.645.444 B** del gruppo sono unprotected/reclaimable nell'inventario
offline; protected_bytes=0. Il registro
`.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/.f1rie-protection.json`
non esiste. Il registro exports/ della radice appartiene a un altro archivio
e non protegge automaticamente il dataset della candidata.

Non è stato tentato alcun Delete o Protect. Il vecchio PASS della protezione
del diverso Capture ID 18f0c71f36f519d4-3d08 rimane storico, non viene trasferito
al nuovo ID. Fonte: i due inventari freschi dell'archivio corretto.

Sette comandi offline con la CLI release già disponibile, tutti exit 0:
build-info, analyze, timeline, reparse-udp, due inventory della candidata e
un inventory della radice. **55 controlli di coerenza dell'audit** verificano i
fatti attesi, inclusa la protezione assente; non sono 55 criteri V6-C PASS o
nuovi test Rust. Nessun Cargo/check/test/build o prova sintetica nuova.

## 11. Eventuali bug confermati

**Nessun nuovo bug Recorder, parsing o riarmo confermato.** Non risulta alcun
Start indesiderato. Il secondo Stale documenta una cessazione del traffico
osservabile, con causa fisica non identificata: non è attribuito al Recorder.
La protezione assente è un rilievo operativo certo; non dimostra da sola un
malfunzionamento del comando Protect o un tentativo fallito dell'utente.
Nessun hotfix, modifica della policy o nuova build è giustificato da questi dati.

## 12. Matrice di certificazione A–H

| Criterio | Esito | Motivazione / limite |
| --- | --- | --- |
| A. Automatic Start e Stop & Save | **PASS** | Start #3 Lifecycle, Stop #4 Hotkey, drain/finalizzazione/verifica e Saved sul corretto ID |
| B. Saved persistente dopo riconnessione | **PASS** | E2 dopo Ready conserva Saved/verified, sospensione e ID; journal completo |
| C. UDP Ready → Stale → Ready | **PASS** | Evento 8 Stale, evento 9 Ready con nuovo accepted; il successivo Stale 10 non cancella il ritorno |
| D. SessionKey invariata e fresca | **INCONCLUSIVE** | Tupla invariata e contesto EA aggiornato dimostrati; in E2 e nella valutazione conservata la freschezza è falsa. Snapshot Recorder fresco nel tratto Ready non conservato |
| E. Lifecycle post-ritorno e blocco Automatic | **PASS nel perimetro §8** | Valutazione reale dell'osservazione post-ritorno 9810 e del suo nuovo received; blocco mantenuto. Valutazione fresca durante Ready non certificata, vedi D |
| F. Nessun nuovo Start o Capture ID | **PASS** | Journal senza omissioni, anchor Saved, contatori 1/1 e inventari senza altri ID nuovi |
| G. Integrità, replay e Protected | **FAIL** | Integrità/replay PASS; Protected false nell'archivio effettivo, due riletture indipendenti |
| H. V6-C complessivo | **PARTIAL** | Riconnessione e mantenimento Recorder dimostrati; freschezza qualificante e protezione restano da chiudere |

## 13. Limiti residui e conservazione

La prova non conserva orari Ctrl+C/avvio della precedente istanza gateway o
console del relay; il gap di 113,154353 s non equivale alla durata del processo
spento. Non esiste un journal completo per-pacchetto dopo Stop: i soli header
conservati non permettono di decodificare la causa dell'evento EA di ritorno.
I flag pausa/fine ricevuti non sono una lettura indipendente del gioco durante
il successivo silenzio. RIE, F1 e gateway sono soltanto osservati in lettura.

Non è dimostrato un successivo periodo di almeno 10 s di telemetria continua:
il tratto accepted documentato dopo il ritorno dura circa 4 s. Non è dimostrata
una nuova finestra gateway di soli 3–5 s. Questi limiti restano espliciti.
Il requisito fresco non viene dedotto dal solo passare del tempo o da una
UI Ready; il comportamento Recorder dimostrato non viene invalidato dal silenzio.

La cattura contiene zero giri e driving=false: non certifica prestazioni,
riferimenti o coach. I requisiti globali residui, inclusi quelli di ambiente,
annotazioni indipendenti, endurance e prestazioni, mantengono i gate chiusi.

Baseline di **960 originali**: archivio candidata, 323 file exports/ della
radice, sorgenti, binari, registri e certificazioni storiche. Verifica finale:
959 originali invariati; unica modifica originale autorizzata, la sezione
corrente di PROJECT_STATUS. Prefisso e tutte le sezioni storiche da «Recorder
e storage RIE v7.3» preservati byte per byte. I log attivi AppData sono copiati
come evidenze con metadati di lettura, separati dal vincolo sugli immutabili.
Nuovi output solo nella nuova directory .cache e in questo documento.

Durante l'audit il RIE già attivo aggiorna autonomamente AppData: il log
72932 → 102817 B conserva integralmente il prefisso e aggiunge sette eventi,
tutti dopo E2. Alle **10:39:58.273** settings_applied osserva session_paused=true;
alle **10:41:52.265** session_count passa a **3**. La copia successiva di
settings.json dichiara Recorder **Manual**. Questi dati non vengono retrodatati
alla finestra 10:18:04–10:18:12 né usati per attribuire il secondo Stale a pausa.
Non contengono runtime_diagnostics o valutazioni Recorder e non chiudono D.
L'archivio candidata conserva i sette originali e rimane senza registro Protected.
[Copie e riesame degli aggiornamenti runtime](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/runtime-after-audit.json).

Nessuna modifica Rust/UI/gateway, build, nuovo test reale, Reset, registrazione,
riavvio, modifica Protected/dataset, cancellazione/migrazione, commit/push o v7.4.

## 14. Decisione finale V6-C e recuperabilità delle prove

**PARTIAL**, con A/B/C/E/F dimostrati nei perimetri della matrice, D INCONCLUSIVE
e G FAIL per la protezione persistente. Nessuna apertura del Validation Gate
globale o della Fase 2. Le certificazioni storiche restano immutate.

Non serve ripetere Start/Stop, il replay, l'integrità o dimostrare nuovamente il
ritorno accepted/Ready già tracciato. I log esistenti non recuperano una
valutazione Recorder fresca nel vecchio tratto Ready. Se lo stesso processo,
sessione e blocco sono ancora conservati, un ulteriore export da Saved mentre
EA è effettivamente fresco può chiudere la prova mancante di freschezza dopo
il ritorno, documentando tutti i contatori, clock e sequenze. È un nuovo
snapshot successivo, non prova retroattiva della finestra 10:18:04–10:18:08.
Richiedere chiave completa e blocked uguali, età EA e lifecycle nel budget,
valutazione riferita al nuovo received, contatori Start/catture invariati e
copertura journal. Il riesame finale osserva già un cambio a Manual e
session_count=3: non va quindi presunto intatto il contesto Automatic della
prova. Un export attuale non certifica retroattivamente quel tratto Ready.
In assenza di ulteriore evidenza contemporanea già conservata, serve una breve
ripetizione mirata della riconnessione con E2 fresco, dopo avere protetto il
dataset. Occorre ripristinare intenzionalmente i prerequisiti della prova,
eventualmente con una nuova breve cattura Automatic/Saved; non ripetere giri,
benchmark o verifiche analitiche estranee ai punti mancanti.
Nessuna di queste azioni applicative viene eseguita nell'audit read-only.

## 15. Un solo prossimo passo prioritario

**Proteggere il Capture ID `18f11405a8b93900-4fd8` nello Storage Management
dell'archivio effettivo della candidata**, quindi verificarne la persistenza
con una nuova lettura. Non selezionare l'archivio exports/ della radice per
associazione di nomi. È una raccomandazione operativa futura: il presente
incarico vieta modifiche al registro, pertanto non viene applicata dall'auditor.
La distinta lacuna di freschezza rimane descritta al §14.

Riferimenti consultati integralmente:
[strumentazione](RIE_V7_3_V6C_DIAGNOSTIC_INSTRUMENTATION_REPORT.md),
[readiness](RIE_V7_3_V6C_OBSERVABILITY_READINESS_AUDIT.md),
[certificazione storica](RIE_V7_3_V6C_AUTOMATIC_GATEWAY_RESTART_CERTIFICATION.md),
[piano reale](RIE_V7_3_REAL_WORLD_TEST_PLAN.md),
[Validation Progress](RIE_V7_3_VALIDATION_PROGRESS.md),
[stabilizzazione](RIE_STABILIZATION_GATE.json), [PROJECT_STATUS](PROJECT_STATUS.md).

Evidenze nuove: [confronto e matrice](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/audit-evidence.json),
[timeline CSV](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/timeline.csv), [replay](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/replay.json),
[ispezione checksum](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/capture-inspection.json),
[differenze raw/normalizzato](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/raw-normalized-differences.json),
[inventario](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/inventory.json), [rilettura](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/inventory-fresh.json),
[inventario radice](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/root-inventory.json),
[journal/runtime log acquisiti](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/runtime-log-evidence.json),
[processi](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/process-snapshot.json), [comandi](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/commands.json),
[baseline](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/before.json), [conservazione finale](../.cache/rie-v7-3-v6c-e0-e1-e2-final-20261214-20440/preservation-final.json).
