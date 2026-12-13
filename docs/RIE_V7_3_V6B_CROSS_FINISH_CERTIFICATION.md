# RIE v7.3 — V6-B Cross-Finish Flashback Certification

Data: **12 dicembre 2026**, Europe/Rome. Audit in sola lettura di codice, release, impostazioni e registrazioni originali.

## 1. Decisione e perimetro

| Decisione | Esito |
| --- | --- |
| A. Cross-Finish Flashback osservato | **PASS** |
| B. `progress_reversed` del giro 2 | **EXPECTED BEHAVIOR**, osservazione EA precedente al Flashback e conservata nel prefisso |
| C. Replay / integrità / protezione persistente | **PASS / PASS / PASS** |
| D. Validation Gate globale / Fase 2 | **CLOSED / CLOSED, non autorizzata** |

Un evento EA originale `FLBK` riporta il pilota dal giro 3 al giro 2, prima della linea. RIE revoca un completamento già confermato da **1:21.496**, conserva un solo giro 2 ricostruito da **1:21.545** ed elimina dal ramo analitico **72 campioni**, compresi quelli del giro 3 abbandonato. Il confronto dei giri puliti 1/3 è **+372 ms** e usa soltanto i loro campioni.

Il rifiuto `progress_reversed` non nasce durante il restore: il canale Lap Distance EA arretra di **1,2685546875 m** all'inizio del giro 2, molto prima del target. La successiva ricostruzione deve conservarne l'evidenza. Il giro finale ha due motivi distinti e rimane correttamente escluso.

**Limite della certificazione:** il completamento revocato era Confirmed ma già non eligible per quel calo di progressione. La revoca di un riferimento precedentemente eligible non è dimostrata da questo campione. Il PASS certifica la revoca del completamento e il ramo unico osservati, senza convertire questa limitazione in un requisito superato.

Questo è un nuovo test, distinto dai [due Flashback intra-giro precedenti](RIE_V7_3_V6B_FLASHBACK_CERTIFICATION.md). Nessun criterio del gate è stato modificato.

## 2. Baseline, identità e sorgenti

| Campo | Valore verificato |
| --- | --- |
| Algoritmo | `rie-deterministic-7.3` |
| Build recorder / analisi / export | `rie-07bcea3df586-0.2.0-a50540438087317f-release` |
| Capture ID | **`18f0985657f41a9c-3864`** |
| Report | [sessione-1797104062019-14436-3.report.json](../exports/sessione-1797104062019-14436-3.report.json) |
| Registrazione | [sessione-1797103747913-14436-2.f1rie](../exports/sessione-1797103747913-14436-2.f1rie) |
| Processo / Recorder | **14436 / Manual** |
| Pista / modo / formato / game year | **EA track 0, 5276 m / Practice 1 / 2026 / 25** |
| Formula / team / player | **13 / 478 / 21** |
| UID EA | **13122134691237378149** |
| Source epoch / generation originale | **0 / 9**, invariati nella cattura |
| Timeline originale prima / dopo restore | **12 / 13** |

Tutti i **122343 raw UDP** hanno lo stesso UID EA; la sessione analitica trattenuta è una. I **110578 frame** sono **93338 Mixed e 17240 Udp**. Gli HUD sono Mixed su 93338 frame, Udp su 17230 e Swofty su 10; questi dieci mantengono timing/identità EA. Swofty attivo non rende ogni frame Mixed.

Swofty Live SDK **10** ha producer **84644461352663**, distinto dall'UID EA. Il mapping finale documenta l'abbinamento locale tramite nome univoco e predicati di compatibilità; UID, frame e clock dei provider non vengono equiparati. La lunghezza Live osservata è 5277 m, quella EA 5276 m. `network_game=false` è disponibile su 110400 frame; negli altri 178 il canale manca, mai true.

I frame delle timeline 12/13 sono rispettivamente **78337 / 32241**. Questi sono numeri di ramo del processo già attivo, non dodici Flashback contenuti in questo file. Il descrittore della sessione conserva la timeline iniziale 12; gli eventi/frame documentano il passaggio a 13. Il reparse raw riparte invece da generation locale 1 e timeline 0, poi 1, con lo stesso UID fisico.

