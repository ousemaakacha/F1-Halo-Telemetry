# RIE v7.3 — V6-B Confirmed Eligible Reference Revocation Audit

Data audit: **13 dicembre 2026**, Europe/Rome. Analisi di dati reali già salvati;
nessuna nuova sessione o modifica dell'applicazione.

## 1. Decisione

| Decisione richiesta | Esito | Prova determinante |
|---|---|---|
| A. Revoca del completamento Confirmed | **PASS** | Snapshot 3–4: completato 2 da 81283 ms, Confirmed; snapshot 5: quel completamento non è più trattenuto |
| B. Revoca del riferimento Confirmed ed eligible | **PASS** | Prima: tutti e tre i flag di ammissibilità true, reference=2 e confirmed_reference=2; dopo: entrambi null e pace null |
| C. `progress_reversed` | **EXPECTED BEHAVIOR** | Due decrementi raw reali, nel giro 1 e nel vecchio giro 3 annullato; nessuno nel giro 2 |
| D. Replay | **PASS** | Intera analysis export/run/replay normalizzato identica; invarianti raw verificate separatamente |
| D. Integrità | **PASS** | Tre segmenti completi, integrity_verified=true, dropped_inputs=0 |
| D. Protezione | **PASS** | Due inventari indipendenti: protected=true, locked=false, cleanup bloccato per Protected dataset |
| E. Validation Gate globale / Fase 2 | **CLOSED / CLOSED, non autorizzata** | Restano criteri obbligatori reali e di ambiente non coperti |

Il requisito B è dimostrato direttamente dagli stati intermedi ottenuti con la
release ufficiale. Non deriva dal solo contatore discarded_completed_laps.
Si chiude la lacuna del precedente Cross-Finish, che revocava un giro già escluso.

**Limite distinto:** nessun comparison era pubblicato prima del restore.
La rimozione di un comparison preesistente non è quindi dimostrata.
Non esisteva un altro giro eligible: è verificato l'azzeramento del riferimento,
non il fallback verso un secondo riferimento eligible.

Evidenza consolidata: [audit-evidence.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/audit-evidence.json),
**46 verifiche diagnostiche su 46 superate**. Sono controlli su questa cattura,
non nuovi test Rust né una certificazione dell'intero prodotto.

## 2. Baseline, identità e associazione degli originali

- Algoritmo: **rie-deterministic-7.3**, applicazione 0.2.0, schema frame 2.
- Build recorder, analisi, CLI ed esportatore:
  **rie-07bcea3df586-0.2.0-a50540438087317f-release**.
- Release GNU, test_sources=false; fingerprint_error assente.
- Capture ID verificato: **18f0a3b683145474-fb8**, processo recorder **4024**.
- Recorder **Manual**, selezione sorgente AUTO; telemetria EA Udp/Mixed.
- CLI invariata:
  `.cache/rie-v7-3-20261210-6a1e/target/release/race-intelligence.exe`.
- SHA-256 CLI:
  `153ca90478435f9b85a669bc0d107641c7cd673a11639653ca275aa15a5c5a10`.

Il fingerprint della build registra storicamente dirty=true: è quello della
release validata, non prova una modifica del codice durante questo audit.
I 129 input compilati corrispondono ancora all'inventario della release.
HEAD locale documentale resta 36e033e9e8cc6ea0a0821e48d8c03fecc0762136,
branch feature/swofty-telemetry; non è il commit incorporato nel vecchio EXE.

L'associazione parte dal Capture ID nei JSON e dal manifest indicato dal report.
I segmenti sono quelli elencati dal manifest; header e sidecar confermano l'ID.
Nessun percorso sidecar è stato ricavato per semplice somiglianza del nome.

| Ruolo | Originale individuato in exports/ |
|---|---|
| Export | [sessione-1797116569931-4024-3.report.json](../exports/sessione-1797116569931-4024-3.report.json) |
| Manifest | [sessione-1797116255582-4024-2.f1rie.manifest.json](../exports/sessione-1797116255582-4024-2.f1rie.manifest.json) |
| Segmento 0 | [sessione-1797116255582-4024-2.f1rie](../exports/sessione-1797116255582-4024-2.f1rie) |
| Segmento 1 | [sessione-1797116255582-4024-2.f1rie.part000001.f1rie](../exports/sessione-1797116255582-4024-2.f1rie.part000001.f1rie) |
| Segmento 2 | [sessione-1797116255582-4024-2.f1rie.part000002.f1rie](../exports/sessione-1797116255582-4024-2.f1rie.part000002.f1rie) |
| Run | [sessione-1797116255582-4024-2.f1rie.run.json](../exports/sessione-1797116255582-4024-2.f1rie.run.json) |
| Diagnostica | [sessione-1797116255582-4024-2.f1rie.diagnostics.json](../exports/sessione-1797116255582-4024-2.f1rie.diagnostics.json) |

