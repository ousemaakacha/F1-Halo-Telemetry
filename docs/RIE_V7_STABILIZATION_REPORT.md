# RIE v7 — stabilizzazione, evidenze e limiti

10 dicembre 2026, Europe/Rome. Algoritmo `rie-deterministic-7`, crate 0.2.0,
frame/manifest v2. **Gate complessivo Fase 1 CLOSED; Fase 2 non autorizzata.**

## Esito e baseline

Implementata la parte verificabile localmente del prompt RIE v7: identità Mixed,
reset dell'acquisizione, prima partenza TT, confini Swofty asincroni, recupero
metadati dopo rollback supportato, History e diagnostica per capacità/contenuto.
Le nuove correzioni non hanno ancora validazione reale della nuova Release.
Il replay dei cinque dataset reali v6 è evidenza locale su dati reali, non un
nuovo test in gioco. Coach, Adaptive Learning, cloud e generazione AI assenti.

Repository inizialmente pulito, branch `feature/swofty-telemetry`, parent
`00f6a6f8079e357d7149c738ccefa0611e989631`. Nessun reset Git, commit, push o
sostituzione dell'EXE installato eseguito per v7. Il prompt allegato v7 è la
richiesta corrente; README, report e prompt precedenti sono evidenze storiche.

Directory delle prove: `.cache/rie-v7-20261210-1004dc83` (di seguito **RUN**).
Le catture sono state abbinate ai report confrontando l'intero oggetto `analysis`,
non interpretando soltanto i nomi dei file. Il CLI v6 preservato riproduce
esattamente l'analisi originale di tutti e cinque i dataset. L'FNV eseguibile
dei manifest, `a65f9f699c0fb1be`, coincide con l'app v6 preservata; SHA-256 v6
`9875f3449c4e3f23f15aa19f92eb37d1a3f506b4baecbea363afea4d408965ed`.

## Inventario dei nuovi dataset

Percorsi relativi a `exports/`; conservare manifest e tutti i segmenti dichiarati.
Il report esportato è riportato separatamente dal nome della cattura corrispondente.

| Dataset | Cattura base `.f1rie` | Report esportato `.report.json` | Frame / raw | Circuito osservato |
|---|---|---|---:|---|
| A | sessione-1796853996595-20700-0 | sessione-1796854808877-20700-2 | 241947 / 268084 | EA 6, 4371 m |
| B | sessione-1796855185153-20700-3 | sessione-1796855729447-20700-5 | 159702 / 176893 | EA 6, 4371 m |
| C | sessione-1796855954316-20700-6 | sessione-1796856328583-20700-7 | 0 / 0 | Nessuna osservazione analitica |
| C2 | sessione-1796856690987-22280-0 | sessione-1796856839053-22280-1 | 16020 / 0 | Altro circuito, 4294 m, key assente |
| C3 | sessione-1796856948310-22280-2 | sessione-1796857215780-22280-3 | 30057 / 0 | Circuito di A/B nelle note, 4371 m, key assente |

Tutti e cinque sono fisicamente completi, inclusa C vuota. Non esiste un modo
per ricostruire i giri mancanti di C dai suoi zero frame/raw. C2 e C3 non sono
datagrammi UDP: il replay verifica i frame Live normalizzati disponibili.
Inventario/configurazioni e confronto v6: `dataset-inventory.json`,
`v6-baseline-results.json`, `*-calibration.json`. Nessuna calibrazione allargata.

## Root cause e correzioni

### Prima partenza e condizioni reali

Il primo `sample_gap` di A compare a −1305,144775 m; il primo
`progress_reversed` di B a −1306,483642 m. Erano osservazioni di preparazione
negative, prima del tratto cronometrato. v7 attende una partenza supportata senza
farne un giro prestazionale. Se la prima partenza è già stata persa, il giro
resta parziale: il tempo di completamento osservato viene comunque conservato.
Quest'ultimo caso ha una regressione dedicata, riprodotta prima della correzione.

I rifiuti per condizioni note cambiate non erano tutti falsi positivi. In A:

| captured_us | Campo | Prima | Dopo |
|---:|---|---|---|
| 336375919 | traction_control | 0 | 1 |
| 423890044 | setup.differential_pct | [80,35] | [70,35] |
| 485390311 | setup.differential_pct | [70,35] | [80,35] |

