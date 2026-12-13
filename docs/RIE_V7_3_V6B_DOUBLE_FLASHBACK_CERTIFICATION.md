# RIE v7.3 — V6-B Double Flashback Final Certification

Data: **12 dicembre 2026**, Europe/Rome. Audit in sola lettura di codice, release, impostazioni e registrazioni originali.

## 1. Decisione

| Decisione | Esito |
| --- | --- |
| A. Due Flashback nello stesso giro | **PASS**, nel caso osservato |
| B. Esclusione del giro 2 | **EXPECTED BEHAVIOR** |
| C. Replay / integrità / protezione persistente | **PASS / PASS / PASS** |
| D. Validation Gate globale / Fase 2 | **CLOSED / CLOSED, non autorizzata** |

Due payload EA FLBK originali riportano entrambi a un target nel **giro 2**. La ricostruzione separata conferma tagli di **128 e 171 campioni analitici**, **299 identità uniche**, con intersezione nulla fra i due insiemi e nessun campione annullato nel ramo finale. Il giro 2 rimane unico, valido EA e Confirmed, escluso soltanto per flashback.

Il riferimento finale è il **giro 3**. L'oggetto comparison effettivamente pubblicato appartiene al **giro 1**, contro il riferimento 3, con delta **+1835 ms**. Il giro 3 non ha comparison. Questo dato è verificato nei file, non dedotto dal solo nuovo best lap.

Il pilota dichiara intenzionali i due eventi. Raw e replay ne provano numero, target e conseguenze analitiche; non costituiscono nuove riprese video indipendenti. Questa prova resta distinta dai due Flashback in giri separati e dal precedente Cross-Finish.

## 2. Baseline e associazione tramite Capture ID

| Campo | Valore verificato |
| --- | --- |
| Algoritmo | `rie-deterministic-7.3` |
| Build recorder / analisi / export | `rie-07bcea3df586-0.2.0-a50540438087317f-release` |
| Capture ID | **`18f0a1cd656b2780-fb8`** |
| Report | [sessione-1797114524213-4024-1.report.json](../exports/sessione-1797114524213-4024-1.report.json) |
| Radice registrazione | [sessione-1797114154846-4024-0.f1rie](../exports/sessione-1797114154846-4024-0.f1rie) |
| Processo / Recorder | **4024 / Manual** |
| Dominio EA canonico | **UID 2167616535688398980, player 21, generation 2, source epoch 0** |
| Pista / modo / formato / game year / formula / team | **EA track 0, 5276 m / Practice 1 / 2026 / 25 / 13 / 478** |
| Timeline dei rami | **0, 1, 2** |

Manifest, run e diagnostica sono stati individuati leggendo i campi JSON `recording_id` e `capture_identity.capture_id`, non costruendo nomi di sidecar dal basename. Ciascun ruolo ha una sola corrispondenza. Il manifest trovato coincide con il percorso dichiarato dall'export; i tre segmenti provengono dal suo elenco e i rispettivi header confermano l'ID. Associazione completa: [association-map.json](../.cache/rie-v7-3-v6b-double-20261212-4024/association-map.json).

## 3. Cronologia dei giri

| Giro / History | Tempo raw EA e analitico | Flags | Conferma | Eligible / confirmed reference eligible | Rifiuto | Campioni finali |
| --- | --- | --- | --- | --- | --- | ---: |
| **1 / 1** | **82884 ms — 1:22.884** | **0x0F**, valido | **Confirmed** | **true / true** | Nessuno | **944** |
| **2 / 2** | **81907 ms — 1:21.907** | **0x0F**, valido | **Confirmed** | **false / false** | **flashback** | **949** |
| **3 / 3** | **81049 ms — 1:21.049** | **0x0F**, valido | **Confirmed** | **true / true** | Nessuno | **940** |

| Giro | Inizio / completamento, acquisizione us | Prima History raw us |
| --- | --- | ---: |
| 1 | **258866046 / 341771818** | **342065817** |
| 2 | **341771818 / 465105365** | **465440438** |
| 3 | **465105365 / 546159673** | **546843136** |