## 3. Cronologia completa dei completamenti

Timestamp di acquisizione in **us**, distinti dal game clock EA. I tempi sono ricavati dai raw Lap Data e Session History, non assunti dai risultati preliminari.

| Versione del completamento | Completamento analitico us | Prima History raw us | Tempo ufficiale | Flags / conferma | Destino analitico |
| --- | ---: | ---: | --- | --- | --- |
| Giro 1 | **2800186802** | **2801163349** | **81936 ms — 1:21.936** | **0x0F / Confirmed** | Trattenuto, eligible |
| Giro 2, ramo iniziale A | **2881678638** | **2882557094** | **81496 ms — 1:21.496** | **0x0F / Confirmed** | Completamento revocato dal restore; già escluso per progress_reversed |
| Giro 2, ramo restaurato B | **2900629201** | **2901295726** | **81545 ms — 1:21.545** | **0x0F / Confirmed** | Unico giro 2 finale, escluso |
| Giro 3, ramo restaurato | **2982945725** | **2983803506** | **82308 ms — 1:22.308** | **0x0F / Confirmed** | Trattenuto, eligible |

Il primo attraversamento abbandonato del giro 2 è esplicito nei raw:

- Prima della linea: **2881661677 us**, giro 2, **5275,130371 m**, timer **81475 ms**, game clock **318,609467 s**, frame **12788**.
- Dopo la linea: **2881678614 us**, giro 3, **0,004883 m**, timer 0, `previous_ms=81496`, game clock **318,626587 s**, frame **12789**.

Il nuovo attraversamento dopo restore è distinto:

- Prima della linea: **2900621105 us**, giro 2, **5275,327637 m**, timer **81546 ms**, game clock **318,676880 s**.
- Dopo la linea: **2900629191 us**, giro 3, **0,125977 m**, timer 0, `previous_ms=81545`, game clock **318,685638 s**, game frame **12793**, overall frame **13084**.

Il tempo della versione B differisce di **+49 ms** da A. Non sono due giri 2 finali. I raw conservano entrambe le percorrenze, mentre l'analysis finale contiene soltanto le sequenze **1, 2, 3**. Il giro 4 è incompleto, con **22 campioni** e ultimo progresso **127,910156 m**, e non è promosso a completamento.

Evidenze: [capture-inspection.json](../.cache/rie-v7-3-v6b-cross-finish-20261212-14436/capture-inspection.json), [boundary-and-context-evidence.json](../.cache/rie-v7-3-v6b-cross-finish-20261212-14436/boundary-and-context-evidence.json).

## 4. Evento FLBK, restore target e ritorno oltre la linea

| Osservazione | Valore |
| --- | --- |
| Ultimo raw Lap prima dell'evento | **2884938040 us**, giro **3**, **298,690430 m**, timer **3266 ms** |
| Game clock / game frame di quell'osservazione | **321,893768 s / 12988** |
| Evento EA originale | Packet ID **3**, codice **FLBK**, ricevuto a **2897417385 us** |
| Game clock / game frame / overall frame dell'evento | **321,90234375 s / 12989 / 12989** |
| Payload codice + target, esadecimale | **`464c424b9a3100008c859e43`** |
| Restore target documentato | **game frame 12698 / game clock 317,0433349609375 s** |
| Raw originale vicino al target, prima del rollback | **2880094367 us**, giro **2**, **5140,113770 m**, game clock **317,042633 s** |
| Primo raw Lap dopo evento | **2899046761 us**, giro **2**, **5143,810059 m**, timer **79963 ms**, clock **317,102203 s** |
| Restore rilevato e ripreso da RIE | **2899063779 us**, timeline **13**, giro **2** |
| Progresso alla ripresa verificata | **5145,197754 m / 79979 ms / 317,120331 s** |
| Game frame / overall frame alla ripresa | **12699 / 12990** |