Sono tre sequenze analitiche diverse; il numero giro osservato può ripetersi.
`metadata_changes` allega campo, valori e stamp disponibili. Un `None` seguito
dallo stesso valore noto non diventa un cambiamento fisico. Assenze di contesto
prive di stamp autonomo sono dichiarate tali, non dotate di provenienza inventata.

### Fusione e ciclo di vita

B registra 208819 rifiuti v6, di cui 199554 `AmbiguousPlayerName`, 8338
`MissingUdpParticipants`, 927 `MissingUdpSession`. Nel raw Participants il
conteggio attivo è 1, player EA 0; copie dello stesso nome in slot ghost inattivi
provocavano l'ambiguità perché il codice contava tutti i 24 nomi.

L'unicità ora usa il conteggio attivo e il player EA osservato. Rimangono tutti
i controlli di giocatore Live documentato, ricezione locale UDP, freschezza,
sessione, lunghezza/progressione e nomi attivi realmente duplicati. Nessuna
equivalenza fra indice veicolo Live, slot EA, UID o frame. `FusionEvidence`
conserva un solo snapshot dell'ultimo tentativo; i contatori distinguono tentativi,
successi, rifiuti e coppie consecutive nuove/ripetute. Non sono campioni indipendenti.

**B normalizzato rimane analiticamente UDP**: non contiene gli input originari
Live necessari a riprodurre la fusione upstream. La correzione è verificata con
fixture e smoke nativo controllato; serve ancora B reale v7 effettivamente Mixed.
Gli input analitici EA restano copie EA con allineamento, anche quando l'HUD usa Live.

C manteneva `EaContextRetained` dopo il precedente dominio UDP. v7 espone stati
espliciti Waiting/EaActive/MixedCompatible/EaPaused/EaTemporarilyUnavailable/
SourceTransitionPending/SwoftyActive/SwoftyLimited/SessionEnded. Il silenzio
non autorizza lo switch. **Stop & Save, poi Reset acquisition** apre una nuova
epoca col reset sincrono esistente, senza riavviare l'app o cambiare porte.
Il comando è disabilitato durante la registrazione e protetto anche nel handler.

### Confini Swofty osservati

C2/C3 dimostrano aggiornamenti indipendenti di distanza/numero e timer/previous.
Non è stato risolto convertendo unità o sostituendo sentinelle con tempi validi.

| Dataset / confine | Prima osservazione us | Gruppi coerenti us | Ritardo ms |
|---|---:|---:|---:|
| C2, uscita preparazione | 231527930 | 231560993 | 33,063 |
| C2, giro 71,413 s | 302946579 | 302971718 | 25,139 |
| C3, uscita preparazione | 468792617 | 468825653 | 33,036 |
| C3, giro 71,910 s | 540723158 | 540797800 | 74,642 |
| C3, giro 71,932 s | 612659221 | 612659221 | 0 |
| C3, giro 71,772 s | 684449599 | 684466466 | 16,867 |

Cinque attese asincrone e un confine già coerente: distribuzione osservata
0–74,642 ms su questi sei casi, non una garanzia per ogni sessione. Conservato
un solo anchor; riusati **250 ms e 25 m già configurati**, senza ampliarli.
Si riconciliano esclusivamente gruppi osservati compatibili. Scadenza, clock
mancante, numero incompatibile, perdita o cambio contesto restano conservativi.
Invalidità e box osservati durante l'attesa non vengono cancellati dal tick seguente.
Le osservazioni pending non diventano falsi campioni spaziali col vecchio timer.

### Rewind e pausa

I rifiuti `unknown_flags`, identità/tipo sessione e metadati subito dopo FLBK
derivavano dall'invalidazione prevista dei gruppi parser. Il rollback supportato
riusa la riacquisizione metadati della pausa, entro 5 s; non riempie i frame raw,
non rende freschi dati vecchi e non recupera indiscriminatamente il ramo abbandonato.
Scadenza o incompatibilità restano escluse. I giri con Flashback rimangono esclusi
dai riferimenti e dal futuro learning anche quando hanno segmenti descrittivi coerenti.

A/B conservano **6 pause / 6 riprese verificate, 8 FLBK / 8 rollback supportati,
0 irrisolti e 0 input persi**. A mantiene il giro con due pause e il giro pulito
successivo ai Flashback. Live-only non riceve una ripresa verificata usando il
solo clock monotono del PC.