I raw Lap Data mostrano soltanto tre completamenti, con `previous_ms` rispettivamente 82884, 81907 e 81049. I due restore non attraversano la linea e non revocano un giro già completato. Non esiste un secondo completamento del giro 2 da mantenere o sostituire.

Il giro 4 è **incompleto**, con 77 campioni e ultimo progresso **446,773438 m**. La sua ragione `caution` è trattata separatamente nella sezione 14; non appartiene al giro 2 e non aggiunge un completamento rifiutato.

## 4. Due eventi EA FLBK originali

I timestamp sotto sono microsecondi di acquisizione. Il game clock EA è espresso separatamente in secondi. Il restore frame è un game frame EA, distinto dall'overall frame di consegna e dai frame Live.

| Evidenza | Flashback 1 | Flashback 2 |
| --- | --- | --- |
| Ultimo raw Lap prima dell'evento, us | **364160037** | **413504375** |
| Numero giro prima | **2** | **2** |
| Distanza prima | **1353,080566 m** | **3653,076660 m** |
| Game clock / lap timer prima | **255,224350 s / 22399 ms** | **287,281403 s / 54489 ms** |
| Raw FLBK ricevuto, us | **366827045** | **423056980** |
| Game frame / overall frame dell'evento | **9777 / 9777** | **11705 / 12485** |
| Payload codice + target, esadecimale | `464c424b25230000833b7243` | `464c424baa2a0000921d8943` |
| Restore target: game frame / clock | **8997 / 242,2324676513672 s** | **10922 / 274,23101806640625 s** |
| Primo raw Lap dopo evento, us | **368451358** | **424684025** |
| Numero giro / distanza di quel raw | **2 / 652,122559 m** | **2 / 2702,530273 m** |
| Clock / timer di quel raw | **242,227402 s / 9432 ms** | **274,293915 s / 41498 ms** |

I byte sono decodificati secondo il percorso documentato [FLBK](../src/telemetry/protocol.rs): codice ai byte 29–32, restore game frame a 33 e restore game time a 37. I valori coincidono esattamente con quelli trattenuti dalla release.

Motion conferma il ritorno spaziale nei raw reali: X/Z circa **(−595,434; −543,533)** a **(−468,428; −33,037) m**, poi **(555,123; 355,928)** a **(37,887; −279,459) m**. Non sono posizioni interpolate del target.

## 5. Restore target, timeline e anchor

| Applicazione analitica | Primo restore | Secondo restore |
| --- | --- | --- |
| Rilevazione / ripresa verificata, us | **368468128** | **424700246** |
| Timeline precedente / successiva | **0 / 1** | **1 / 2** |
| Giro restaurato | **2** | **2** |
| Distanza / lap timer alla ripresa | **653,271484 m / 9448 ms** | **2703,932129 m / 41515 ms** |
| Game clock alla ripresa | **242,245163 s** | **274,311737 s** |
| Game frame / overall frame alla ripresa | **8998 / 9778** | **10923 / 12486** |
| Anchor conservato: distanza / timer | **646,637207 m / 9333 ms** | **2696,735840 m / 41416 ms** |
| Anchor: game clock / game frame | **242,165512 s / 8905** | **274,212708 s / 10919** |
| Distanza temporale anchor prima del target | **66,955566 ms** | **18,310547 ms** |

Gli anchor rispettano i vincoli esistenti di clock/frame e copertura entro 250 ms. Player 21, UID EA, generation 2 ed epoca 0 rimangono invariati. Entrambi i target sono nel giro 2, lontani dalla linea; `discarded_completed_laps=0` per entrambi.

Il primo raw dopo il primo evento ha clock circa **5,066 ms prima** del target dichiarato. Non viene presentato come il momento di applicazione del restore: arriva ancora all'overall frame dell'evento, prima del cambio di timeline. Il lifecycle attende la successiva osservazione fresca e applica il rollback a 242,245163 s. Questo distingue il dato di ricezione dal dato usato dall'Engine e non richiede tolleranze aggiunte.

