# RIE v7.3 — V6-B Flashback Audit & Certification

Data: **12 dicembre 2026**, Europe/Rome. Codice, release, impostazioni e registrazioni esaminati in sola lettura.

## 1. Decisione e ambito

| Decisione | Esito |
| --- | --- |
| A. V6-B, due Flashback reali entro il giro, in giri distinti | **PASS** |
| B. Esclusione prestazionale dei giri 2 e 3 | **EXPECTED BEHAVIOR** per entrambi |
| C. Replay e integrità | **PASS** |
| D. Validation Gate globale / Fase 2 | **CLOSED / CLOSED, non autorizzata** |

Due payload EA originali `FLBK`, due restore target osservati e due rollback supportati dimostrano gli eventi nei giri **2 e 3**. La ricostruzione separata dei campioni conferma **79 e 164 campioni analitici scartati**, nessuna duplicazione del ramo e nessun cambio di identità fisica EA. I giri 1 e 4 rimangono riferimenti confermati compatibili; il confronto effettivo è **+123 ms**.

Il pilota dichiara intenzionali entrambi i Flashback. Questa dichiarazione documenta l'intenzione umana; pacchetti e clock dimostrano indipendentemente dal risultato preliminare gli eventi e i rollback. Non è stato fornito un nuovo video indipendente. Il PASS riguarda i due casi osservati: non equivale a Flashback ripetuti nello stesso giro, rollback oltre traguardo o certificazione completa di ogni variante V6-B.

## 2. Baseline, identità e sorgenti effettive

| Campo | Valore verificato |
| --- | --- |
| Algoritmo | `rie-deterministic-7.3` |
| Build recorder / analisi / export | `rie-07bcea3df586-0.2.0-a50540438087317f-release` |
| Capture ID | **`18f0960d7e91947c-3864`** |
| Report | [sessione-1797101640068-14436-1.report.json](../exports/sessione-1797101640068-14436-1.report.json) |
| Registrazione | [sessione-1797101236006-14436-0.f1rie](../exports/sessione-1797101236006-14436-0.f1rie) |
| Processo / Recorder | **14436 / Manual** |
| Pista / lunghezza EA | **track 0 / 5276 m** |
| Modalità EA / formato / game year / formula / team | **1, Practice / 2026 / 25 / 13 / 478** |
| UID EA / player | **2513824395957389736 / 21** |
| Epoca / generation originale | **0 / 2**, invariate |

Tutti i **159671 raw UDP** hanno lo stesso UID EA. I **144309 frame normalizzati** contengono **126892 Mixed e 17417 Udp**: Swofty attivo non significa che ogni frame sia Mixed. Gli HUD sono Mixed su 126892 frame, Udp su 17397 e Swofty su 20; questi ultimi mantengono il dominio analitico EA.

Swofty Live dichiara **SDK 10** e producer **84644461352663**, distinto dall'UID EA. L'ultima evidenza di fusione associa il player locale EA 21 al veicolo Live 21 tramite il nome attivo univoco e i predicati documentati. L'uguaglianza numerica degli indici non è la prova di identità. Il dato lunghezza Live è 5277 m, quello EA 5276 m: non vengono sostituiti l'uno all'altro.

`network_game=false` è osservato su **143953 frame**; negli altri 356 il canale è assente, mai true. Questo corrobora il contesto offline dichiarato, senza rendere disponibili le osservazioni mancanti.

La sessione analitica trattenuta è una. Il descrittore `context.identity.timeline=0` conserva l'identità iniziale; le timeline dei frame e degli eventi passano realmente **0, 1, 2**, rispettivamente su **49653, 45029, 49627 frame**. [Context::same_game_session](../src/intelligence/model.rs) separa il cambio di ramo dalla creazione di una nuova sessione fisica.

## 3. Cronologia dei giri e History ufficiale

Tempi e flags sono stati decodificati dai pacchetti EA Session History del **player 21**, poi confrontati con run/export/replay.