Mappa riproducibile: [association-map.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/association-map.json).
Un solo dominio EA: **UID 12508197636890708796, player 21, generation 4,
source epoch 0**. Tutti i 123958 datagrammi raw hanno quell'UID.
Contesto osservato: Practice/session_type 1, track_id 0, lunghezza 5276 m,
formato EA 2026/game_year 25, formula 13, team 478, compound 18.
Non si deduce un nome di pista modificata dal solo ID standard.

Frame normalizzati: **15034 Udp + 97011 Mixed = 112045**.
HUD: 15016 Udp, 97011 Mixed, 18 Swofty. Il fallback HUD non cambia
la provenienza EA di Lap, History e restore target.
Timeline 12: 77316 frame; timeline 13: 34729. Nessun Reset acquisition
o cambio di source epoch documentato nella finestra.

## 3. Metodo e cronologia dei completamenti

Tutti i nuovi risultati diagnostici sono nella sola directory nuova
`.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/`.
L'analisi usa gli originali in lettura. I timestamp seguenti sono microsecondi
monotoni del processo, non orari UTC e non il clock EA in secondi.

I suffissi **2A/2B** e **3A/3B** sono etichette di questo documento per distinguere
i rami; non sono nuovi Capture ID né numeri di sequenza aggiunti al recorder.

| Versione | Completamento RIE us | Tempo ufficiale | Prima History us | Timeline / campioni | Destinazione |
|---|---:|---|---:|---|---|
| 1 | 2414539815 | 82373 ms, 1:22.373 | 2415381795 | 12 / 958 | Trattenuto, Confirmed, escluso per progress_reversed |
| 2A originale | 2495831750 | 81283 ms, 1:21.283 | 2496788778 | 12 / 946 | Confirmed ed eligible prima del restore; completamento revocato |
| 2B ricostruito | 2513011397 | 81412 ms, 1:21.412 | 2513829263 | 12+13 / 949 | Trattenuto, Confirmed, escluso per flashback |
| 3B nuovo | 2594571934 | 81569 ms, 1:21.569 | 2595230521 | 13 / 953 | Trattenuto, Confirmed, eligible e riferimento finale |

Quattro completamenti osservati e quattro conferme History cumulative;
tre soli completamenti nel ramo finale. Il giro 4 finale è incompleto.
Il nuovo tempo del giro 2 differisce dall'originale di **+129 ms**:
la conferma del 2A non è stata riutilizzata per confermare il 2B.

Le quattro transizioni raw Lap, verificate indipendentemente, pubblicano
previous_ms 82373/81283/81412/81569. In particolare:

| Attraversamento | Raw us | Game frame / overall frame | Clock EA s | Nuovo giro / previous_ms |
|---|---:|---|---:|---|
| Originale 2A | 2495831729 | 12999 / 12999 | 321.9142761230469 | 3 / 81283 |
| Ricostruito 2B | 2513011380 | 13007 / 13524 | 322.04864501953125 | 3 / 81412 |

Il clock ripercorre la zona del traguardo dopo il Flashback; l'overall frame
resta distinto dal game frame ripristinato. Dettagli dei quattro attraversamenti:
[boundary-and-context-evidence.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/boundary-and-context-evidence.json).

## 4. Otto snapshot ufficiali obbligatori

[probe_required_snapshots.py](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/probe_required_snapshots.py)
copia byte per byte il primo header e i record normalizzati originali,
nell'ordine del manifest, in un **nuovo input diagnostico append-only**.
Raw e footer sono omessi. La CLI release esegue analyze a ogni cutoff.
Il derivato dichiara intenzionalmente **capture_complete=false**:
non è una nuova cattura reale completa e non sostituisce gli originali.

Ogni ricevuta conserva cutoff, ultimo frame, numero di frame, limite in byte,
SHA-256 del prefisso, comando, durata ed exit code. Tutti gli otto exit code
sono 0. Gli hash dei primi N byte del derivato finale sono stati riverificati.
Lo snapshot 8 riproduce **esattamente l'intera analysis originale**.

La tabella usa E/P/C rispettivamente per **eligible**,
**performance_reference_eligible**, **confirmed_reference_eligible**.
Ogni terna dichiara tre booleani distinti. I motivi sono quelli del relativo
snapshot, inclusi i motivi temporanei.