## 6. Ricostruzione separata dei rami

Il modello diagnostico legge i frame originali, seleziona i campioni spaziali secondo la regola esistente di almeno 5 m e ricostruisce i tagli usando entrambi i vincoli del restore target: clock e game frame. I conteggi preliminari sono confrontati soltanto alla fine con i risultati ottenuti.

| Ricostruzione del giro 2 | Primo rollback | Secondo rollback |
| --- | ---: | ---: |
| Campioni del giro prima del taglio | **241** | **654** |
| Prefisso mantenuto | **113** | **483** |
| Suffisso annullato | **128**, timeline 0 | **171**, timeline 1 |
| Primo–ultimo progresso annullato | **652,360352–1348,834961 m** | **2702,346680–3649,583496 m** |
| Primo–ultimo clock annullato | **242,260178–255,130173 s** | **274,280640–287,229889 s** |

Il secondo prefisso contiene i 113 campioni iniziali ancora validi e **370 campioni nuovi della timeline 1**. Il resto del giro è ricostruito con **466 campioni della timeline 2**. Il giro 2 finale contiene quindi **949 = 113 + 370 + 466 campioni**, una sola percorrenza monotona dei tratti mantenuti.

Le regole del [lifecycle](../src/intelligence/analysis/lifecycle.rs) troncano il suffisso analitico e riprendono dall'anchor, senza riscrivere il file. Non viene concatenato l'intero vecchio ramo alla ripresa. La ricostruzione coincide anche sui conteggi finali dei giri 1/3, **944/940**, e sui 77 campioni incompleti del giro 4.

## 7. Audit dei 299 campioni annullati

L'identità dei campioni è verificata nel dominio EA canonico tramite giro, timeline, timestamp di ricezione e overall frame. Il solo game frame non è una chiave sufficiente quando il gioco ripercorre il tempo.

| Controllo insiemistico | Risultato |
| --- | ---: |
| Primo insieme annullato | **128** |
| Secondo insieme annullato | **171** |
| Intersezione fra i due | **0** |
| Unione delle identità annullate | **299** |
| Intersezione con tutti i campioni finali trattenuti | **0** |

I due insiemi appartengono a timeline diverse e a intervalli di clock distinti. Questa cattura non verifica il caso più particolare di un secondo target che torni prima del primo anchor; non si nasconde tale limite dietro la somma 299.

Tutti i campioni finali hanno progressione, lap timer e clock EA monotoni e sorgente Lap **Udp**. Il giro 2 è Coherent, con un solo segmento descrittivo; non risultano discontinuità, gap o progress reversal da interpolare. Le guardie di `Lap::at` restano invariate. Trace e microsettori sono ricostruiti esclusivamente dai giri puliti 1/3.

Il tempo ufficiale finale 81907 ms viene dal nuovo completamento e dalla History, non dalla somma dei tempi dei rami eliminati. Il giro 2 non contribuisce a pace, riferimenti o comparison. `track=null`: l'apprendimento pista richiede almeno tre giri eligible compatibili, mentre ne restano due; nessun modello viene pubblicato usando il giro escluso.

I contatori di ingestione/qualità continuano a descrivere tutte le osservazioni ricevute, incluse quelle poi abbandonate. Non sono campioni finali usati per statistiche prestazionali. Tutti i raw e frame originali rimangono sul disco.

Elenco dei campioni e tagli: [sample-provenance.json](../.cache/rie-v7-3-v6b-double-20261212-4024/sample-provenance.json). Insiemi, monotonia e provenienza: [branch-validation.json](../.cache/rie-v7-3-v6b-double-20261212-4024/branch-validation.json).

## 8. Giustificazione dell'esclusione del giro 2

**EXPECTED BEHAVIOR.** Il giro 2 è ufficialmente valido e Confirmed, con telemetria **Coherent** e `descriptive_analysis_eligible=true`. Rimangono però `performance_reference_eligible=false`, `confirmed_reference_eligible=false`, `eligible=false`, `flashbacks=2` e il solo motivo **`flashback`**.