## Classificazione e diagnostica additive

Validità ufficiale, completamento osservato, integrità, copertura, comparabilità,
segmenti descrittivi e riferimenti restano dimensioni separate. Il giro corrente
incompiuto compare a parte; non entra in pace, track o reference. `Confirmed`
non rimuove un gap e un completamento coerente non crea identità o History mancanti.

- `history_unmatched_laps` v6 resta invariato: conta tentativi senza record per
  giro e update, inclusi rami successivamente abbandonati. In A resta **618**;
  non rappresenta 618 giri distinti persi. v7 conta 794 update di canale, 802
  riconciliazioni (anche alla finalizzazione giro), 238478 osservazioni duplicate,
  2858 tentativi, 2240 match di record, 8 primi unmatched analitici e 7 primi
  match successivi al completamento. In B: 523 update, 528 riconciliazioni,
  1006 tentativi, 1001 match, 5 unmatched e 5 primi match successivi.
- Le metriche per giro e i record ufficiali senza match **fra i giri conservati**
  distinguono ritardo e retention dalla perdita. Conferma e invalidazione tardive
  aggiornano eligibility, pace e reference; numeri/tempi ambigui non sono associati.
- C3 conserva **154** chiamate attive `Engine::interrupt`: 2 episodi, uno istantaneo
  per ripresa non verificata e uno aperto con 153 chiamate `not_driving`. Le 374
  osservazioni inattive fuori sospensione hanno uno scope diverso. Fine aperta
  non diventa durata inventata. Gap/reversal, contesti, pause e FLBK hanno contatori
  distinti; il vecchio conteggio non è stato ridotto cosmeticamente.
- La matrice contiene 36 campi o gruppi atomici: supporto dei due adapter,
  dichiarazione legacy unknown, osservato/disponibile, età, ultimo stamp e conteggi
  per sorgente. “Attuale” significa ultimo frame del contesto, non il presente
  wall clock. Il gruppo Resources non rende disponibili tutti i suoi campi.
- Contatori applicazione/epoca, delta campionati della finestra, frame esatti
  registrati e frame analizzati restano separati. `analysis.diagnostics.frames`
  misura l'analisi; `capture.frames` i frame salvati. Nessuna uguaglianza forzata.
  Nei timing `samples=0` significa non misurato, non latenza perfetta.

`CaptureContent` distingue Empty, RawOnly e AnalyticalFrames indipendentemente da
`complete` e dai giri ammessi. Il recorder mostra progresso e frame/raw registrati.
Dopo 5 s, ricezione senza frame può indicare Source transition pending o No
analytical frames; menu/pausa/assenza di ricezione restano in attesa senza popup
ripetuti. Avvisi disco/budget ed errori hanno priorità. RawOnly può essere intenzionale
se i frame normalizzati sono disabilitati: non prova assenza di analisi in memoria.
Il campo manifest è opzionale per i vecchi file e validato quando presente;
i manifest originali non vengono riscritti.

## Registro BUG/IMP

VERIFIED_LOCAL comprende test e replay, mai una nuova validazione in gioco.
Per il registro precedente vedere il report v6, conservato senza riscriverne lo storico.

| ID | Implementazione | Verifica locale | Verifica reale v7 | Evidenza / limite residuo |
|---|---|---|---|---|
| BUG-004 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED | Preparazione negativa e primo giro parziale; A/B recuperano il primo lanciato, senza ammettere un inizio perso |
| BUG-005 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED | Cambi noti conservati, campo/valori/stamp; unknown non è equivalenza fisica per coaching |
| BUG-006 / IMP-004 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED | Attivi/ghost, nomi attivi ambigui, fixture e Mixed nativo; B normalizzato non prova il routing corretto |
| BUG-007 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED | Riacquisizione dopo rollback supportato; FLBK sempre esclusi, nessun restore da rami incompatibili |
| BUG-008 / IMP-007 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED | Stati e reset esplicito, test cambio epoca; switch automatico ambiguo intenzionalmente non dedotto dal silenzio |
| BUG-009 / BUG-010 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED | Cinque confini asincroni riconciliati; conferma ufficiale e identità Live restano indisponibili |
| IMP-005 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED | Scope History, duplicati/tardivi/invalidazioni, retention esplicita; nessun azzeramento dei 618 |
| IMP-006 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED | Contenuto, progresso, manifest/run/offline/raw e cattura vuota; messaggio reale da provare nel C v7 |
| IMP-008 | NOT_APPLICABLE | VERIFIED_LOCAL | NOT_APPLICABLE | Ipotesi ritirata: C2 era un circuito diverso; C3 coincide in lunghezza con A/B |
| IMP-009 | PARTIAL | VERIFIED_LOCAL | NOT_TESTED | Matrice per adapter/campo implementata; parità UDP impossibile per capacità non esportate dal reader Live |
| IMP-010 | IMPLEMENTED | VERIFIED_LOCAL | NOT_TESTED | Episodi limitati a 128 per contesto; conteggi e durata osservata distinti, vecchia semantica conservata |