| # / istante | Cutoff us / frame | Completati trattenuti: tempo ms; official_game_validity / confirmation; E/P/C; motivi |
|---|---|---|
| 1. Dopo History giro 1 | 2415381803 / 44544 | 1: 82373; Confirmed/Confirmed; false/false/false; progress_reversed |
| 2. Dopo completamento 2A | 2495831750 / 74970 | 1 come #1; 2A: 81283; Provisional/Provisional; true/true/false; nessuno |
| **3. Dopo History 2A** | **2496788793 / 75325** | 1 come #1; **2A: 81283; Confirmed/Confirmed; true/true/true; nessuno** |
| 4. Prima del pacchetto FLBK | 2502005293 / 77306 | 1 come #1; 2A come #3, ancora Confirmed e tutti i flag true |
| 5. Restore applicato | 2510491967 / 77317 | **Soltanto 1**, come #1; nessun completamento 2A trattenuto |
| 6. Nuovo completamento 2B | 2513011397 / 78262 | 1 come #1; 2B: 81412; Provisional/Provisional; false/false/false; flashback, resume_context_pending |
| 7. Dopo History 2B | 2513829282 / 78566 | 1 come #1; 2B: 81412; Confirmed/Confirmed; false/false/false; flashback, resume_context_pending |
| 8. Finale | 2602524625 / 112045 | 1 come #1; 2B: 81412; Confirmed/Confirmed; false/false/false; flashback; 3B: 81569; Confirmed/Confirmed; true/true/true; nessuno |

Nella fase Provisional manca ancora la History corrispondente; il successivo
raw History conferma lap_valid=true, valid_flags=15. La proprietà ammissibilità
RIE non viene equiparata alla validità ufficiale EA.

| # | reference_sequence / confirmed_reference_sequence | Pace | Comparison presenti | Giro corrente incompleto / campioni / motivi | Conferme History cumulative |
|---|---|---|---|---|---:|
| 1 | null / null | null | Nessuno | 2 / 13 / nessuno | 1 |
| 2 | 2 / null | count 1; mean=median 81283 ms | Nessuno | 3A / 1 / nessuno | 1 |
| **3** | **2 / 2** | **count 1; mean=median 81283 ms** | Nessuno | 3A / 15 / nessuno | 2 |
| 4 | 2 / 2 | count 1; mean=median 81283 ms | Nessuno | 3A / 74 / progress_reversed | 2 |
| **5** | **null / null** | **null** | Nessuno | 2 riaperto / 912 / flashback, resume_context_pending | 2 |
| 6 | null / null | null | Nessuno | 3B / 1 / resume_context_pending | 2 |
| 7 | null / null | null | Nessuno | 3B / 13 / resume_context_pending | 3 |
| 8 | 3 / 3 | count 1; mean=median 81569 ms | Nessuno | 4 / 94 / nessuno | 4 |

Ogni pace non null ha MAD=0 e sample_stddev_ms=null: un solo elemento,
nessuna stima di variabilità fra più giri. Tutti gli snapshot hanno
official_records_without_retained_analytical_match vuoto.

Lo snapshot 4 è l'ultimo frame normalizzato realmente presente **prima**
del ricevimento FLBK a 2508842943 us. Fra cutoff e pacchetto passano
6.837650 s di processo: non sono stati inventati frame intermedi.
Dieci frame pubblicati dopo il ricevimento dell'evento precedono quello
che applica il restore; lo snapshot 5 termina esattamente sul restore.

Tutti i campi e gli otto output integrali sono raggiungibili dalla
[ricevuta degli snapshot](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/intermediate-snapshots.json).
Prove decisive:
[snapshot 3](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/snapshot-03-after-original-lap2-history.json),
[snapshot 4](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/snapshot-04-before-flbk-packet.json),
[snapshot 5](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/snapshot-05-after-restore.json).

## 5. Stato esatto del giro 2 prima del FLBK

Nello snapshot decisivo 3, il giro 2A ha:

- total_ms=**81283**, samples=946, telemetry_integrity=**Coherent**.
- official_game_validity=**Confirmed**, confirmation=**Confirmed**.
- history_number=2, history_first_match_us=**2496788778**.
- eligible=**true**, performance_reference_eligible=**true**,
  confirmed_reference_eligible=**true**.
- rejection_reasons=**[]**, flashbacks=0.
- reference_sequence=**2**, confirmed_reference_sequence=**2**.

Lo snapshot 4 conferma le medesime proprietà dopo il secondo arretramento
e immediatamente prima del FLBK. L'arretramento aveva interessato il giro 3A
corrente, non il completamento 2A. Non è stato necessario modificare soglie,
policy o file per rendere eligible il riferimento da revocare.

## 6. Due osservazioni progress_reversed

I due decrementi esistono nei datagrammi EA originali di tipo Lap, non soltanto
nel report. UID/player/generation/epoch sono gli stessi della cattura;
timeline 12 per entrambe le osservazioni. Il canale Lap è Udp anche quando
il contesto e l'HUD sono Mixed. Non è presente un target FLBK in quelle letture.