| Giro / History | Tempo EA e analitico | Flags validità | Conferma | Eligible / confirmed reference eligible | Motivo esclusione | Campioni trattenuti |
| --- | --- | --- | --- | --- | --- | ---: |
| **1 / 1** | **81678 ms — 1:21.678** | **0x0F**, valido | **Confirmed** | **true / true** | Nessuno | **942** |
| **2 / 2** | **82513 ms — 1:22.513** | **0x0F**, valido | **Confirmed** | **false / false** | **flashback** | **944** |
| **3 / 3** | **81010 ms — 1:21.010** | **0x0F**, valido | **Confirmed** | **false / false** | **flashback** | **951** |
| **4 / 4** | **81801 ms — 1:21.801** | **0x0F**, valido | **Confirmed** | **true / true** | Nessuno | **954** |

| Giro | Inizio / completamento, acquisizione us | Prima corrispondenza History, us |
| --- | --- | ---: |
| 1 | **201566520 / 283266185** | **283800373** |
| 2 | **283266185 / 380909131** | **381985984** |
| 3 | **380909131 / 478114121** | **478881102** |
| 4 | **478114121 / 559920720** | **560281963** |

La History raw passa da nessun giro completo ai quattro record sopra, senza un tempo completo alternativo per i rami annullati. Le prime corrispondenze arrivano dopo i rispettivi completamenti analitici. Le quattro iniziali attese di abbinamento non rimangono errori: `history_confirmations=4`, `history_invalidations=0`, nessun record ufficiale finale senza giro analitico trattenuto.

Tutti i giri hanno `official_game_validity=Confirmed`, `telemetry_integrity=Coherent` e `descriptive_analysis_eligible=true`. Questi campi non sostituiscono `performance_reference_eligible`: quest'ultimo è false per 2/3. Il giro 3 è il più veloce ufficialmente, ma non diventa un riferimento RIE perché contiene Flashback.

È presente un **giro 5 incompleto**, con 30 campioni e ultimo progresso **177,179688 m**. Non viene contato come completamento o riferimento confermato. Nessun giro completato è stato rimosso dai due rollback: entrambi restano entro il rispettivo giro corrente.

## 4. Evidenza originale dei Flashback e restore target

I timestamp di questa sezione sono microsecondi del clock di acquisizione. Il clock EA è espresso separatamente in secondi. Il target contiene un **game frame EA**, distinto dall'overall frame di consegna e dai frame Live.

| Evidenza | Flashback 1, giro 2 | Flashback 2, giro 3 |
| --- | --- | --- |
| Ultimo raw Lap prima del rollback, us | **296981060** | **425242330** |
| Clock EA / timer giro prima | **269,274933 s / 13733 ms** | **382,408112 s / 44327 ms** |
| Distanza prima | **970,502441 m** | **3018,845703 m** |
| Raw evento EA | Packet ID **3**, codice **FLBK** | Packet ID **3**, codice **FLBK** |
| Ricezione evento, us | **304412117** | **428798908** |
| Game frame / overall frame dell'evento | **9861 / 9861** | **16653 / 17020** |
| Payload codice + target, esadecimale | `464c424b1625000035958343` | `464c424b763e000014aeb943` |
| Restore target: game frame / clock EA | **9494 / 263,1656799316406 s** | **15990 / 371,3599853515625 s** |
| Primo raw Lap dopo evento, us | **306039349** | **430426210** |
| Clock / distanza di quel raw | **263,208740 s / 534,960938 m** | **371,408752 s / 2094,150391 m** |
| Rollback RIE rilevato e ripreso, us | **306055936** | **430443194** |
| Clock / distanza alla ripresa verificata | **263,226868 s / 535,942383 m** | **371,426697 s / 2095,356445 m** |
| Timer giro alla ripresa | **7671 ms** | **33357 ms** |
| Game frame / overall frame alla ripresa | **9495 / 9862** | **15991 / 17021** |
| Timeline precedente / successiva | **0 / 1** | **1 / 2** |

La decodifica usa i campi documentati del parser [FLBK](../src/telemetry/protocol.rs): codice ai byte 29–32, restore frame a 33 e restore time float a 37. Entrambi i target coincidono esattamente con quelli trattenuti dalla CLI ufficiale e nel report. I raw Lap mostrano esattamente due arretramenti del clock, nei giri corretti e con lo stesso UID/player.