Il target precede il completamento A, il suo game frame è precedente al passaggio di linea 12789 e il restore ricade nel giro 2. Il pilota era già nel giro 3 prima dell'evento: è quindi un **Cross-Finish reale**. UID, player, generation ed epoca EA restano invariati; cambia soltanto il ramo 12/13.

Il target è decodificato ai byte documentati del parser [FLBK](../src/telemetry/protocol.rs): game frame a 33 e game clock float a 37. Non è un frame Live né l'overall frame di consegna. L'osservazione restaurata è **76,995850 ms** dopo il target, coerente con una prima osservazione successiva al punto scelto.

Motion conferma il ritorno spaziale: X/Z passa circa da **(−332,636; 256,786) m** a **(−20,823; 555,006) m** nei raw che delimitano il restore. Non sono coordinate interpolate del target. La durata del menu non viene dedotta dai timestamp di consegna.

## 5. Revoca dimostrata con la release ufficiale

Oltre al replay completo, la stessa CLI release ha analizzato prefissi dei frame originali per osservare gli stati intermedi dell'Engine. Il nuovo file diagnostico in `.cache/` contiene header iniziale e record normalizzati **copiati byte per byte**, con crescita soltanto per append. Raw/footer sono omessi; il prefisso è **intenzionalmente incompleto**, non una nuova acquisizione certificata. Gli originali rimangono integrali.

Ogni snapshot conserva limite di byte, SHA-256, ultimo frame, comando ed exit code. Non si usano i flag di completezza dei prefissi per valutare l'integrità della cattura originale. [prefix-state-evidence.json](../.cache/rie-v7-3-v6b-cross-finish-20261212-14436/prefix-state-evidence.json) contiene sei stati e le verifiche di impronta dei relativi prefissi.

| Stato osservato con CLI | Giri completati trattenuti | Giro corrente | Conferme History cumulative |
| --- | --- | --- | ---: |
| Prima del restore, ultimo frame **2884963999 us** | 1 e **2/A da 81496 ms**, entrambi Confirmed | Giro 3, **49 campioni** | **2** |
| Subito dopo restore, **2899063779 us** | **Solo giro 1** | **Giro 2 riaperto**, 927 campioni inclusa la prima nuova osservazione | **2** |
| Nuovo completamento, **2900629201 us** | 1 e **2/B da 81545 ms**, B ancora Provisional | Nuovo giro 3 | **2** |
| Nuova History pubblicata, **2901295939 us** | 1 e 2/B, B **Confirmed** | Nuovo giro 3 | **3** |
| Report finale | **1, 2/B, 3**, tutti Confirmed | Giro 4 incompleto | **4** |

La revoca non è dedotta dal solo counter `discarded_completed_laps=1`: la CLI mostra direttamente la sparizione di 2/A dalla lista dei completati e la riapertura di 2. `next_sequence` viene riutilizzata per conservare una sola versione finale del successivo giro 3. Nessun completamento del ramo A rimane duplicato nella lista finale.

Il riferimento confermato rimane **sequenza 1** in tutti gli snapshot. 2/A era già `eligible=false`, `confirmed_reference_eligible=false`: questo file non prova la revoca di un best lap precedentemente ammissibile.

## 6. Indagine prioritaria: progress_reversed

**Classificazione dimostrata: EXPECTED BEHAVIOR.** Si tratta di una diversa osservazione nel prefisso conservato, non di un effetto transitorio prima del restore oltre linea.

| Campo EA originale | Prima | Dopo |
| --- | ---: | ---: |
| Raw timestamp us | **2805828096** | **2805845670** |
| Numero giro | **2** | **2** |
| Game frame / overall frame | **8219 / 8219** | **8220 / 8220** |
| Distanza m | **419,9794921875** | **418,7109375** |
| Timer giro ms | **5633** | **5650** |
| Game clock s | **242,78054809570312** | **242,79734802246094** |
| Invalid / pit | **false / 0** | **false / 0** |

La distanza arretra di **1,2685546875 m**, mentre timer e game clock avanzano. Il frame normalizzato del rifiuto arriva a **2805845706 us**, 36 us dopo il raw: Lap source **Udp**, frame 8220, age 36 us, UID/generation/player invariati e timeline **12**. Non contiene un canale Flashback.