| Campo | Osservazione 1: giro 1 trattenuto | Osservazione 2: giro 3A poi annullato |
|---|---|---|
| Timestamp raw precedente / successivo us | 2337930850 / 2337947597 | 2501838085 / 2501854645 |
| Game frame EA precedente / successivo | 3474 / 3475 | 13360 / 13361 |
| Overall frame precedente / successivo | 3474 / 3475 | 13360 / 13361 |
| Distanza precedente m | 428.5557861328125 | 418.197265625 |
| Distanza successiva m | 428.2097473144531 | 417.0869140625 |
| Decremento m | 0.346038818359375 | 1.1103515625 |
| Timer giro precedente / successivo ms | 5800 / 5816 | 6016 / 6033 |
| Game clock precedente s | 164.02444458007812 | 327.91986083984375 |
| Game clock successivo s | 164.04188537597656 | 327.93682861328125 |
| Rilevamento RIE us / età canale us | 2337947612 / 15 | 2501854659 / 14 |
| Rispetto al FLBK | Prima, durante giro 1 | Dopo completamento e History 2A, prima del FLBK |
| Motivo applicato | progress_reversed, span successivo | progress_reversed nel solo giro 3A |
| Esito ramo finale | Motivo conservato nel giro 1 | Vecchio giro 3A e relativo motivo rimossi dal ramo analitico |

Entrambi i timer e il clock EA avanzano mentre la distanza diminuisce.
La regola esistente di ingestione in
[analysis.rs](../src/intelligence/analysis.rs) registra progress_reversed
e separa gli span. Non sono attraversamenti della linea né un boundary
Swofty da riconciliare: distanze circa 418–429 m, canale Lap Udp.
Contatori boundary pending/reconciled/unresolved pari a zero.

I campioni spaziali trattenuti nel giro 1 sono monotoni all'interno degli span,
ma il motivo osservato non viene cancellato dal successivo campionamento.
Il giro conserva 958 campioni, span 0=75 e span 1=883, integrità Discontinuous,
e resta escluso benché la History ufficiale lo confermi valido.

Il giro 3A perde tutti i 74 campioni al restore. Il giro 3B successivo non
eredita progress_reversed ed è eligible. Il giro 2A non aveva mai quel motivo.
Il giro 2B finale ha soltanto flashback.

**Due osservazioni cumulative e un solo giro finale con progress_reversed
sono coerenti:** il contatore diagnostico conserva gli eventi osservati;
il report dei giri descrive il ramo trattenuto. I due rifiuti finali sono
giro 1/progress_reversed e giro 2B/flashback, non due arretramenti nel giro 2.

Classificazione: **EXPECTED BEHAVIOR della RIE rispetto ai pacchetti**.
La causa fisica dei decrementi non è dimostrata. I dati non distinguono con
certezza guida, proiezione della distanza o jitter del gioco.
Nessun bug del pilota, di EA o della policy viene dedotto senza altre evidenze.
Raw e prove normalizzate:
[capture-inspection.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/capture-inspection.json).

## 7. FLBK originale, target, anchor e timeline

Un solo evento raw packet_id=3, codice **FLBK**, ricevuto a
**2508842943 us**, clock EA **328.0805358886719 s**,
game frame/overall frame **13372/13372**, player 21, UID invariato.
Payload originale: `464c424b3732000040bb9f43`.
Decodifica target: **game frame 12855, clock EA 319.462890625 s**.

Prima dell'evento il raw Lap a 2501996763 us indica **giro 3**,
distanza 423.109375 m, timer 6183 ms, previous_ms=81283,
game frame 13371. Il raw Motion corrispondente conferma posizione
[-375.3023986816406, 2.530055522918701, 149.73529052734375].

Il primo raw Lap ripristinato, a **2510467107 us**, indica **giro 2**,
5075.34228515625 m, timer 78893 ms, clock 319.5111083984375 s,
game frame 12855 e overall frame 13372. Motion dopo restore:
[29.543333053588867, 3.2097198963165283, 601.4197998046875].
Sono osservazioni raw indipendenti dal contatore del rollback.

Il frame normalizzato che applica il restore è a **2510491967 us**:
timeline **12 diventa 13**, primo overall frame pubblicato **13373**,
giro 2 riaperto a 5076.65380859375 m / 78910 ms,
clock 319.5290222167969 s. Il risultato ufficiale dichiara
rollback_supported=true, discarded_completed_laps=1,
discarded_samples=109, unresolved_rollbacks=0.

Anchor conservato nel prefisso del giro 2:

| Proprietà | Valore |
|---|---|
| captured_us / received_us | 2493369235 / 2493369221 |
| Clock EA / distanza / timer | 319.45489501953125 s / 5071.53955078125 m / 78838 ms |
| Game frame / overall frame / timeline / span | 12848 / 12848 / 12 / 0 |
| Provenienza | Udp |
| Distanza temporale dal target | 7.99560546875 ms prima del target |

Clock e frame dell'anchor precedono entrambi il target. Il margine è entro
il limite esistente di 250 ms, senza tolleranze aggiunte.
UID, generation, epoch e car non cambiano; cambia la sola timeline di ramo.
L'evento supportato riapre il giro 2, anziché creare una nuova sessione.

## 8. Revoca del completamento e provenienza dei campioni

La ricostruzione diagnostica legge i record originali e applica il
campionamento spaziale esistente di 5 m e i vincoli clock/frame del target.
Il risultato indipendente viene confrontato con gli snapshot ufficiali.