I primi raw dopo l'evento mantengono l'overall frame dell'evento. La timeline analitica cambia al successivo aggiornamento autorevole, circa 16–17 ms dopo: il guardrail del lifecycle attende osservazioni fresche e impedisce l'analisi prematura del ramo. I clock alla ripresa verificata sono **61,187744 ms** e **66,711426 ms** dopo i rispettivi target, coerenti con osservazioni successive al punto di restore.

Motion conferma il ritorno spaziale: le coordinate X/Z passano circa da **(−675,134; −274,197)** a **(−386,073; 49,299) m**, e da **(59,077; 26,435)** a **(−55,101; −806,781) m** nei raw che delimitano i due eventi. Sono campioni reali, non un'interpolazione della posizione esatta del target. Il target FLBK non trasmette coordinate spaziali.

I tempi di ricezione, scelta del target, prima osservazione restaurata e applicazione analitica sono quindi distinti. Non si deduce l'esatta durata del menu dalle loro differenze.

## 5. Rami scartati e campioni conservati

Una ricostruzione diagnostica separata legge i frame originali e riproduce la selezione spaziale esistente di almeno **5 m**, poi taglia al prefisso coperto da **entrambi** i vincoli del target: clock e game frame. La verifica non usa i conteggi preliminari come risultato imposto; confronta alla fine tutti i conteggi con la release.

| Ricostruzione | Giro 2 | Giro 3 |
| --- | ---: | ---: |
| Campioni del giro prima del taglio | **171** | **541** |
| Prefisso conservato | **92**, timeline 0 | **377**, timeline 1 |
| Suffisso annullato | **79**, timeline 0 | **164**, timeline 1 |
| Nuovi campioni dopo restore | **852**, timeline 1 | **574**, timeline 2 |
| Campioni finali del giro | **944 = 92 + 852** | **951 = 377 + 574** |
| Ultimo campione del prefisso, distanza | **528,349609 m** | **2085,270508 m** |
| Clock / game frame di quell'anchor | **263,082581 s / 9484** | **371,277069 s / 15984** |
| Distanze del suffisso annullato, primo–ultimo | **534,261719–966,363770 m** | **2091,268555–3017,413086 m** |
| Clock del suffisso annullato, primo–ultimo | **263,193909–269,223083 s** | **371,362274–382,391174 s** |

Gli anchor precedono i target di **83,099365 ms** e **82,916260 ms**, entro il limite invariato di 250 ms e con game frame precedente al target. Gli anchor sono gli ultimi campioni analitici spaziali conservabili, non necessariamente i raw Lap più vicini al punto di restore. Questo spiega perché i conteggi non sono numeri di pacchetti o di pubblicazioni UI.

Le identità dei campioni annullati non intersecano quelle del ramo trattenuto. Distanza, timer giro e clock EA rimangono monotoni nel ramo ricostruito; tutti i campioni usano sorgente Lap **Udp**. I conteggi finali **942/944/951/954**, e i 30 del giro incompleto, coincidono con quelli della release. Non risultano duplicazioni o concatenazioni con il suffisso annullato.

I giri esclusi non hanno oggetti comparison e non possono contribuire ai riferimenti. Il giro 1 ha 942 campioni di timeline 0 e precede entrambi i target; il giro 4 ha 954 campioni di timeline 2, successivi al secondo restore. Il confronto usa questi due insiemi, non i giri 2/3. Il cambio di timeline non elimina un completamento precedente al target rimasto valido.

**Nessun raw o frame originale viene eliminato dal disco:** il taglio riguarda soltanto il ramo analitico. Elenchi completi dei campioni conservati e annullati: [sample-provenance.json](../.cache/rie-v7-3-v6b-flashback-20261212-14436/sample-provenance.json). Controlli di monotonia e sorgente: [branch-validation.json](../.cache/rie-v7-3-v6b-flashback-20261212-14436/branch-validation.json).

## 6. Diagnosi dei rifiuti