Il primo motivo applicato è quindi **progress_reversed**, a circa 419 m e 5,650 s del giro 2. Il Flashback è ricevuto **91,571679 s dopo** e il restore analitico avviene **93,218073 s dopo**, sulla timeline 13. Non sono due etichette della medesima transizione di linea.

Percorso del codice verificato:

1. [Engine::ingest](../src/intelligence/analysis.rs) confronta la progressione con l'osservazione EA precedente. Quando diminuisce la distanza o il timer, applica `lap.reject("progress_reversed")`, incrementa `progress_reversal_observations` e cambia span.
2. [Boundary reconciliation](../src/intelligence/analysis/boundary.rs) non tratta questo caso: il canale Lap è Udp, non Swofty; inoltre 419 m è lontano dai confini da 25 m. Tutti i contatori boundary del file sono zero.
3. [restore_branch](../src/intelligence/analysis/lifecycle.rs) conserva solo il prefisso fino all'anchor a **2880077463 us** di ricezione. Il rifiuto a 2805845706 us precede quel cutoff e deve restare. L'anchor appartiene già allo span 1.
4. Lo stesso restore applica **flashback** al giro 2 riaperto. L'ordine finale è `['progress_reversed', 'flashback']`.

Sono pertanto corrette contemporaneamente **una osservazione progress_reversal**, **un evento Flashback**, **un giro rifiutato** e **due motivi per quel giro**. `retained_laps_by_rejection_reason` conta una volta il giro 2 in ciascuna categoria; non significa due giri rifiutati. `last_rejection=progress_reversed` deriva dal primo motivo del giro classificato da `finish`, non prova un nuovo arretramento dopo il Flashback.

Il dato EA dimostra un calo della progressione trasmessa. Non sono dimostrate l'azione fisica del pilota, retromarcia, errore di proiezione o altra causa nel gioco: manca video indipendente. Questa incertezza sulla causa fisica non rende errata l'applicazione del contratto monotono RIE al dato originale.

## 7. History: quattro conferme, tre risultati finali

I pacchetti Session History locali mostrano la successione: **1 da 81936**, **2/A da 81496**, sostituzione del record numero 2 con **81545**, quindi **3 da 82308 ms**. Tutti hanno flags **15 / 0x0F**. Il gioco aggiorna lo stesso numero giro; non pubblica una coppia finale di record 2/A e 2/B.

Tra il restore e il nuovo completamento non è stato osservato un nuovo pacchetto History locale che riconfermi il vecchio tempo. La prima History successiva arriva a **2901295726 us** con il tempo B, e viene pubblicata nel frame normalizzato a **2901295939 us**, **213 us dopo**. Ricezione raw e pubblicazione non vengono confuse.

`history_confirmations=4` è un contatore cumulativo delle transizioni a Confirmed: giro 1, giro 2/A, giro 2/B e giro 3. [reconcile_history](../src/intelligence/analysis.rs) incrementa quel contatore quando una versione diventa Confirmed. Il rollback non lo decrementa; [subtract_lap](../src/intelligence/analysis/lifecycle.rs) corregge invece i conteggi dei completati eligible/rejected.

Il restore azzera `total_ms`, riporta la versione ripresa a Provisional, rimuove la prima conferma avvenuta dopo l'anchor, svuota History/latest stamp e imposta `history_after_us`. La nuova conferma B è quindi reale, non una duplicazione del vecchio match A. Nel finale risultano **3 completati, 2 eligible, 1 rejected**, `history_invalidations=0` e nessun record ufficiale senza corrispondenza analitica.

Le statistiche finali usano soltanto i due giri eligible: `pace.count=2`, **mean/median 82122 ms**, **MAD 186 ms**. Il tempo abbandonato 81496 e quello escluso 81545 non contribuiscono a pace o riferimenti. La sola conta cumulativa delle conferme non è una statistica dei giri trattenuti.