## Risultati sui cinque nuovi dataset

| Dataset | Ammessi/rifiutati v6 | Ammessi/rifiutati v7 | Esito |
|---|---:|---:|---|
| A | 2 / 6 | 3 / 5 | Primo giro 72,055 s Confirmed/Coherent recuperato; cambi setup/TC e discontinuità reali esclusi |
| B | 2 / 3 | 3 / 2 | Primo giro 72,769 s recuperato; 2 giri FLBK ancora esclusi; analisi storica resta UDP |
| C | 0 / 0 | 0 / 0 | Empty, integrità completa; niente dati da ricostruire |
| C2 | 0 / 0 | 0 / 2 | Prefisso parziale + 71,413 s Provisional/Coherent, escluso per identità pista assente |
| C3 | 0 / 1 | 0 / 4 | Prefisso parziale + 71,910 / 71,932 s Provisional/Coherent; 71,772 s Invalidated/Coherent |

C2 conserva 618 campioni nel giro completo. C3 conserva rispettivamente
620/621/626 campioni nei tre completamenti, invece dell'unico prefisso da 25
campioni v6. Unknown track resta escluso: non è stato inventato un ID dalla
lunghezza. La diminuzione di alcune lap/input observations dipende dai tick
pending non associati a un cronometro incoerente; i frame originali e i contatori
quality di acquisizione restano presenti.

## Verifiche finali, prestazioni e artefatti

I dettagli numerici finali e la tabella completa dei replay sono riportati sotto.
Procedura GNU/LLVM: target isolato, `scripts/Build.ps1 -Test -Examples -Bench`;
suite seriale `test-sources`, Release finale senza tale feature. Le prove sono
native Rust/Win32, senza frontend web o build Node.

Un primo smoke Mixed ha rifiutato il simulatore che dichiarava activeCars=3 e
player=23. Corretto il solo esempio per dichiarare il suo slot attivo; preservati
risultati del tentativo fallito in RUN. Il filtro di produzione non è stato
indebolito. Prima della revisione finale è stata anche riprodotta/corretta la
partenza parziale dopo preparazione negativa. Le verifiche finali si riferiscono
alla revisione che include entrambe le correzioni.

Modifiche architetturali e file: `src/telemetry/sources/mod.rs` e acquisition per
identità/stati/contatori; app mod/panel per reset/progresso; analysis e nuovi moduli
boundary/metadata/observations/capabilities, lifecycle; recording/segmented,
recorder_control, mod, validation e raw_replay; tests v7/stabilization/telemetry_sources;
esempio Swofty, launcher e documenti richiesti. Nessuna nuova dipendenza.

## Limiti SDK, lavoro residuo e gate

Il percorso Live corrente non normalizza clock sessione confrontabile, key pista
stabile, History completa, target FLBK, setup, dinamica ruote, temperature/pressioni
gomme, orientamento, fuel/capacità fuel o TC/ABS. ERS presente non dimostra questi
campi; condizioni presenti non dimostrano weather o temperature. Maschere,
fonti ufficiali e distinzione adapter/SDK: [DATA_CAPABILITIES](DATA_CAPABILITIES.md)
e [SOURCES](SOURCES.md). Non introdotta una mappatura pista non verificata.