Il contratto [RIE_DESIGN](RIE_DESIGN.md) esclude l'uso prestazionale dei giri interessati da Flashback anche quando il ramo è ricostruibile. La validità EA e la conferma History non rimuovono quella politica.

`Lap::reject_at` aggiunge una sola istanza dello stesso motivo. Il secondo evento incrementa il numero dei Flashback nel medesimo giro, senza creare un altro giro rifiutato. Sono pertanto coerenti **flashback_events=2**, **supported_rollbacks=2**, **unresolved_rollbacks=0**, **rejected_laps=1** e **retained_laps_by_rejection_reason.flashback=1**. Non risultano altri motivi sul giro 2.

## 9. History ufficiale

I pacchetti Session History del player **21** introducono in ordine i record 1/2/3 da **82884/81907/81049 ms**, tutti con flags **15 / 0x0F**. I tre numeri History coincidono con quelli dei giri analitici e le prime conferme arrivano dopo i rispettivi completamenti.

`history_confirmations=3`, `history_invalidations=0`; nessun record ufficiale finale rimane senza corrispondenza analitica. Non si verifica una sostituzione di un completamento precedente come nel Cross-Finish. Le tre prime attese di abbinamento sono risolte dalla History, non tre giri ufficiali persi.

I giri 1 e 3 sono Confirmed, Coherent e ammessi come riferimenti confermati. Il giro 2 conserva la propria conferma ufficiale ma resta escluso dal confronto. Le tre proprietà sono verificate separatamente.

## 10. Riferimenti, direzione e segno del confronto

**Riferimento finale e riferimento confermato: sequenza 3**, tempo **81049 ms**. L'export, il run e il replay pubblicano:

| Giro proprietario dell'oggetto comparison | Riferimento | Delta totale | Stato |
| --- | --- | --- | --- |
| **1** | **3** | **+1835 ms = 82884 − 81049** | Presente, 1054 punti trace e 51 microsettori |
| **2** | Nessuno | Nessuno | Escluso |
| **3** | Nessuno | Nessuno | È il riferimento più veloce; comparison assente |

Il segno positivo significa che il giro 1 è più lento del giro 3. Non è pubblicato un comparison del giro 3 contro il precedente riferimento 1 con segno negativo. [Engine::report](../src/intelligence/analysis.rs) sceglie, per ogni giro, il minimo tempo fra tutti gli eligible con condizioni compatibili nel report corrente e sopprime l'autoconfronto. La direzione qui osservata è quindi coerente con il codice finale.

Non viene ricostruita una precedente visualizzazione live non registrata: l'evidenza riguarda gli oggetti effettivamente presenti nel run/export finale. Il nuovo riferimento e il comparison del best lap rispetto a un vecchio riferimento sono concetti distinti.

I giri puliti hanno tutti i campi ComparisonConditions disponibili e identici. **646 raw Car Setup**, un solo record auto distinto, sempre **BB 56%**:

| Campo | Valore comune |
| --- | --- |
| Ali / differenziale on-off / engine braking | **37–25 / 85–35% / 50%** |
| Camber / toe anteriore-posteriore | **−3,5°–−2,0° / 0,0°–0,1°** |
| Sospensioni / barre / altezze | **39–11 / 3–11 / 22–46** |
| Pressione freno / brake bias | **100% / 56%** |
| Pressioni pneumatici, ordine vettore registrato | **21,4 / 21,4 / 28,5 / 28,5 psi** |
| Ballast / fuel load impostato | **6 / 10 kg** |
| Meteo / compound effettivo / TC / ABS | **1 / 18 / 0 / true** |
| Temperature pista / aria | **32°C / 22°C** |

Fuel effettivo circa **8,712–7,455 kg** nel giro 1 e **6,184–4,952 kg** nel giro 3; età gomme **0** contro **1–2 giri**. La compatibilità del contratto non prova uguaglianza fisica completa o causalità per il futuro coach.