| Giro | Classificazione | Causa dimostrata |
| --- | --- | --- |
| 2 | **EXPECTED BEHAVIOR** | Evento EA FLBK e timeline 0→1, restore supportato; unico motivo finale **flashback** |
| 3 | **EXPECTED BEHAVIOR** | Secondo evento EA FLBK e timeline 1→2, restore supportato; unico motivo finale **flashback** |

Il contratto [RIE_DESIGN](RIE_DESIGN.md) esclude i giri con Flashback dai riferimenti prestazionali e dall'apprendimento, anche se il rollback è ricostruibile e la History EA li conferma validi. [restore_branch](../src/intelligence/analysis/lifecycle.rs) conserva il prefisso ricostruibile, scarta il suffisso abbandonato e applica `lap.reject("flashback")`.

L'evidenza del rifiuto espone il requisito: «Flashback excludes performance use; analytical rollback also needs an observed target and retained prefix.» In questa cattura entrambe le condizioni per ricostruire il ramo sono presenti; ciò non rimuove l'esclusione prestazionale. `rejected_laps=2`, `supported_rollbacks=2`, `unresolved_rollbacks=0` sono pertanto coerenti fra loro.

I rifiuti non derivano da falsa invalidità EA, cambi di setup, UID nuovo o dati di ripresa mancanti rimasti irrisolti. La disponibilità temporaneamente assente dopo il restore viene riacquisita; nessun ulteriore motivo rimane nei giri. Il secondo Flashback intenzionale riproduce la stessa politica, non dimostra un bug nel primo.

**Nessun nuovo bug P0–P3 confermato; nessun hotfix proposto o implementato.** Le regressioni già pertinenti includono `single_flashback_replaces_only_the_abandoned_analytical_suffix`, `repeated_flashbacks_do_not_duplicate_samples_lap_times_or_statistics` e `official_history_invalidates_a_reconstructed_flashback_lap_independently` in [pause_flashback.rs](../tests/pause_flashback.rs). Non sono state ricompilate o rieseguite in questo audit documentale.

## 7. Giri puliti, setup e confronto effettivo

**PASS:** `reference_sequence=1`, `confirmed_reference_sequence=1`, `lap4.comparison.reference_sequence=1`. Il totale è **81801 − 81678 = +123 ms**. Entrambi i giri sono Confirmed, eligible e `confirmed_reference_eligible=true`.

I **764 pacchetti raw Car Setup** contengono un unico record auto distinto, sempre BB **56%**. I giri 1 e 4 hanno tutti i campi ComparisonConditions disponibili e identici:

| Campo | Valore comune osservato |
| --- | --- |
| Ali / differenziale on-off / engine braking | **37–25 / 85–35% / 50%** |
| Camber / toe anteriore-posteriore | **−3,5°–−2,0° / 0,0°–0,1°** |
| Sospensioni / barre / altezze | **39–11 / 3–11 / 22–46** |
| Pressione freno / brake bias | **100% / 56%** |
| Pressioni pneumatici, ordine vettore registrato | **21,4 / 21,4 / 28,5 / 28,5 psi** |
| Ballast / fuel load impostato | **6 / 10 kg** |
| Meteo / compound effettivo / TC / ABS | **1 / 18 / 0 / true** |
| Temperature pista / aria | **32°C / 22°C** |

Il carburante effettivo varia: **8,716–7,478 kg** nel giro 1 e **5,054–3,810 kg** nel giro 4; età gomme rispettivamente **0** e **2–3 giri**. Questi campi non fanno parte del contratto ComparisonConditions. L'ammissibilità RIE non prova condizioni fisiche perfettamente uguali e il delta non certifica l'accuratezza del futuro Driving Coach.

Il confronto pubblica **1054 punti di trace**, da **5 a 5270 m**, e **51 microsettori**, da **100 a 5200 m**. Ogni delta della trace è stato ricalcolato dai soli campioni dei giri puliti; errore aritmetico massimo **7,28×10⁻¹² ms**. Tutti i 51 microsettori sono ricostruiti con errore numerico 0. La tolleranza del ricalcolo Python riguarda esclusivamente l'aritmetica float: il confronto run/export/replay rimane un'uguaglianza integrale esatta.