Nuovi test reali v7 A/B/C/C2/C3, pausa/Flashback, Automatic, disconnessioni,
sessione prolungata, online e misura frametime restano **NOT_TESTED**. Nessuna
misura sintetica certifica FPS, 1% low o assenza di stutter in F1 25. I riferimenti
provisional storici rimangono esplorativi; neppure Confirmed prova accuratezza
del coaching, traffico, fuel e condizioni causalmente confrontabili.

Avvio con [Avvia-RIE-v7.cmd](../Avvia-RIE-v7.cmd), dopo l'uscita normale
dall'istanza precedente. Lo script controlla mutex, percorso esatto e SHA-256;
non avvia un vecchio target per fallback e non installa sopra v6. Preferenze
reali osservate: app `127.0.0.1:20778`, Manual; gateway `20777` verso `20778/20779`.
La porta nella schermata del gioco non è stata osservata direttamente. Configurazioni
preservate; i test usano config/porte isolate e simulatori che rifiutano mapping esistenti.

Seguire [piano reale v7](RIE_V7_REAL_WORLD_TEST_PLAN.md), poi aggiornare il
[gate machine-readable](RIE_V7_VALIDATION_GATE.json) con prove della build identificata.
La Fase 2 richiede validazione della fondazione **e nuova autorizzazione esplicita**.

## Appendice: revisione finale e controlli effettivi

Revisione non committata, parent invariato. Fingerprint completo di 105 file:
`c8e3f1ca8ef750eb4a7d2003583b16af3a18d90dbc18239c64cb2a976f159055` (`source-freeze-third.json`).
Formattazione/check, 381 test seriali (0 falliti/ignorati), Clippy con warning
negati, Release default, esempi e sei benchmark: PASS sul terzo passaggio.
Comando: `scripts/Build.ps1 -Test -Examples -Bench`, target RUN/target.
Avvio UTC 2026-12-10 09:07:40 (10:07:40 Europe/Rome), durata 160,126 s.
Log `final-checks-third.log` e `final-checks-summary-third.json`, exit 0.

### Binari finali

Directory assoluta comune:
`C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-v7-20261210-1004dc83\target\release`.

| Binario | Byte | SHA-256 |
|---|---:|---|
| f1-halo-telemetry.exe | 3697664 | `787845fc78b44bd56bb4c18b0d3f16deb41284bfa9129541739f223d7aa6ff20` |
| race-intelligence.exe | 2705408 | `a1b12fad97130c55f07517fcab808735bd4c374fab5b81499168cea5089160ba` |
| f1-telemetry-gateway.exe | 622080 | `f71565bd0edf1738763d5811b02882729136f69ec806e1f2538d6053fe85041c` |

App FNV runtime: `de59974fbb135269`.
Il launcher controlla lo SHA app esatto; `final-binaries-third.json` conserva
path, SHA, FNV e fingerprint sorgenti. Nessuna copia su EXE storici/installati.

### Smoke nativi sintetici e parità

| Caso | Exit | Frame renderizzati | CPU processo % | Working set byte | Errori Present | Device recreation |
|---|---:|---:|---:|---:|---:|---:|
| Waiting | 0 | 0 | 0.195 | 62013440 | 0 | 0 |
| Udp | 0 | 350 | 1.671 | 78118912 | 0 | 0 |
| Swofty | 0 | 349 | 1.974 | 74829824 | 0 | 0 |
| Mixed | 0 | 349 | 1.931 | 77631488 | 0 | 0 |
| Demo | 0 | 342 | 1.931 | 87851008 | 0 | 1 |

Sono misure del desktop e di flussi esplicitamente sintetici, non FPS del gioco.
Waiting senza campioni non ha un render rate misurato. Demo include device reset.
Tutte e quattro le catture UDP/Swofty/Mixed/Demo sono complete, senza perdite/errori;
l’intero JSON `analysis` è uguale nel live/per-file e nel replay, senza proiezioni.
Evidenza: `native-smoke-third/summary.json`, `full-analysis-parity.json` e run/replay.
Mixed ha successi di fusione; tentativi=successi+rifiuti=decisioni nuove+ripetute.

### Benchmark v6/v7

Stessa macchina, casi e flag GNU release; binari v6 preservati, bench immutati.
Esecuzioni sequenziali senza replay o smoke concorrenti. Desktop/OS cache non
isolati: i rapporti sono osservazioni locali, non stime di FPS o causalità.