I contatori di ingestione e qualità continuano a descrivere tutte le osservazioni ricevute, comprese quelle del ramo poi abbandonato. Non sono campioni finali usati per pace, apprendimento o confronto prestazionale. Non vengono azzerati per nascondere la cronologia reale della cattura.

## 8. Provenienza dei campioni e ramo unico

La ricostruzione separata della selezione spaziale da almeno 5 m e del cutoff clock/frame coincide con i conteggi della release.

| Elemento | Risultato |
| --- | --- |
| Campioni prima del restore | **1951 = 953 giro 1 + 949 giro 2/A + 49 giro 3/A incompleto** |
| Anchor trattenuto del giro 2 | **5138,729980 m / 79891 ms / clock 317,025848 s / game frame 12693** |
| Copertura dell'anchor prima del target | **17,486572 ms**, entro il limite invariato di 250 ms |
| Prefisso del giro 2 conservato | **926 campioni**, timeline 12 |
| Campioni annullati | **72 = 23 del suffisso 2/A + 49 del giro 3/A** |
| Giro 2/B finale | **950 = 926 di prefisso + 24 nuovi**, timeline 12/13 |
| Giro 3 finale | **948 nuovi campioni**, tutti timeline 13 |
| Giro 4 incompleto | **22 campioni**, timeline 13 |

Le identità dei campioni annullati non intersecano il ramo finale. Distanza, timer e clock dei campioni trattenuti restano monotoni; tutti i campioni Lap hanno sorgente Udp. Il primo nuovo sample dopo restore porta il corrente giro 2 da 926 a 927 campioni, come osservato nello snapshot CLI.

La discontinuità precedente non viene cancellata: il giro 2 finale ha **73 campioni nello span 0** e **877 nello span 1**. Le porzioni descrittive terminano/riprendono a **419,172852 m / 5616 ms** e **424,485352 m / 5783 ms**. `Lap::at` vieta l'interpolazione attraverso span differenti. L'osservazione EA in arretramento non viene aggiunta come campione spaziale crescente e non esiste un ponte artificiale del tratto discontinuo.

Nessun raw o frame viene rimosso dalla registrazione. Il taglio riguarda soltanto la versione analitica attiva. Elenchi completi: [sample-provenance.json](../.cache/rie-v7-3-v6b-cross-finish-20261212-14436/sample-provenance.json); verifiche di monotonia/span/sorgente: [branch-validation.json](../.cache/rie-v7-3-v6b-cross-finish-20261212-14436/branch-validation.json).

## 9. Confronto fra i giri puliti 1 e 3

**PASS:** entrambi Confirmed, eligible e `confirmed_reference_eligible=true`; riferimento e riferimento confermato **sequenza 1**. Il confronto del giro 3 usa `reference_sequence=1`, **82308 − 81936 = +372 ms**. Il giro 2 escluso non ha comparison.

I **585 raw Car Setup** contengono un unico record auto distinto, sempre **BB 56%**. I giri puliti hanno setup completo e campi ComparisonConditions disponibili e identici:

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

Il carburante effettivo scende da circa **8,705 a 7,449 kg** nel giro 1 e da **6,205 a 4,951 kg** nel giro 3; età gomme **0** contro **1–2 giri**. Il contratto RIE non equipara queste variabili fisiche: setup compatibile non significa condizioni fisiche perfettamente uguali. Nessuna accuratezza del Driving Coach è certificata.

Il confronto contiene **1054 punti di trace**, da **5 a 5270 m**, e **51 microsettori**, da **100 a 5200 m**. Tutti i delta sono stati ricalcolati dai soli campioni dei giri 1/3: errore aritmetico massimo trace **7,28×10⁻¹² ms**, microsettori **0**. La provenienza è giro 1/timeline 12 e nuovo giro 3/timeline 13; nessun sample di 2/A o 3/A entra nel confronto.

La trace va da **−5,760671 a +721,078366 ms**; l'ultimo punto vale **373,611825 ms**. La somma dei microsettori è **304,965905 ms**. Queste coperture non comprendono tutto il giro e non devono uguagliare 372 ms. Non sono stati aggiunti estremi o extrapolati canali mancanti. Il ricalcolo Python usa soltanto una tolleranza aritmetica float; l'uguaglianza run/export/replay e dell'intero comparison raw rimane esatta.