| Ramo al restore | Campioni |
|---|---:|
| Giro 1 conservato | 958 |
| Giro 2A prima del restore | 946 |
| Vecchio giro 3A corrente | 74 |
| Totale prima | 1978 |
| Prefisso del giro 2 conservato | 911 |
| Coda 2A annullata | 35 |
| Giro 3A interamente annullato | 74 |
| **Totale annullato** | **109 = 35 + 74** |
| Totale dopo il solo taglio | 1869 = 958 + 911 |

Il primo nuovo campione porta il giro 2 riaperto a **912** campioni,
come nello snapshot 5. Il giro 2B completato ne contiene **949**:
**911 da timeline 12 + 38 da timeline 13**. Il nuovo giro 3B ne contiene
953, tutti da timeline 13; il giro 4 incompleto ne contiene 94 dalla stessa timeline.

Nessun campione annullato compare nel ramo finale: intersezione delle identità
dei campioni pari a zero. Il prefisso condiviso valido resta intenzionalmente
nel giro ricostruito; è distinto dalla coda abbandonata.
Distanze trattenute, timer giro e clock EA sono monotoni per ogni ramo.
Tutti i campioni spaziali trattenuti hanno sorgente Udp.

Nel lifecycle esistente, restore_branch tronca i rami, riapre il giro target,
rimuove il vecchio total_ms e la conferma successiva al cutoff, ripristina
la numerazione e invalida la History precedente al restore. Lo snapshot 5
mostra il risultato: **nessun completamento 2A**, current lap=2.
I contatori cumulativi degli eventi non vengono confusi con i giri trattenuti.

Provenienza e controlli:
[sample-provenance.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/sample-provenance.json),
[branch-validation.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/branch-validation.json),
[inspect_reference_revocation.py](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/inspect_reference_revocation.py).
L'annullamento riguarda l'analisi del ramo: i file raw originali restano integri.

## 9. Revoca del riferimento e ricalcolo

Il confronto diretto fra snapshot 4 e 5 dimostra:

| Proprietà | Prima del restore | Subito dopo |
|---|---|---|
| Completamento 2A | Confirmed, 81283 ms | Assente dai completati |
| Eligible completati | 1 | 0 |
| reference_sequence | 2 | null |
| confirmed_reference_sequence | 2 | null |
| Pace | count 1, mean/median 81283 ms | null |

Non viene scelto il giro 1 come ripiego: è ufficialmente valido ma
analiticamente escluso per progress_reversed.
Anche dopo il completamento e la conferma del 2B, riferimenti e pace restano
null, perché il giro ricostruito è escluso secondo la policy Flashback.

Soltanto il successivo giro 3B pulito introduce un nuovo riferimento:
reference_sequence=confirmed_reference_sequence=**3**, pace count=1,
mean=median=**81569 ms**, MAD=0, sample_stddev_ms=null.
Il precedente valore 81283 ms e il 2B da 81412 ms non contribuiscono alla pace.
**B PASS nel caso osservato di revoca e azzeramento di un riferimento eligible.**

## 10. Riconciliazione Session History

| Raw History us | Clock EA s / frame EA | Record ufficiali rilevanti |
|---|---|---|
| 2415381795 | 241.47012329101562 / 8136 | Giro 1=82373 |
| 2496788778 | 322.8691101074219 / 13056 | Giri 1=82373, 2A=81283 |
| 2512724281 | 321.7684631347656 / 12990 | Dopo restore: soltanto giro 1; il vecchio record 2A è rimosso anche da EA |
| 2513829263 | 322.87109375 / 13056 | Giri 1=82373, nuovo 2B=81412 |
| 2595230521 | 404.26666259765625 / 17942 | Aggiunto giro 3B=81569 |

I record completati hanno lap_valid=true e valid_flags=**15/0x0F**.
Il raw History rimuove il record originale prima di pubblicare il nuovo tempo.
La prima conferma 2B è 2513829263 us, non la precedente del 2A.
Nello snapshot 5 il lookup diagnostico dell'ultima History raw riporta ancora
il pacchetto pre-restore: ciò non significa che l'engine lo riutilizzi.
La conferma del giro riaperto è stata rimossa ed è richiesta una nuova History.

**history_confirmations=4** è cumulativo: 1, 2A, 2B, 3B.
**history_invalidations=0**: questa prova revoca un ramo tramite FLBK,
non tramite un flag di invalidità EA tardivo.
Finale: tre giri Confirmed, due esclusi RIE e uno eligible.
Nessun record ufficiale finale resta senza corrispondenza analitica trattenuta.

## 11. Statistiche, comparison e condizioni

Nessun comparison è presente in alcuno degli otto snapshot.
Prima del restore esiste un solo eligible (2A); dopo, nessuno fino al 3B;
nel finale soltanto il 3B è eligible. Il selettore evita l'autoconfronto e
non usa i giri 1/2B esclusi.