| Misura | v6 | v7 |
|---|---:|---:|
| Engine, media ns/frame (50×801) | 688,7 | 766,5 |
| Engine, p95 batch ns/frame | 944,3 | 791,4 |
| Report con track, singola misura µs | 95 | 91 |
| Mixed HUD+analysis, media ns (20000 campioni) | 627,9 | 738,7 |
| Engine801, allocazioni/reallocazioni | 37 | 37 |
| Engine801, byte richiesti totali | 314867 | 320091 |
| Engine801, picco byte richiesti vivi | 169715 | 174939 |
| Report, allocazioni/reallocazioni | 67 | 71 |
| Report, byte richiesti totali | 148920 | 157134 |
| Serializzazione frame, byte richiesti | 3968 | 3968 |
| Parser, milioni di pacchetti nel caso | 2 | 2 |
| Gateway, datagrammi verificati / errori output | 15000 / 0 | 15000 / 0 |

Nessuna allocazione aggiuntiva per il caso engine; +5224 byte richiesti fissi
nel batch. Report +4 allocazioni per le evidenze additive. Restano code finite,
un solo confine pending e massimo 128 eventi boundary/interrupt per contesto.
Campioni, sessioni e giri conservano i limiti Config preesistenti. Non sono
misure delle heap OS/COM/GPU, né un limite RAM/FPS certificato per il gioco.

Il terzo passaggio recorder ha mostrato una variazione disco: forced rotation
63,622→102,050 ms medi e sessione simulata 293,838→357,252 ms. Nei due passaggi
precedenti v7 la rotazione era 68,288 e 71,296 ms. Per chiarire questa variabilità
è stato ripetuto **soltanto recording**, tre coppie alternate v6/v7, senza altro
lavoro agente concorrente. Ogni esecuzione contiene le tre ripetizioni del bench.

| Caso, media delle 3 medie in ms (min–max) | v6 | v7 |
|---|---:|---:|
| single_segment | 15.416 (15.243–15.670) | 13.776 (13.566–13.884) |
| forced_rotation | 71.612 (65.499–78.270) | 67.365 (57.776–80.406) |
| long_simulated_session | 267.019 (261.165–271.369) | 261.875 (255.618–268.397) |

Le distribuzioni si sovrappongono: non emerge un rallentamento stabile della
rotazione da questi campioni; non è una prova di superiorità v7. Il throughput
di sessione reale, contesa, CPU/FPS e backpressure in gioco restano da misurare.
Tutti i casi benchmark hanno completato senza perdita/integrità fallita.
Log finali: `v6-bench-third-*.log`, `final-checks-third.log`,
`paired-recording-*.log` e `paired-recording-results.json`. Zero tempo replay
nei casi senza cattura significa non misurato, non latenza perfetta.

### Tabella completa dei 33 replay finali

“Storico A–D” identifica le quattro catture della precedente batteria v5/v6;
“nuovo A–C3” identifica l’inventario in questo report. Raw e normalizzato
sono verifiche distinte; le rispettive analisi possono differire legittimamente.
Incomplete indica integrità storica incompleta conservata, non sanata dal replay.