La trace varia fra **−30,846747 e +436,126562 ms**; l'ultimo punto è **105,143748 ms**. La somma dei microsettori è **120,750093 ms**. Sono coperture parziali, senza il traguardo completo: questi numeri non devono uguagliare 123 ms. Non sono stati aggiunti punti o extrapolati canali mancanti. L'intero oggetto comparison, comprese trace e microsettori, è inoltre identico nel reparse raw.

## 8. Manifest, recorder, integrità e replay

| Controllo | Evidenza |
| --- | --- |
| Frame normalizzati / raw UDP fisicamente registrati | **144309 / 159671** |
| Segmenti / byte dei soli segmenti | **3 / 751647524 B** |
| Byte segmento 0 / 1 / 2 | **268430032 / 268430646 / 214786846 B** |
| Gruppo completo con manifest, run, diagnostica e report | **7 file / 752627167 B** |
| Header / footer verificati | **3 / 3**, stesso Capture ID, indici e conteggi coerenti |
| Complete / integrity verified / dropped inputs | **true / true / 0** |
| Segmenti mancanti/incompleti, manifest mancante, tail troncata | **Nessuno** |
| Errori analisi / registrazione | **null / null** |
| Export | **Finalizzato**, Capture ID e build corretti |
| Replay normalizzato | **Intera `analysis` identica a run ed export**, senza campi esclusi o tolleranze |

È stata usata la CLI release già validata, senza ricompilare:
`.cache/rie-v7-3-20261210-6a1e/target/release/race-intelligence.exe`,
SHA-256 **`153ca90478435f9b85a669bc0d107641c7cd673a11639653ca275aa15a5c5a10`**.
`analyze`, `timeline`, `reparse-udp` e due inventari da processi CLI distinti hanno exit code 0; [commands.json](../.cache/rie-v7-3-v6b-flashback-20261212-14436/commands.json) conserva argomenti e durate.

Il journal del report contiene **18 eventi, 0 omessi**: un Start **Hotkey**, uno Stop **Ui** e un Export **Ui**, in Manual e con lo stesso ID una volta aperta la cattura. La diagnostica è un prefisso coerente del journal successivo. Nessun comando di chiusura o riavvio è interposto ai Flashback.

| Stop, Command ID 2 | Timestamp acquisizione us |
| --- | ---: |
| Requested / enqueued StopRequested | **564211533 / 564211536** |
| Worker received / accepted | **564219570 / 564219582** |
| Draining / Finalizing | **564219587 / 564219593** |
| Verifying | **564228179** |
| Completed, Saved · verified | **567343958** |

Ingresso worker dopo **8037 us**. Fra i timestamp richiesta/Saved trascorrono **3,132425 s**; il campo latency del journal riporta **3,132426 s**. Si conserva questa differenza di 1 us tra rilevazioni, senza convertirla in un errore recorder. La cattura resta Manual per l'intera finestra **165584478–564227631 us**, circa **398,643153 s**. Non richiede recupero.

### Reparse raw: invarianti e differenze

Il reparse riproduce tutti e quattro i tempi, la validità ufficiale, le conferme, le ammissioni/esclusioni, i due target, le timeline, i tagli **79/164**, zero rollback irrisolti e il comparison integrale. I raw non contengono errori di parsing né marker registrati di perdita/context mancante.

L'analysis raw non è identica in ogni campo: **394 differenze** sono conservate integralmente in [raw-analysis-differences.json](../.cache/rie-v7-3-v6b-flashback-20261212-14436/raw-analysis-differences.json). Includono generation locale **1 anziché 2**, dichiarazioni/provenienza dei canali, qualità e disponibilità, osservazioni History e microtimestamp. La rilevazione raw dei rollback precede quella normalizzata di **14 us** per entrambi.

Il raw reparse conta **144311 osservazioni analitiche**, contro 144309 normalizzate; entrambi i contatori parser accepted valgono **144309**. La differenza di due osservazioni è spiegata dai due FLBK: ciascuno condivide packet ID 3/overall frame con un precedente **BUTN**. [TelemetryState::apply](../src/telemetry/state.rs) conserva il nuovo target e restituisce true senza incrementare accepted/last_packet in quel ramo. Il reparse normalizza il ritorno true; [SourceManager::snapshots](../src/telemetry/sources/mod.rs) non cambia AnalysisStamp e pubblica il target con il successivo pacchetto accettato. I `received_us` originali restano conservati. Evidenza raw e timestamp delle pubblicazioni: [publication-cadence.json](../.cache/rie-v7-3-v6b-flashback-20261212-14436/publication-cadence.json). Non sono due input recorder persi né due Flashback aggiuntivi.