Sono dimostrati la rimozione del riferimento, l'azzeramento della pace e
l'assenza di confronti contaminati. **Non è stata esercitata la rimozione o
ricostruzione di un comparison già pubblicato**, né la selezione di un altro
riferimento eligible disponibile al restore. Questi aspetti restano non
dimostrati da questa cattura e non ricevono PASS per inferenza.

Il track model finale è assente: minimo configurato tre giri eligible,
ma ne esiste uno solo. Non sono state cambiate soglie di ammissione.
Setup raw: 594 pacchetti, un solo setup distinto, brake bias **56%**;
condizioni note: weather 1, TC 0, ABS true, compound 18,
temperatura pista/aria 32/22. Fuel ed età gomme osservati cambiano durante
la sessione: nessuna deduzione causale sulla guida o accuratezza coach.
Le disponibilità mancanti nel normalizzato restano tali; il reparse raw
non è usato per riempire retroattivamente l'export.

## 12. Replay, raw UDP e journal recorder

Sono stati eseguiti con la CLI release invariata:

| Operazione | Esito | Durata |
|---|---|---:|
| analyze sull'originale | Exit 0 | 2.327241 s |
| timeline sull'originale | Exit 0 | 2.572528 s |
| reparse-udp sull'originale | Exit 0 | 2.266077 s |
| storage-inventory, processo 1 | Exit 0 | 0.239935 s |
| storage-inventory, processo 2 nuovo | Exit 0 | 0.232539 s |
| Otto analyze sui prefissi derivati | Tutti exit 0 | Durate individuali nella ricevuta snapshot |

Comandi completi: [commands.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/commands.json).
Output: [replay.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/replay.json),
[timeline.csv](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/timeline.csv),
[raw-reparse.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/raw-reparse.json).

### Parità normalizzata esatta

**Intera analysis export = run = replay = snapshot 8**, senza rimuovere campi,
cambiare configurazioni o aggiungere tolleranze.
Capture ID, conteggi, footer e build concordano. Il noto metadato esterno
CaptureIdentity.source_epoch_start/end del replay CLI resta null,
mentre l'originale registra 0/0: limite diagnostico P3 già documentato.
Non viene dichiarata uguaglianza dell'intero contenitore JSON.

### Invarianti raw e differenze conservate

Il reparse ricostruisce un solo contesto EA dallo stesso UID, senza errori
parser, recorded_loss_markers o recorded_context_markers.
Tempi, campioni spaziali dei completati, validità, conferma, tre flag di
ammissibilità, motivi e comparison concordano per tutti i giri finali.
Concordano anche target, 109 campioni annullati, un completamento revocato,
un rollback supportato, progress reversal=2, conferme History=4,
riferimenti finali 3/3 e pace 81569 ms.

Il raw-only **non è identico all'intera analysis Mixed originale**:
sono conservate **276 differenze JSON**, tutte elencate senza filtri in
[raw-analysis-differences.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/raw-analysis-differences.json).

- Il processo raw parte da generation **1** e timeline **0/1**; la cattura
  originale, iniziata più tardi nello stesso processo UI, usa generation
  **4** e timeline **12/13**. L'UID fisico resta identico.
- Il raw non ricrea dichiarazioni/routing Mixed, sorgenti Live, relativi age
  e capability. Esempio: disponibilità del canale tyre_wear_pct e route selezionata
  differiscono; i canali assenti nel normalizzato non vengono inventati.
- Timestamp di osservazione e pubblicazione differiscono di pochi microsecondi;
  rilevamento restore 2510491951 us raw contro 2510491967 us normalizzato.
- Diagnostica raw/normalizzata: frame **112046/112045**,
  Lap observations **98928/98921**, aligned input **51804/51800**,
  aligned position **83220/83214**, associated/driving unique samples
  **17270/17269**. I campioni spaziali dei giri completati restano identici.
- Il FLBK condivide packet_id/overall frame 13372 con il precedente evento
  BUTN a 2508834414 us. La cadenza raw normalizza anche quell'applicazione
  di stato; la pubblicazione live attende il successivo stamp accettato.
  accepted_packets=112045 in entrambi i percorsi; il frame analitico raw
  aggiuntivo non rappresenta una perdita recorder o un secondo Flashback.

Le differenze includono sei campi diagnostics, 62 quality globali e 208
nel contesto/sessione, compresi age, capability e quality di sessione.
Nessuna differenza viene nascosta per ottenere la parità raw.

### Journal e salvataggio

Journal esportato: **40 eventi, 0 omessi**. Comprende eventi della precedente
cattura dello stesso PID: non vengono attribuiti a questo Capture ID.
Questa cattura usa **Start #5 Hotkey**, **Stop #6 Ui**, **Export #7 Ui**,
tutti in Manual. La richiesta Start #5 mostra ancora l'ID selezionato precedente;
Capture opened associa poi il nuovo ID verificato nei file. Non è contaminazione.
Il journal diagnostico coincide con i primi 35 eventi dell'export.