| Gruppo / cattura | Percorso | Ammessi/rifiutati v6 | v7 | Delta campi esistenti | Integrità |
|---|---|---:|---:|---:|---|
| historical A | analyze | 7/1 | 7/1 | 15 | completa |
| historical A | reparse-udp | 7/1 | 7/1 | 15 | completa |
| historical B | analyze | 2/24 | 2/24 | 0 | completa |
| historical B | reparse-udp | 4/5 | 4/5 | 0 | completa |
| historical C | analyze | 0/1 | 0/4 | 72 | completa |
| historical D | analyze | 0/3 | 0/5 | 177 | completa |
| historical sessione-1796721560028-6404-0 | analyze | 8/8 | 8/8 | 1 | completa |
| historical sessione-1796721560028-6404-0 | reparse-udp | 8/8 | 8/8 | 55 | completa |
| historical sessione-1796724333869-6404-1 | analyze | 3/11 | 3/11 | 0 | completa |
| historical sessione-1796724333869-6404-1 | reparse-udp | 3/11 | 3/11 | 0 | completa |
| historical sessione-20261206-182923-392 | analyze | 0/0 | 0/0 | 0 | completa |
| historical sessione-20261206-183001-859 | analyze | 2/3 | 2/3 | 0 | completa |
| historical sessione-20261206-183001-859 | reparse-udp | 2/3 | 2/3 | 0 | completa |
| historical sessione-20261206-185737-570 | analyze | 0/0 | 0/0 | 0 | completa |
| historical sessione-20261206-194452-698 | analyze | 2/0 | 2/0 | 1 | completa |
| historical sessione-20261206-194452-698 | reparse-udp | 2/0 | 2/0 | 1 | completa |
| historical sessione-20261206-221600-056 | analyze | 0/0 | 0/0 | 0 | completa |
| historical sessione-20261206-221724-164 | analyze | 0/0 | 0/0 | 0 | completa |
| historical sessione-20261206-223928-550 | analyze | 3/1 | 3/1 | 0 | incompleta, invariata |
| historical sessione-20261206-223928-550 | reparse-udp | 3/1 | 3/1 | 0 | incompleta, invariata |
| historical sessione-20261206-230605-591 | analyze | 1/2 | 1/2 | 0 | incompleta, invariata |
| historical sessione-20261206-230605-591 | reparse-udp | 1/1 | 1/1 | 0 | incompleta, invariata |
| historical sessione-20261207-104549-890 | analyze | 0/3 | 1/2 | 70 | incompleta, invariata |
| historical sessione-20261207-104549-890 | reparse-udp | 0/2 | 1/1 | 13 | incompleta, invariata |
| historical sessione-20261207-225209-255 | analyze | 10/4 | 11/3 | 7017 | incompleta, invariata |
| historical sessione-20261207-225209-255 | reparse-udp | 10/4 | 11/3 | 7017 | incompleta, invariata |
| new A | analyze | 2/6 | 3/5 | 37 | completa |
| new A | reparse-udp | 2/6 | 3/5 | 37 | completa |
| new B | analyze | 2/3 | 3/2 | 37 | completa |
| new B | reparse-udp | 2/3 | 3/2 | 37 | completa |
| new C | analyze | 0/0 | 0/0 | 0 | completa |
| new C2 | analyze | 0/0 | 0/2 | 7 | completa |
| new C3 | analyze | 0/1 | 0/4 | 65 | completa |

33/33 esecuzioni con integrità, conteggi raw, marker e contatori pausa/rollback
preservati. Tutti i percorsi JSON modificati sono salvati in `final-replays/*-all-differences.json`;
le aggiunte v7 e i cambi nei campi già esistenti sono separatamente ispezionabili
in `*-existing-field-differences.json`. Spiegazioni per caso:
`final-replays/reviewed-verdicts.json`; nessun cambiamento esistente inspiegato.

Differenze intenzionali: preparazione esclusa dalla prima partenza e dalla
sua pausa; unknown transitori dopo restore supportato rimossi; confini Swofty
finalizzati conservativamente. Le catture 20261207-104549 e 20261207-225209
recuperano un primo giro pulito. In quest’ultima i 7017 percorsi comprendono
la geometria ricalcolata con un giro di supporto aggiuntivo: non sono 7017 difetti
nascosti da una proiezione. Nei casi senza cambi comportamentali restano solo
aggiunte diagnostiche/versione. Dopo l’ultimo fix del caso parziale, l’analisi
di tutte queste catture resta identica alla precedente esecuzione v7; il caso
limite aggiuntivo è protetto dalla dodicesima regressione v7.

### Integrità e consegna

SHA-256, dimensione e mtime confrontati per **150 file protetti**, invariati:
catture/segmenti/report originali nuovi e storici, binari preservati e prompt
allegato. **105 file** sorgenti, fixture, script, esempi e configurazione build
uguali prima/dopo i controlli finali. HEAD e preferenze reali invariati.
Evidenza `protected-expanded-before-third.json`, `source-freeze-third.json`,
`final-integrity-third.json`; nessun file originale usato come output.
Documenti e launcher sono consegne aggiuntive, non copie dei vecchi report.

Consegne: questo report, [gate](RIE_V7_VALIDATION_GATE.json),
[piano reale](RIE_V7_REAL_WORLD_TEST_PLAN.md), launcher e dieci documenti
di progetto aggiornati. Stato locale VERIFIED_LOCAL; gate reale CLOSED.