Resta il limite diagnostico noto delle epoche start/end null nella CaptureIdentity CLI; run, report e frame originali conservano **0**. Il reparse non ricrea mapping Swofty, cadenza originale di pubblicazione o eventi OS del receiver. Queste differenze non sono nascoste dietro l'uguaglianza del replay normalizzato.

## 9. Protezione persistente e conservazione

**Cattura protetta: sì.** Entrambi gli inventari da processi CLI nuovi rileggono dal disco `protected=true`, `protection_locked=false`, `complete=true`, `verified=true`, nessuna dipendenza irrisolta e `deletion_block="Protected dataset"`.

`exports/.f1rie-protection.json` esiste, è JSON valido schema 1, contiene l'ID esatto e non presenta duplicati. SHA-256: **`da695b5c1d4fa1fe10663b4ced962cea08f485c1254e250c42588e729956962c`**. La protezione persistente modificabile è distinta da quella immutabile locked: locked=false non costituisce un fallimento. Nessuna modifica al registro, nessun cleanup e nessuna riapertura di processi da parte dell'audit.

Prima delle analisi sono state congelate le impronte di **585 originali**, inclusi tutti i **293 file di exports**, sorgenti, impostazioni, documenti preesistenti e tre eseguibili release. I **129 input della release** coincidono con le impronte validate. Controllo finale SHA-256/dimensioni/mtime/identità fisiche: [preservation-after.json](../.cache/rie-v7-3-v6b-flashback-20261212-14436/preservation-after.json).

Le sole modifiche documentali intenzionali sono questo nuovo report e la sezione corrente di `docs/PROJECT_STATUS.md`. Il testo dalla sezione «Recorder e storage RIE v7.3» in poi resta identico byte per byte; gli audit precedenti, inclusa la certificazione V6-A, i gate storici e tutte le modifiche preesistenti rimangono preservati.

## 10. Anomalie, rischi residui e bug confermati

- **Nessun nuovo bug confermato** e nessun P0/P1 dimostrato nei percorsi esaminati. I due rifiuti sono policy esplicita, non un difetto da aggirare.
- Assenze di metadata nei giri 2/3 durante il restore: **181 frame senza setup, 178 senza condizioni e 12 senza resources/tyre_state per ciascun giro**. Restano assenze; la riacquisizione restituisce i valori precedenti e l'unico rifiuto finale è flashback.
- I campioni descrittivi coerenti dei giri ricostruiti non diventano dati prestazionali ammessi. La conservazione del prefisso non autorizza coaching sui giri esclusi.
- Il giro 5 è incompleto; gli estremi mancanti di trace/microsettori non sono stati completati artificialmente.
- Le differenze di generation, pubblicazione, qualità e metadati CLI del reparse sono documentate. Non si equiparano UID, frame o clock Live a quelli EA.
- Circa 6 minuti e 39 secondi di registrazione con tre segmenti non certificano endurance. Non sono state misurate prestazioni del gioco, FPS o latenza ottica; i timing aggregati nulli/zero non costituiscono misure di performance.
- Non sono disponibili nuove annotazioni video indipendenti per accuracy del coach. Fuel ed età gomme differenti limitano l'interpretazione causale del confronto.

L'ispezione supplementare è riproducibile con [inspect_flashbacks.py](../.cache/rie-v7-3-v6b-flashback-20261212-14436/inspect_flashbacks.py); [certification-evidence.json](../.cache/rie-v7-3-v6b-flashback-20261212-14436/certification-evidence.json) conserva **42 controlli diagnostici superati**, decisioni, conteggi, journal e riferimenti originali. Nessun risultato sintetico è stato presentato come nuova guida reale.

## 11. Requisiti chiusi e gate globale