| Stop #6 | Timestamp us |
|---|---:|
| Requested | 2604693151 |
| Enqueued | 2604693155 |
| Worker received | 2604721789 |
| Accepted | 2604721791 |
| Draining | 2604721796 |
| Finalizing | 2604721865 |
| Verifying | 2604733327 |
| Saved · verified | 2607247185 |
| Successiva richiesta Export #7 | 2608968863 |

Stop fino a Saved: **2.554034 s** dalla differenza fra timestamp;
il campo latency_us del journal riporta **2554035 us**, un microsecondo in più
per la distinta rilevazione del tempo. Non sono stati corretti gli originali.
Nessuno Start/Stop intermedio al Flashback. Export finalizzato sul Capture ID corretto.

## 13. Integrità, protezione persistente e conservazione

| Segmento | Byte | Frame / raw | FNV-1a64 manifest |
|---|---:|---|---|
| 0 | 268429627 | 52046 / 57577 | cc6e0e3935171b3c |
| 1 | 268430667 | 51452 / 56928 | 75ec6185f95df030 |
| 2 | 44968809 | 8547 / 9453 | ad9398689270c543 |
| **Totale** | **581829103** | **112045 / 123958** | Tre parti complete |

Header con Capture ID/indice/build corretti, footer completi e concordanti,
nessun segmento mancante/incompleto, nessun manifest mancante o tail troncato.
**complete=true, integrity_verified=true, dropped_inputs=0**,
errori recorder/analysis assenti. Non occorre recupero dei file.
Gruppo storage: sette file, **582101104 byte** incluse le sidecar e l'export.
La cattura certificata è già Saved e finalizzata.

Entrambi gli inventari da processi CLI distinti riportano:

- protected=**true**: protezione persistente modificabile dall'utente.
- protection_locked=**false**: non è una protezione immutabile.
- deletion_block=**Protected dataset**, complete=true, verified=true.
- dependencies=**[]**. Il blocco cleanup deriva dalla protezione, non da JSON irrisolti.

Registro `exports/.f1rie-protection.json`: JSON valido, schema_version=1,
ID presente, nessun ID duplicato; **non modificato**.
SHA-256:
`4914d5f30ebce166880a2f29f3747482e532b537aac5e3ce0fbd30f66713a853`.
Riscontri:
[inventario 1](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/inventory.json),
[inventario 2](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/inventory-fresh.json).
Le due nuove letture provano la persistenza sul disco; non implicano un riavvio UI
eseguito dall'auditor. Non è stato provato un cleanup distruttivo.