## 10. Replay, integrità e journal recorder

| Controllo sulla cattura originale | Esito |
| --- | --- |
| Frame normalizzati / raw UDP registrati | **110578 / 122343** |
| Segmenti / byte dei soli segmenti | **3 / 573228449 B** |
| Byte segmento 0 / 1 / 2 | **268428067 / 268429005 / 36371377 B** |
| Gruppo completo con sidecar e report | **7 file / 574222147 B** |
| Header / footer verificati | **3 / 3**, stesso ID, indici e conteggi coerenti |
| Complete / integrity verified / dropped inputs | **true / true / 0** |
| Segmenti mancanti/incompleti, manifest mancante, tail troncata | **Nessuno** |
| Errori analisi / registrazione | **null / null** |
| Export | **Finalizzato**, ID e build corretti |
| Replay normalizzato | **Intera `analysis` identica a run ed export**, nessun campo escluso o tolleranza |

La CLI usata è la release già validata:
`.cache/rie-v7-3-20261210-6a1e/target/release/race-intelligence.exe`,
SHA-256 **`153ca90478435f9b85a669bc0d107641c7cd673a11639653ca275aa15a5c5a10`**.
`analyze`, `timeline`, `reparse-udp` e due inventari da processi CLI distinti hanno exit code 0. [commands.json](../.cache/rie-v7-3-v6b-cross-finish-20261212-14436/commands.json) conserva i comandi completi; i comandi dei sei snapshot sono nel registro dei prefissi.

### Journal e isolamento delle due catture dello stesso processo

Il journal del report contiene **40 eventi, 0 omessi**, compresa la cattura precedente dello stesso PID. Per il nuovo gruppo i comandi sono **5 Start Hotkey**, **6 Stop Ui**, **7 Export Ui**, tutti Manual. Non si attribuiscono al nuovo file i comandi 1–4 della cattura precedente `18f0960d7e91947c-3864`.

La richiesta Start da Saved mostra ancora l'ID selezionato precedente; il worker riparte senza un ID attivo e l'evento `Capture opened` assegna il nuovo `18f0985657f41a9c-3864`. Header, manifest, run, diagnostica ed export usano tutti questo nuovo ID. Non è contaminazione dei dati né una seconda identità nel file.

| Stop, Command ID 6 | Timestamp us |
| --- | ---: |
| Requested / enqueued StopRequested | **2986642302 / 2986642305** |
| Worker received / accepted | **2986655795 / 2986655797** |
| Draining / Finalizing | **2986655802 / 2986655819** |
| Verifying | **2986664306** |
| Completed, Saved · verified | **2989143469** |

Ingresso worker dopo **13493 us**; richiesta Stop fino a Saved verificato **2,501167 s**. La diagnostica conserva i primi 35 eventi identici, fino a Verifying; il report successivo contiene Saved ed Export. Nessun Start/Stop è interposto al Flashback. La finestra recorder è **2677645101–2986663864 us**, **309,018763 s**, con un unico Capture ID. Non serve recupero.

### Reparse raw: invarianti e differenze conservate

Tempi finali, validità, conferme, ammissioni, ordine dei rifiuti, numero dei completati, pace, target, taglio 72/1 e intero comparison coincidono. Il reparse riproduce anche l'arretramento EA precedente al restore. Non ci sono errori di parsing o marker registrati di perdita/context mancante.

L'intera analysis raw presenta **426 differenze**, conservate senza campi nascosti in [raw-analysis-differences.json](../.cache/rie-v7-3-v6b-cross-finish-20261212-14436/raw-analysis-differences.json). Includono generation locale **1 anziché 9**, timeline **0/1 anziché 12/13**, provenienza/capability, qualità, disponibilità e microtimestamp. Il restore raw è osservato a **2899063767 us**, 12 us prima del normalizzato; il rifiuto progress_reversed raw precede di 36 us quello pubblicato.