La trace va da **5 a 5270 m**, delta fra **−304,813966 e +2246,498339 ms**; ultimo punto **1836,595334 ms**. I microsettori coprono **100–5200 m**, somma **1852,489153 ms**. Sono coperture parziali, non il totale ufficiale del giro: nessun estremo mancante è extrapolato.

Ogni delta della trace è stato ricalcolato dai soli sample del giro 1/timeline 0 e giro 3/timeline 2: errore aritmetico massimo **7,28×10⁻¹² ms**, microsettori **0**. L'intero comparison è inoltre identico nel reparse raw. L'uguaglianza integrale del replay normalizzato non usa tolleranze.

Pace usa soltanto i giri puliti: **count=2, mean/median=81966,5 ms, MAD=917,5 ms**. Il tempo del giro 2 e i 299 campioni annullati non entrano in questi risultati.

## 11. Source AUTO, Waiting, UDP e Swofty

La baseline di acquisizione è Waiting. L'analysis normalizzata contiene **quattro contesti**, che non rappresentano quattro sessioni di guida:

1. UDP iniziale incompleto, UID **0**, generation 1, player 0: **213 frame**, nessun giro/riferimento.
2. Swofty UID **15097742900468**, generation **9223372036854775810**, compound 8: nessun giro/riferimento.
3. Stesso dominio Live, compound 18: nessun giro/riferimento; i due contesti Live contengono complessivamente **342 frame**.
4. EA canonico UID **2167616535688398980**, generation 2/player 21: **121508 frame**, tutti i giri e confronti della prova.

È presente un solo raw iniziale con UID 0: **BUTN**, timestamp **193901081 us**, frame/clock/player 0. I restanti **134398 raw** hanno l'UID EA canonico. Il placeholder iniziale non è un secondo giro o un cambio UID provocato dai Flashback.

Le sorgenti effettive sono **101349 Mixed, 20372 Udp e 342 Swofty**. Nei frame canonici, **20159 Udp + 101349 Mixed = 121508**. `context_changes=4` comprende l'avvio incompleto e il cambio metadato Live; non indica quattro frammentazioni dei giri utili.

Swofty Live dichiara **SDK 10**, producer **15097742900468**. L'ultima evidenza di fusione associa EA player 21 e Live vehicle 21 tramite nome locale attivo univoco e predicati documentati. Lunghezze osservate **EA 5276 m / Live 5277 m**, UID e frame restano distinti. Il timing dei giri e i restore target provengono da EA. `network_game=false` è osservato su **121151 frame**, assente negli altri 912, mai true.

Nel delta della sola finestra acquisizione risultano **0 malformed/unsupported/reordered/restarts/unclassified resets**, 63 duplicati e 2 Flashback. Live e Official hanno ciascuno **1 riconnessione**, con **0 provider restart**. Live registra 150 PublisherNotReady, 4 SnapshotBusy, 6 SnapshotInconsistent e 1 StaleSnapshot; Official 6 busy, 1 inconsistent e 1 stale. Questi sono rifiuti di lettura/provenienza, non perdite della coda recorder.

La fusione registra **26365 rifiuti**: LapDistanceMismatch 13152, MissingLapProgress 8292, MissingUdpParticipants 4438, MissingUdpSession 462, LapNumberMismatch 21. I guardrail mantengono il dominio EA; non sono stati rimossi per aumentare le fusioni. I soli delta non localizzano ogni riconnessione su una specifica azione del pilota.

Nel giro 2 sono espliciti **362 frame senza setup, 356 senza condizioni e 24 senza resources/tyre_state**, durante le due riacquisizioni. I valori riacquisiti coincidono con quelli precedenti; nessun altro motivo rimane sul giro. I giri puliti hanno questi gruppi disponibili in tutta la rispettiva finestra osservata. Zero invalid frames, gap observations e progress reversal; nessuna contaminazione dei giri ammessi dimostrata.

## 12. Replay, recorder e integrità