Confronto prima/dopo su **609 file originali**: **608 invariati**, unica modifica
intenzionale alla sezione corrente di PROJECT_STATUS.md.
Per tutti i **314 file exports/** sono invariati elenco, SHA-256, dimensioni,
mtime e identità fisica. Sono preservati anche i 129 input compilati,
i tre EXE release, impostazioni, protezioni, dataset e audit precedenti.
La cronologia di PROJECT_STATUS.md dal titolo Recorder e storage RIE v7.3
in poi resta identica byte per byte, come il prefisso precedente alla sezione corrente.
HEAD e branch invariati; nessun commit/push.

Ricevute: [before.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/before.json),
[status-update.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/status-update.json),
[preservation-final.json](../.cache/rie-v7-3-v6b-reference-revocation-20261213-4024/preservation-final.json).

## 14. Bug, limiti e rischi residui

**Nessun nuovo bug P0–P3 confermato. Nessun hotfix giustificato da questa prova.**
Il requisito di revoca era aperto per mancanza di evidenza: gli snapshot lo
chiudono nel caso osservato senza modificare il comportamento dell'app.

Il contesto completo post-restore ritorna a **2515474985 us**,
**4.983018 s** dopo il restore: margine **16.982 ms** entro il budget
esistente di 5 s. Gli snapshot 5–7 mostrano resume_context_pending;
nel finale il motivo è risolto sia nel 2B sia nel nuovo 3B.
Il 2B resta escluso per flashback. Ritardi oltre il budget non sono certificati;
il margine ridotto è un rischio residuo, non prova di un bug.

Non sono dimostrati: causa fisica dei decrementi; rimozione di comparison
preesistenti; fallback a un altro eligible; comportamento con target fuori
dal prefisso trattenibile; interruzioni diverse da quelle già osservate;
prestazioni del gioco, endurance o accuratezza del coach.
La prova non converte un giro ufficialmente valido ma escluso RIE in riferimento.

## 15. Criteri chiusi, criteri aperti e Validation Gate

**Chiusi in questa cattura:** completamento 2A già Confirmed ed eligible prima
del FLBK; riferimento confermato 2 attivo; revoca diretta del completamento e
dei riferimenti; pace azzerata; ricostruzione 2B e nuova History separata;
109 campioni annullati senza contaminazione; esclusione Flashback del 2B;
solo nuovo 3B eligible nel finale; attribuzione dei due progress reversal;
replay normalizzato esatto; invarianti raw, integrità e protezione persistente.

Restano validi nei rispettivi perimetri i precedenti V6-A, Flashback in giri
distinti, Cross-Finish e Double Flashback. Il precedente giudizio
NOT DEMONSTRATED sul riferimento eligible è storico e non viene riscritto:
questa cattura aggiunge la prova che mancava.

**Ancora aperti o non dimostrati:**

- Rimozione/ricalcolo di comparison già pubblicati e fallback a un altro
  riferimento eligible durante un restore; secondo rollback anteriore al
  primo anchor; revoca tardiva History senza FLBK.
- Riconnessione controllata durante sospensione Automatic sulla stessa
  SessionKey, hotkey a Saved in Automatic e altre combinazioni non osservate.
- Altre modalità/piste/key/layout, online/traffico/privacy, interruzioni
  controllate, endurance reale e misure indipendenti FPS/frametime/latency.
- Copertura di sorgenti, condizioni e annotazioni indipendenti sufficiente
  per il primo esperimento coach. Un solo eligible qui non soddisfa il gate.
- Limiti storage/ambiente del vecchio audit: percorso GUI su dati sacrificabili,
  symlink fisico bloccato da privilegio Windows 1314, power loss/hot unplug
  e filesystem diversi non certificati.

Riferimenti di valutazione:
[Cross-Finish](RIE_V7_3_V6B_CROSS_FINISH_CERTIFICATION.md),
[Double Flashback](RIE_V7_3_V6B_DOUBLE_FLASHBACK_CERTIFICATION.md),
[Validation Progress](RIE_V7_3_VALIDATION_PROGRESS.md),
[Post Audit Update](RIE_V7_3_POST_AUDIT_UPDATE.md),
[audit finale](RIE_V7_3_FINAL_VALIDATION_AUDIT.md),
[piano reale](RIE_V7_3_REAL_WORLD_TEST_PLAN.md),
[DATASET_GUIDE](DATASET_GUIDE.md),
[gate storico v7.3](RIE_V7_3_VALIDATION_GATE.json),
[gate di stabilizzazione](RIE_STABILIZATION_GATE.json).
I criteri obbligatori 7–8 conservano requisiti residui.
**Validation Gate globale CLOSED. Fase 2 CLOSED, non autorizzata.**
Nessuno snapshot storico del gate è stato modificato.

## 16. Un solo prossimo test prioritario

**Riconnessione breve del relay UDP mentre Automatic è sospeso sulla stessa
SessionKey EA.** Chiude una lacuna reale del lifecycle senza ripetere
la revoca del riferimento appena dimostrata. È una prova futura dell'utente;
nessuna delle seguenti azioni è stata eseguita durante questo audit.

1. Usare la stessa release validata, Source AUTO e Recorder Automatic applicato,
   sessione offline con UDP/Mixed e relay già configurato. Conservare porte,
   mapping e provider. Prima di procedere, verificare che l'ingresso UDP
   dell'app passi effettivamente da quel relay controllabile.
2. Lasciare partire una breve cattura Automatic, premere Stop & Save e attendere
   Saved verificato. Esportare e proteggere quella cattura. Annotare Capture ID,
   UID EA, source epoch e stato Automatic suspended for current session.
3. Restare nella stessa sessione, senza Reset acquisition o uscita al menu,
   con clock gioco che avanza. Interrompere per **3–5 s** e ripristinare soltanto
   il relay controllato, usando il suo meccanismo documentato e la stessa
   configurazione. Non riavviare RIE, F1 o Swofty.
4. Attendere almeno **10 s** dopo il ritorno UDP. Annotare/video orari di
   interruzione e ripristino, stato UDP, recorder e Capture ID. Il recorder
   deve restare Saved/sospeso; nessun nuovo Start Lifecycle o nuovo Capture ID
   deve comparire sulla medesima SessionKey.
5. Conservare export, manifest, parti, run, diagnostica, journal e log runtime
   prima/dopo, più le annotazioni indipendenti. La cattura già fermata non
   contiene il successivo gap: da sola non prova la mancata ripartenza.

Se UID/epoca/SessionKey cambiano, o il relay non causa un'interruzione UDP
osservabile, la prova non verifica il caso richiesto e va dichiarata tale.
Con Live ancora attivo è una riconnessione dell'ingresso UDP,
**non un blackout completo del RIE**. Non modificare la policy per ottenere PASS.

Nessuna modifica Rust/UI, build, hotfix, file reali, registro Protected, porte
o mapping; nessuna cancellazione/migrazione, Reset acquisition, avvio/arresto
di processi dell'utente, commit/push, v7.4 o apertura Fase 2 in questo audit.
Fmt/check/Clippy/test/release/benchmark precedenti non sono stati rieseguiti:
il lavoro aggiorna documentazione e verifica artefatti con la release esistente.