Il reparse conta **110579 osservazioni analitiche**, contro 110578 normalizzate; entrambi i contatori parser accepted valgono **110578**. L'osservazione aggiuntiva è il payload FLBK condiviso con il precedente evento BUTN, overall frame **12989**. Il ramo documentato di [TelemetryState::apply](../src/telemetry/state.rs) conserva quel nuovo target senza incrementare accepted/last_packet. Il reparse normalizza il ritorno true, mentre [SourceManager::snapshots](../src/telemetry/sources/mod.rs) conserva AnalysisStamp e pubblica con il successivo pacchetto accettato. Il timestamp originale del target resta conservato. Non è un input recorder perso.

Resta il limite diagnostico noto delle epoche start/end null nella CaptureIdentity CLI; run/report/frame conservano **0**. Non si dichiara identità integrale raw/normalizzato o ricostruzione del mapping Swofty da soli raw.

## 11. Protezione persistente e conservazione

**Protetta: sì.** Entrambi gli inventari da processi CLI nuovi rileggono `protected=true`, `protection_locked=false`, `complete=true`, `verified=true`, nessuna dipendenza irrisolta e `deletion_block="Protected dataset"`.

Il registro `exports/.f1rie-protection.json` è JSON valido schema 1, contiene l'ID esatto e non presenta duplicati. SHA-256: **`34511e620c2afc9d01189dec261bca3747100ea7402b59e79413c215ab60cfaf`**. La protezione persistente modificabile è distinta dal blocco immutabile locked: locked=false è corretto. Nessun Protect, Unprotect, cleanup o riavvio dell'app è stato eseguito dall'audit.

Le impronte iniziali comprendono **593 originali**, inclusi tutti i **300 file di exports**, sorgenti, impostazioni, documenti preesistenti e tre eseguibili release. I **129 input della release** coincidono con le impronte già validate. Controllo finale SHA-256/dimensioni/mtime/identità fisiche: [preservation-after.json](../.cache/rie-v7-3-v6b-cross-finish-20261212-14436/preservation-after.json).

Le sole modifiche documentali intenzionali sono questo nuovo report e la sezione corrente di `docs/PROJECT_STATUS.md`. Il testo da «Recorder e storage RIE v7.3» in poi resta identico byte per byte. Audit precedenti, snapshot dei gate e modifiche preesistenti sono preservati. Ogni output diagnostico è nella nuova `.cache/rie-v7-3-v6b-cross-finish-20261212-14436/`.

## 12. Bug e rischi residui

**Nessun nuovo bug P0–P3 confermato; nessun hotfix giustificato.** `progress_reversed` è provato dal raw ed è anteriore al target; Flashback è un secondo evento distinto. Non vengono proposte soglie meno rigorose per promuovere il giro.

È osservato un recupero metadata vicino al limite: `resume_context_pending` resta temporaneamente sui giri 2 e 3 dopo la ripresa. La prima osservazione completa arriva a **2904050949 us**, dopo **4,987170 s**, con i pacchetti Session **1** a 2904050925 e Participants **4** a 2904050939 us. Lo snapshot CLI successivo mostra il pending rimosso, i due rifiuti permanenti sul giro 2 conservati e il giro 3 senza rifiuti.

Il recupero precede il limite esistente di 5 s di soli **12830 us — 12,830 ms**. È un margine osservato ridotto, non un errore avvenuto in questa cattura. Non sono certificati ritardi maggiori o perdita del successivo pacchetto lento; il fallback conservativo rimane un requisito. Nessun timeout è stato allargato.

Ulteriori limiti: causa fisica del calo di progressione non osservata indipendentemente; revoca di riferimento eligible non provata; differenze raw/normalizzato documentate; fuel/età gomme differenti; copertura parziale degli estremi del confronto; durata breve e nessuna nuova misura FPS/frametime/latency o accuracy del coach.

## 13. Criteri chiusi, aperti e gate globale