| Controllo | Evidenza |
| --- | --- |
| Frame normalizzati / raw UDP registrati | **122063 / 134399** |
| Segmenti / byte dei soli segmenti | **3 / 630114079 B** |
| Byte segmento 0 / 1 / 2 | **268431141 / 268428560 / 93254378 B** |
| Gruppo completo con sidecar e report | **7 file / 631360353 B** |
| Header / footer verificati | **3 / 3**, stesso ID, indici e conteggi coerenti |
| Complete / integrity verified / dropped inputs | **true / true / 0** |
| Segmenti mancanti/incompleti, manifest mancante, tail troncata | **Nessuno** |
| Errori analisi / registrazione | **null / null** |
| Export | **Finalizzato**, ID e build corretti |
| Replay normalizzato | **Intera `analysis` identica a run ed export**, controllo strutturale completo senza campi esclusi o tolleranze |

È stata usata soltanto la CLI release già validata:
`.cache/rie-v7-3-20261210-6a1e/target/release/race-intelligence.exe`,
SHA-256 **`153ca90478435f9b85a669bc0d107641c7cd673a11639653ca275aa15a5c5a10`**.
`analyze`, `timeline`, `reparse-udp` e due inventari da processi CLI distinti hanno exit code 0; [commands.json](../.cache/rie-v7-3-v6b-double-20261212-4024/commands.json) conserva i comandi completi.

Il journal contiene **18 eventi, 0 omessi**: Start **Hotkey**, Stop **Ui**, Export **Ui**, tutti Manual e associati al nuovo ID dopo apertura. Nessuno Start/Stop intermedio fra i due Flashback.

| Stop, Command ID 2 | Timestamp us |
| --- | ---: |
| Requested / enqueued StopRequested | **555157806 / 555157809** |
| Worker received / accepted | **555159116 / 555159124** |
| Draining / Finalizing | **555159128 / 555159133** |
| Verifying | **555170442** |
| Completed, Saved · verified | **558051319** |

Fra richiesta Stop e Saved verificato passano **2,893513 s**. La latenza worker riportata è 1311 us, mentre i timestamp richiesta/ingresso differiscono di 1310 us: rilevazioni distinte di 1 us, conservate senza normalizzazione. Diagnostica e report hanno un prefisso journal coerente. La finestra recorder **193866059–555169817 us**, **361,303758 s**, rimane una cattura Manual. Nessun recupero necessario.

### Reparse raw e differenze conservate

Le invarianti dei tre giri, conferme, ammissioni, due target/tagli, timeline e comparison coincidono. Il contesto EA canonico ha **la stessa generation 2 e la stessa identità** nel reparse; non viene dichiarata una differenza di generation che qui non esiste.

Il reparse ha **due contesti**, un placeholder UDP senza giri e quello EA canonico, e **121511 osservazioni**. Non ricrea i 342 frame Live; il placeholder ha una osservazione raw contro 213 normalizzate. Nel contesto canonico ci sono inoltre **due pubblicazioni raw aggiuntive** dei FLBK condivisi con BUTN, overall frame **9777 e 12485**. Il parser conserva il target con ritorno true senza incrementare accepted nel ramo dell'evento condiviso; il reparse normalizza quel ritorno, mentre SourceManager attende il prossimo AnalysisStamp cambiato.

Quindi **121511 = 121508 canonici normalizzati + 2 FLBK + 1 placeholder raw**. Il parser raw parte senza lo stato anteriore al capture e conta 121509 accepted/62 duplicati/2 identità iniziali; il delta receiver originale conta 121508/63/1. Il BUTN iniziale a UID 0 spiega l'osservazione iniziale aggiuntiva rispetto allo stato receiver già esistente. Questi conteggi non sono perdite recorder né nuove sessioni di guida.

Sono conservate **164 differenze** fra i contesti EA abbinati in [raw-canonical-context-differences.json](../.cache/rie-v7-3-v6b-double-20261212-4024/raw-canonical-context-differences.json), e **651 differenze strutturali dell'intera analysis**, compresi i contesti iniziali non abbinati, in [raw-analysis-differences.json](../.cache/rie-v7-3-v6b-double-20261212-4024/raw-analysis-differences.json). Includono provenienza/capability, qualità, disponibilità e microtimestamp. Il restore raw precede di 19/13 us quello normalizzato.