**Chiusi nel campione:** due Flashback intra-giro reali in Practice offline UDP/Mixed; target EA conservato anche con fallback HUD; timeline corrette senza nuovo UID/generation; taglio del solo suffisso annullato; esclusione prestazionale indipendente dalla validità EA; riferimenti puliti prima/dopo e confronto +123 ms; recorder Manual continuo, Saved verificato, export associato, replay integrale e protezione persistente.

La [certificazione V6-A](RIE_V7_3_V6A_FINAL_CERTIFICATION.md) resta PASS nel proprio perimetro. Questo audit aggiunge Flashback e una modalità Practice osservata; non richiede di ripetere i controlli positivi già chiusi. [Validation Progress](RIE_V7_3_VALIDATION_PROGRESS.md) e il [piano reale v7.3](RIE_V7_3_REAL_WORLD_TEST_PLAN.md) restano documenti storici, non riscritti.

**Ancora aperti:** rollback oltre traguardo con revoca del completamento abbandonato; Flashback ripetuti sullo stesso giro/ramo; revoca tardiva History di un riferimento già ammesso; interruzioni controllate e riconnessione durante sospensione Automatic; altre modalità, piste/key/layout modificati; online/traffico/privacy; stint reale di endurance e misure indipendenti FPS/frametime/latency; sufficienza complessiva di condizioni, copertura e annotazioni per il coach. Due eventi in giri distinti non chiudono ogni scenario di Flashback doppio.

Restano inoltre i limiti storage/ambiente del vecchio audit: percorso GUI conferma/rifiuto su archivi sacrificabili, symlink fisico bloccato dal privilegio Windows 1314, power loss/hot unplug e filesystem diversi non certificati.

I criteri obbligatori 7–8 del [gate di stabilizzazione](RIE_STABILIZATION_GATE.json), lo [snapshot v7.3](RIE_V7_3_VALIDATION_GATE.json) e il [DATASET_GUIDE](DATASET_GUIDE.md) mantengono requisiti residui. **Validation Gate globale CLOSED. Fase 2 CLOSED, non autorizzata.** Nessun criterio o snapshot storico è stato cambiato per ottenere il PASS di questa cattura.

## 12. Un solo prossimo test prioritario

**V6-B, un Flashback oltre il traguardo con target nel giro appena completato.** Verifica la revoca di un completamento abbandonato; non ripete i due casi intra-giro già conclusi.

1. L'utente usi la stessa release e il percorso UDP/Swofty esistente, in prove libere offline che consentano il Flashback. Recorder Manual; stessa auto/pista/setup/assistenze, nessun Reset acquisition e nessuna modifica a porte o mapping. Avviare la cattura prima del primo giro del controllo e annotare/video tempi, numeri giro e validità dal gioco.
2. Completare un giro pulito di riferimento con History, quindi un secondo giro pulito. Nei primi secondi del giro successivo effettuare **un solo Flashback**, scegliendo un target negli ultimi secondi del giro appena concluso, **prima della linea**. Annotare posizione/numero giro prima dell'azione, target e ripresa effettiva. Se il gioco non consente quel target, dichiarare il caso non eseguito.
3. Riattraversare il traguardo dal ramo restaurato, poi completare un nuovo giro pulito e il passaggio necessario alla conferma History. Stop & Save, attendere Saved verificato, esportare e proteggere il nuovo ID. Conservare tutti i segmenti, sidecar, report e note originali.

La successiva verifica dovrà mostrare il target sul giro precedente, almeno un completamento abbandonato rimosso dal ramo analitico, riferimenti/statistiche rivalutati, giro coinvolto escluso per Flashback e nessun dato concatenato al ramo scartato. Non certifica automaticamente la revoca tardiva History senza Flashback o tutte le altre condizioni del gate.

Nessuna modifica Rust/UI, nuova build, correzione, cancellazione, migrazione, protezione, impostazione, avvio/arresto di F1/Swofty/gateway, commit/push, sviluppo v7.4 o Driving Coach eseguiti. I check di compilazione/test/benchmark precedenti non sono stati rieseguiti: questo audit usa soltanto la release già validata e aggiorna documentazione.