**Chiusi nel campione:** Flashback con target nel giro precedente; revoca di un completamento già Confirmed; unica versione ricostruita; sostituzione della History 81496 con 81545; corretta distinzione tra quattro conferme cumulative e tre giri finali; mantenimento dell'invalidità analitica precedente al target; taglio del solo ramo abbandonato; confronto pulito, recorder continuo, Saved, replay integrale e protezione persistente.

Le certificazioni [V6-A](RIE_V7_3_V6A_FINAL_CERTIFICATION.md) e [V6-B intra-giro](RIE_V7_3_V6B_FLASHBACK_CERTIFICATION.md) restano valide nel proprio perimetro. [Validation Progress](RIE_V7_3_VALIDATION_PROGRESS.md) e [piano reale v7.3](RIE_V7_3_REAL_WORLD_TEST_PLAN.md) non vengono riscritti.

**Ancora aperti:** Flashback ripetuti sullo stesso giro/ramo; revoca di riferimento già eligible; invalidazione tardiva History di un riferimento ammesso senza Flashback; interruzioni controllate e riconnessione durante sospensione Automatic; altre modalità/piste/key/layout; online/traffico/privacy; endurance reale dello stint previsto; misure indipendenti di prestazione/latency e sufficienza complessiva delle condizioni/annotazioni per il coach. Restano anche i limiti storage/ambiente del vecchio audit, inclusi dialoghi GUI su dati sacrificabili, symlink fisico bloccato dal privilegio Windows 1314, power loss/hot unplug e filesystem diversi non certificati.

I criteri obbligatori 7–8 del [gate di stabilizzazione](RIE_STABILIZATION_GATE.json), lo [snapshot v7.3](RIE_V7_3_VALIDATION_GATE.json) e il [DATASET_GUIDE](DATASET_GUIDE.md) mantengono requisiti residui. **Validation Gate globale CLOSED. Fase 2 CLOSED, non autorizzata.** Il successo del Cross-Finish non li apre automaticamente.

Le evidenze e **53 controlli diagnostici superati** sono in [certification-evidence.json](../.cache/rie-v7-3-v6b-cross-finish-20261212-14436/certification-evidence.json). I prefissi derivati e il modello di campionamento interrogano gli stessi dati reali: non sono nuove osservazioni indipendenti di guida né prove sintetiche presentate come reali.

## 14. Un solo prossimo test reale prioritario

**V6-B: due Flashback nello stesso giro**, con due target annotati. È un caso ancora aperto: il precedente test aveva un evento per giro e questo aveva un solo evento oltre linea.

1. L'utente usi la stessa release e il percorso UDP/Swofty esistente, in Practice offline con Flashback consentito. Recorder Manual; stessa auto/pista/setup/assistenze e BB costante. Nessun Reset acquisition, nessun cambio porte o mapping. Avviare la cattura prima del primo giro pulito e attendere la relativa History.
2. Nel giro successivo effettuare **due Flashback in momenti distinti dello stesso numero giro**, con target sempre nello stesso giro e lontano dalla linea/box. Riprendere e guidare fra i due eventi. Annotare/video numero giro, posizione/clock prima di ciascuno, target effettivo e ripresa, più validità ufficiale.
3. Completare il giro interessato, quindi un nuovo giro pulito e il passaggio necessario alla conferma History. Stop & Save, attendere Saved verificato, Export e Protect del nuovo ID. Conservare tutti i segmenti, sidecar, report e note originali.

La successiva verifica cercherà due eventi/rollback sullo stesso giro, un solo giro interessato trattenuto ed escluso, nessun suffisso duplicato e riferimenti puliti prima/dopo. Non ripetere il Cross-Finish per ridimostrare la sola revoca del completamento già certificata; la revoca di un riferimento eligible resta un diverso caso non chiuso.

Nessuna modifica Rust/UI, nuova build, hotfix, impostazione, registro Protected, dataset, cancellazione, migrazione, avvio/arresto di RIE/F1/Swofty/gateway, Reset acquisition, commit/push, v7.4 o Fase 2. I precedenti check di compilazione/test/benchmark non sono stati rieseguiti: questo audit usa la release già validata e aggiorna soltanto documentazione.