Resta il limite diagnostico noto delle epoche start/end null nella CaptureIdentity CLI; run/report/frame conservano 0. Nessuna identità integrale raw/normalizzato è dichiarata.

## 13. Protezione persistente e conservazione

**Protetta: sì.** Due inventari indipendenti, eseguiti da nuovi processi CLI, rileggono `protected=true`, `protection_locked=false`, `complete=true`, `verified=true`, nessuna dipendenza irrisolta e `deletion_block="Protected dataset"`.

Il registro `exports/.f1rie-protection.json` è valido, schema 1, contiene l'ID esatto e non presenta duplicati. SHA-256: **`6bc069e9c02b5c9b7c8b4331b62c6f43b89b3e09ffe119a5bfe9c13249a29637`**. La protezione persistente modificabile è distinta da quella immutabile locked; locked=false è corretto. Nessuna protezione è stata modificata e nessun cleanup è stato tentato.

Prima delle analisi sono state congelate le impronte di **601 originali**, inclusi tutti i **307 file di exports**, sorgenti, impostazioni, documenti preesistenti e tre eseguibili release. I **129 input della release** coincidono con le impronte validate. Controllo finale SHA-256/dimensioni/mtime/identità fisiche: [preservation-after.json](../.cache/rie-v7-3-v6b-double-20261212-4024/preservation-after.json).

Le sole modifiche documentali intenzionali sono questo nuovo report e la sezione corrente di `docs/PROJECT_STATUS.md`. Il testo da «Recorder e storage RIE v7.3» in poi resta identico byte per byte; gli audit precedenti, i gate storici e tutte le modifiche preesistenti sono preservati. Gli output nuovi sono esclusivamente nella nuova directory `.cache/rie-v7-3-v6b-double-20261212-4024/`.

## 14. Bug e rischi residui

**Nessun nuovo bug P0–P3 confermato; nessun hotfix giustificato.** Due Flashback nello stesso giro producono correttamente due eventi/rollback e un solo giro completato escluso. Il confronto giro 1 contro 3 è coerente con il selettore finale dei riferimenti.

Il recupero completo dei metadata dopo i restore avviene a **373455511 e 429690305 us**, dopo **4,987383 e 4,990059 s**. Rimangono soltanto **12,617 e 9,941 ms** prima del budget esistente di 5 s. Entrambi i recuperi riescono, senza motivi permanenti aggiuntivi, ma ritardi maggiori o perdita del successivo pacchetto lento non sono certificati. Nessun limite è stato allargato.

`caution` compare sul **giro 4 incompleto** a **552289527 us**, distanza 443,085938 m, timer 6133 ms, dopo il completamento del giro 3. Il giro 4 non entra nei giri completati, nella History finale o nei riferimenti. Questo non è un secondo giro completato escluso per Flashback e non altera il giro 2 o i giri puliti.

Ulteriori limiti: insiemi scartati disgiunti, senza secondo target anteriore al primo anchor; nessuna revoca di un riferimento già eligible; ricadute delle riconnessioni non generalizzabili oltre la finestra osservata; durata di circa sei minuti non equivalente a endurance; nessuna nuova misura FPS/frametime/latency o accuracy coach; fuel/età gomme differenti; assenze di canale mantenute esplicite.

I [50 controlli diagnostici](../.cache/rie-v7-3-v6b-double-20261212-4024/certification-evidence.json), l'[ispezione originale](../.cache/rie-v7-3-v6b-double-20261212-4024/capture-inspection.json) e le [evidenze di acquisizione/linea](../.cache/rie-v7-3-v6b-double-20261212-4024/acquisition-and-boundary-evidence.json) consentono la verifica dei risultati. Il modello diagnostico non è una nuova guida indipendente; nessun dato sintetico è stato presentato come validazione reale.

## 15. Criteri chiusi, aperti e gate globale

**Chiusi nel campione:** due FLBK originali nello stesso giro 2; due target intra-giro supportati; tagli 128/171 e 299 campioni unici; ramo finale monotono senza suffissi annullati; un solo giro escluso per sola policy Flashback; History coerente; nuovo riferimento confermato più veloce e comparison con direzione/segno effettivi; recorder continuo, Saved, export associato, replay integrale e protezione persistente.

Restano validi nei rispettivi perimetri [V6-A](RIE_V7_3_V6A_FINAL_CERTIFICATION.md), [V6-B in giri distinti](RIE_V7_3_V6B_FLASHBACK_CERTIFICATION.md) e [V6-B Cross-Finish](RIE_V7_3_V6B_CROSS_FINISH_CERTIFICATION.md). Non sono stati riscritti.

**Ancora aperti:** revoca di un riferimento già Confirmed ed eligible; secondo rollback su un prefisso anteriore al primo target, non osservato qui; revoca tardiva History di un riferimento ammesso senza Flashback; interruzioni controllate/riconnessione durante sospensione Automatic; altre modalità/piste/key/layout; online/traffico/privacy; endurance reale dello stint previsto; misure indipendenti di prestazione/latency e sufficienza complessiva di condizioni/copertura/annotazioni coach. Restano i limiti storage/ambiente del vecchio audit, inclusi dialoghi GUI su dati sacrificabili, symlink fisico bloccato dal privilegio Windows 1314, power loss/hot unplug e filesystem diversi non certificati.

I criteri obbligatori 7–8 del [gate di stabilizzazione](RIE_STABILIZATION_GATE.json), lo [snapshot v7.3](RIE_V7_3_VALIDATION_GATE.json), il [piano reale](RIE_V7_3_REAL_WORLD_TEST_PLAN.md) e il [DATASET_GUIDE](DATASET_GUIDE.md) mantengono requisiti residui. **Validation Gate globale CLOSED. Fase 2 CLOSED, non autorizzata.** Il PASS di questo caso non li apre e non cambia i criteri.

## 16. Un solo prossimo test prioritario

**V6-B: revoca di un best lap già Confirmed ed eligible, tramite un Flashback oltre linea.** Il Cross-Finish precedente revocava un giro già escluso per progress_reversed; questo è il requisito diverso ancora privo di prova.

1. L'utente usi la stessa release e il percorso UDP/Swofty esistente, in Practice offline con Flashback consentito, Recorder Manual, auto/pista/setup/assistenze costanti. Nessun Reset acquisition o cambio porte/mapping. Completare un primo giro pulito di riferimento, poi un secondo giro pulito più veloce; annotare tempi e validità dal gioco.
2. Dopo il secondo traguardo lasciare arrivare la History, restando entro il buffer di restore del gioco. Eseguire **un solo Flashback** con target negli ultimi secondi del giro 2, prima della linea. Annotare/video numeri giro, target e ripresa. L'audit dovrà dimostrare che prima dell'evento il giro 2 era **Confirmed, eligible e riferimento confermato**; senza questi dati il requisito resta aperto.
3. Riattraversare dal ramo restaurato, completare un nuovo giro pulito e il passaggio di conferma History. Stop & Save, attendere Saved verificato, Export e Protect del nuovo ID. Conservare gruppo completo e note originali.

La verifica cercherà revoca del precedente best eligible, ricalcolo di riferimento/pace dopo il restore, esclusione del giro interessato e assenza di confronti legati al completamento annullato. Non serve ripetere i due Flashback dello stesso giro appena certificati.

Nessuna modifica Rust/UI, build, hotfix, impostazione, registro Protected, dataset, cancellazione, migrazione, avvio/arresto di RIE/F1/Swofty/gateway, Reset acquisition, commit/push, v7.4 o apertura Fase 2. I precedenti check di compilazione/test/benchmark non sono stati rieseguiti: questo audit usa soltanto la release già validata e aggiorna documentazione.
