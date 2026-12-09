# Confronto formale Live vs Replay — RIE v5

Copia versionata del report originale, senza modifiche agli esiti o alle differenze. Gli artefatti di supporto citati per nome sono conservati localmente in `.cache/rie-live-replay-1796807453276-20261209-a178482f/`, esclusa da Git. SHA-256 del report originale: `21121a367d916b8fb364d39141c494b4c860ea08e88299bdb209b873acce0523`. Registrazioni, segmenti, snapshot e binari rimangono nella cartella locale.

**Esito Live vs Replay normalizzato: PASS.** Data: 9 dicembre 2026, fuso Europe/Rome.

L’intero oggetto `$.analysis` del report Live originale coincide con quello ricalcolato dai frame normalizzati: **58.434 nodi, 0 differenze**, senza tolleranze numeriche. Il controllo preliminare della cattura e del manifest è PASS. Un secondo confronto indipendente con .NET conferma l’identità. Il ricalcolo raw UDP è stato eseguito separatamente: non è identico al Live e presenta **241 differenze**, tutte elencate nell’appendice dedicata.

## 1. Registrazione, riferimento e preservazione

- Registrazione originale: `C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-pause-flashback-20261208\build\release\exports\sessione-1796807453276-20364-0.f1rie`.
- Manifest originale: `C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-pause-flashback-20261208\build\release\exports\sessione-1796807453276-20364-0.f1rie.manifest.json`.
- Riferimento Live originale: `C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-pause-flashback-20261208\build\release\exports\sessione-1796807453276-20364-0.f1rie.run.json`.
- Diagnostica originale: `C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-pause-flashback-20261208\build\release\exports\sessione-1796807453276-20364-0.f1rie.diagnostics.json`.
- Algoritmo Live e Replay: `rie-deterministic-5`; schema manifest: `2`; recording ID: `18ef8adbde641c78-4f8c`.
- Elaborazioni effettuate su copie byte per byte, con nomi relativi dei segmenti conservati nella nuova cartella `snapshot/`. Nessun file esistente è stato sovrascritto; nessuna modifica al codice dell’applicazione.
- Controllo finale: **9 file originali invariati** per SHA-256, dimensione e ultima modifica UTC; copie ancora corrispondenti. Totale protetto, inclusi i sidecar: 1477701301.0 byte.
- **131 file di sorgenti, test, script, esempi e documentazione invariati**; stato Git invariato, comprese le modifiche già presenti prima dell’audit. Eseguibili originali e copie congelate invariati.
- Verifica di preservazione conclusa alle `2026-12-09T10:27:38.8432148Z`.

Evidenze: `originals-before.json`, `originals-after.json`, `preservation-summary.json`, `workspace-before.json`, `workspace-after.json`.

## 2. Integrità preliminare della cattura e del manifest — PASS

Verificata prima del lancio dei due ricalcoli tramite scansione indipendente dei file binari: magic e struttura dei record, checksum FNV-1a32 di ogni record, ordine temporale, header e footer, identità della registrazione e indici dei segmenti, limiti dimensionali, dimensioni e FNV-1a64 dichiarati nel manifest. Verificati inoltre SHA-256 delle copie, assenza di segmenti non dichiarati, conteggi dei footer e totali aggregati del manifest.

**6 segmenti; 1474963292 byte; 306.883 frame normalizzati; 340.101 datagrammi UDP.** Controllati 646996 checksum di record, inclusi header e footer. Tutti i footer e il manifest dichiarano `complete: true`, `dropped_inputs: 0`, `error: null`. Nessuna coda troncata, nessun segmento mancante o non finalizzato.

Nella tabella, “root” indica il file `.f1rie` e “part” il suffisso `.partNNNNNN.f1rie`.

| Indice | File | Byte | Frame | UDP | start_us → end_us | FNV-1a64 | Footer |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | root | 268429927 | 58180 | 64549 | 0 → 272247071 | `559ee6a26d8aaf47` | completo; 0 perdite; nessun errore |
| 1 | part000001 | 268431350 | 56590 | 62696 | 272247074 → 431764556 | `4a710778c871320e` | completo; 0 perdite; nessun errore |
| 2 | part000002 | 268430919 | 55901 | 61941 | 431764590 → 663391743 | `7d217b69430d50a1` | completo; 0 perdite; nessun errore |
| 3 | part000003 | 268431347 | 55192 | 61153 | 663391746 → 823626158 | `3592aad825f26a18` | completo; 0 perdite; nessun errore |
| 4 | part000004 | 268430773 | 54392 | 60265 | 823626214 → 1033335977 | `7bfd34caed82ecc1` | completo; 0 perdite; nessun errore |
| 5 | part000005 | 132808976 | 26628 | 29497 | 1033335979 → 1103866002 | `d899243a39e15565` | completo; 0 perdite; nessun errore |

La lettura Replay conferma gli stessi 306.883 frame e 340.101 record UDP attraversati; `missing_segments: []`, `unfinished_segments: []`, `truncated_tail: false`, `missing_manifest: false`, `capture_complete: true`. Le impronte SHA-256 complete dei sei segmenti sono in `integrity.json`.

Nota diagnostica già presente negli originali: `diagnostics.json: $.acquisition.network.received = 340100`, mentre `diagnostics.json: $.capture.datagrams = 340101`. La scansione fisica, i footer, il manifest e il lettore Replay concordano su 340.101 datagrammi. Questa differenza di un’unità nel contatore di acquisizione è segnalata separatamente; la sua causa non è determinata da questo audit e non è stata corretta.

La verifica dimostra che i file presenti sono finalizzati correttamente. I soli file non stabiliscono quale azione dell’utente abbia causato lo stop.

## 3. Eseguibili, configurazione e comandi eseguiti

Usata la CLI v5 già disponibile dalla build della stessa coppia di eseguibili. L’impronta dell’applicazione `90cb327af292c3a5` coincide con `$.executable_fnv1a64` del manifest. Gli eseguibili sono stati copiati nella nuova cartella `bin/` prima dei ricalcoli.

| Eseguibile | SHA-256 |
| --- | --- |
| race-intelligence.exe | `39A0EFDFCADCEA9400E43742B54CF82D1B99BF876BDAD1BDD4D06FA8C90607F5` |
| f1-halo-telemetry.exe | `D9B4BA9BB109FEFF5E4F8938861CF3B89B3B8B03AC449611B1E4187073BAF1E0` |

Per `analyze` è stata creata `calibration-live.json`, con `config` identica a `$.analysis.config` del Live e a `$.analysis_config` del manifest, senza tuning. Anche il ricalcolo raw usa in questo caso la stessa configurazione, verificata a posteriori.

Comando normalizzato effettivamente eseguito, con il manifest che elenca tutti e sei i segmenti:

```powershell
& 'C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-live-replay-1796807453276-20261209-a178482f\bin\race-intelligence.exe' 'analyze' 'C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-live-replay-1796807453276-20261209-a178482f\snapshot\sessione-1796807453276-20364-0.f1rie.manifest.json' 'C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-live-replay-1796807453276-20261209-a178482f\replay.normalized.json' 'C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-live-replay-1796807453276-20261209-a178482f\calibration-live.json'
```

Avvio UTC: `2026-12-09T10:23:24.589186+00:00`; exit code: `0`; durata: 8.728 s; stderr vuoto. Output: `306883 frames analyzed. Capture complete: true.`

Provenienza e stdout completi: `command-normalized.json`, `executables.json`. Nuova destinazione: `replay.normalized.json`.

## 4. Confronto dell’intero oggetto analysis — PASS

Confronto ricorsivo di tutti i campi a partire da `$.analysis`, senza esclusioni: schema, versione, configurazione, diagnostica, contesti, giri, ragioni ed eventi di rifiuto, pause, flashback, tempi, confronti, riferimenti, geometria, segmenti descrittivi, pace, qualità dei canali e limitazioni. Anche i campi non elencati esplicitamente sono inclusi.

Oggetti confrontati per insieme di chiavi; array confrontati per lunghezza, ordine e contenuto. Distinti valori mancanti, `null` e tipi JSON. Numeri letti come `Decimal`, senza arrotondamenti o tolleranze; rappresentazioni numericamente equivalenti come `1` e `1.0` sono equivalenti. Chiavi duplicate e valori numerici non JSON sono rifiutati. I wrapper esterni a `analysis` sono verificati per integrità e provenienza e non fanno parte dell’oggetto richiesto.

**58.434 nodi per ciascun oggetto; 0 differenze.** Il confronto indipendente con `System.Text.Json.Nodes.JsonNode.DeepEquals`, eseguito direttamente sul report Live originale e sul nuovo Replay, restituisce `true`.

SHA-256 della serializzazione canonica implementata in `compare.py`, con chiavi ordinate e numeri normalizzati senza perdita di precisione, uguale per entrambi:

`83b47688d3cba1cf735d8947043229119f5136c526f8a51caec320a25591585c`

Percorsi JSON divergenti nel confronto deterministico: **nessuno**. `analysis-differences.json` contiene `[]`. Ulteriori evidenze: `comparison.json`, `independent-comparison.json`, `category-checks.json`.

## 5. Verifiche separate dei risultati RIE

Sono presenti due contesti: `$.analysis.sessions[0]` è il contesto iniziale UDP senza UID di sessione valido né giri; `$.analysis.sessions[1]` contiene gli otto giri. Il secondo ha UID `8597000188167635369`, sorgente `Udp`, formato `2026`, game year `25`, track ID `42`, lunghezza `5411 m`, session type `18`, formula `13`. Non vengono equiparati i due contesti a due sessioni di guida complete.

| Verifica | Live | Replay normalizzato | Esito |
| --- | --- | --- | --- |
| Giri ammessi | 7 | 7 | PASS |
| Giri rifiutati | 1 | 1 | PASS |
| Pause | 9 | 9 | PASS |
| Riprese verificate | 9 | 9 | PASS |
| Flashback sui giri | 1 | 1 | PASS |
| Eventi flashback | 1 | 1 | PASS |
| Rollback supportati | 1 | 1 | PASS |
| Rollback irrisolti | 0 | 0 | PASS |
| Conferme dalla cronologia | 7 | 7 | PASS |
| Frame invalidi | 0 | 0 | PASS |
| Discontinuità | 0 | 0 | PASS |

### Giri accettati/rifiutati e tempi

Tutte le righe sotto coincidono tra Live e Replay. I sette ammessi sono `Confirmed`, `Coherent` e ammessi come riferimenti prestazionali. I tempi sono quelli di `total_ms`, verificati senza tolleranze insieme a conferme della cronologia, confini `start_us`/`end_us` e oggetti `comparison` completi. I confini di ricezione includono pause e rewind e non vengono usati come sostituti del tempo sul giro.

| Giro/sequence | Percorso | total_ms | Tempo | Esito | Pause verificate | Flashback | Delta sul rif. |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `$.analysis.sessions[1].laps[0]` | 94094 | 1:34.094 | ammesso | 1 | 0 | 1088 ms |
| 2 | `$.analysis.sessions[1].laps[1]` | 94416 | 1:34.416 | ammesso | 0 | 0 | 1410 ms |
| 3 | `$.analysis.sessions[1].laps[2]` | 93374 | 1:33.374 | ammesso | 1 | 0 | 368 ms |
| 4 | `$.analysis.sessions[1].laps[3]` | 94108 | 1:34.108 | ammesso | 1 | 0 | 1102 ms |
| 5 | `$.analysis.sessions[1].laps[4]` | 93006 | 1:33.006 | ammesso | 3 | 0 | — |
| 6 | `$.analysis.sessions[1].laps[5]` | 94886 | 1:34.886 | ammesso | 1 | 0 | 1880 ms |
| 7 | `$.analysis.sessions[1].laps[6]` | 93649 | 1:33.649 | rifiutato | 1 | 1 | — |
| 8 | `$.analysis.sessions[1].laps[7]` | 93191 | 1:33.191 | ammesso | 1 | 0 | 185 ms |

Il giro 7 è `Invalidated`, con integrità telemetrica `Coherent`, `performance_reference_eligible: false`, `descriptive_analysis_eligible: true` e `comparison: null`. Le cause di rifiuto coincidono anche nell’ordine, con tutti gli eventi e timestamp associati:

- `$.analysis.sessions[1].laps[6].rejection_reasons[0] = "flashback"`.
- `$.analysis.sessions[1].laps[6].rejection_reasons[1] = "invalid_lap"`.
- `$.analysis.sessions[1].laps[6].rejection_reasons[2] = "unknown_flags"`.
- `$.analysis.sessions[1].laps[6].rejection_reasons[3] = "unknown_track_identity"`.
- `$.analysis.sessions[1].laps[6].rejection_reasons[4] = "unknown_session_type"`.
- `$.analysis.sessions[1].laps[6].rejection_reasons[5] = "missing_comparison_metadata"`.

### Pause

Tutte e nove le pause hanno evidenza `FrozenGameClock` e `continuity_verified: true`. Ogni oggetto pausa completo, inclusi i timestamp, coincide nel confronto normalizzato. Le durate sotto sono differenze dei timestamp di ricezione in microsecondi, espresse in secondi.

| Percorso | start_us | end_us | Durata s | Continuità verificata |
| --- | --- | --- | --- | --- |
| `$.analysis.sessions[1].laps[0].pauses[0]` | 142492696 | 152192946 | 9.700250 | true |
| `$.analysis.sessions[1].laps[2].pauses[0]` | 359099995 | 369060920 | 9.960925 | true |
| `$.analysis.sessions[1].laps[3].pauses[0]` | 474801680 | 550712596 | 75.910916 | true |
| `$.analysis.sessions[1].laps[4].pauses[0]` | 645982749 | 654025064 | 8.042315 | true |
| `$.analysis.sessions[1].laps[4].pauses[1]` | 666263095 | 673774683 | 7.511588 | true |
| `$.analysis.sessions[1].laps[4].pauses[2]` | 732213042 | 739074336 | 6.861294 | true |
| `$.analysis.sessions[1].laps[5].pauses[0]` | 838860793 | 841890100 | 3.029307 | true |
| `$.analysis.sessions[1].laps[6].pauses[0]` | 846658800 | 862916138 | 16.257338 | true |
| `$.analysis.sessions[1].laps[7].pauses[0]` | 971363535 | 1009246378 | 37.882843 | true |

Durata aggregata degli intervalli di pausa: **175.156776 s**, identica nel Replay.

### Flashback

Percorso: `$.analysis.sessions[1].flashbacks[0]`. Tutto l’oggetto coincide:

```json
{
  "detected_us": 890079562.0,
  "resumed_us": 890096524.0,
  "timeline": 1.0,
  "first_overall_frame": 38222.0,
  "target": {
    "frame": 37792.0,
    "game_time_s": 628.3359985351562
  },
  "restored_lap": 7.0,
  "rollback_supported": true,
  "discarded_samples": 103.0,
  "discarded_completed_laps": 0,
  "limitation": null
}
```

Il rollback risulta supportato, senza limitazioni irrisolte, con 103 campioni analitici scartati e nessun giro completato scartato. Il giro ripristinato è il 7, che resta rifiutato come riferimento prestazionale. La registrazione e i datagrammi originali sono rimasti intatti.

### Riferimenti, confronti e pace

`$.analysis.sessions[0].reference_sequence = null`; `$.analysis.sessions[1].reference_sequence = 5`. Il riferimento è il giro 5, **93006 ms (1:33.006)**, ammesso, confermato, coerente e privo di flashback. Il controllo di coerenza verifica che sia il più veloce tra i giri ammessi e che ogni `comparison.total_delta_ms` corrisponda esattamente alla differenza tra i tempi sul giro. Il giro 7 non è usato come riferimento e non ha un confronto prestazionale.

L’intero oggetto `$.analysis.sessions[1].pace`, così come microsettori, geometria e confronti, coincide:

```json
{
  "count": 7.0,
  "mean_ms": 93867.85714285714,
  "median_ms": 94094.0,
  "mad_ms": 720.0,
  "sample_stddev_ms": 694.1076834256168
}
```

Risultati dei controlli di coerenza e riferimenti: `domain-checks.json`. Tutte le sei verifiche separate (`counts`, `laps`, `pauses`, `flashbacks`, `times`, `references`) sono PASS; i dati confrontati sono in `category-checks.json`.

## 6. Ricalcolo separato reparse-udp

Comando effettivamente eseguito sugli stessi sei segmenti, in una seconda nuova destinazione:

```powershell
& 'C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-live-replay-1796807453276-20261209-a178482f\bin\race-intelligence.exe' 'reparse-udp' 'C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-live-replay-1796807453276-20261209-a178482f\snapshot\sessione-1796807453276-20364-0.f1rie.manifest.json' 'C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-live-replay-1796807453276-20261209-a178482f\recalculation.raw.json'
```

Avvio UTC: `2026-12-09T10:23:34.436546+00:00`; exit code: `0`; durata: 11.117 s; stderr vuoto.

Modalità `raw_udp_parser_state_adapter`, RIE v5, configurazione identica al Live. **340.101 datagrammi elaborati, 0 pacchetti rifiutati dal parser, cattura completa.** Zero input recuperati, zero marker di perdita e un marker di contesto registrato conservato.

**Identità dell’intero oggetto analysis raw vs Live: FAIL (241 differenze).** Il ricalcolo conserva 7 ammessi, 1 rifiutato, gli stessi tempi `total_ms`, motivazioni, stati di validità, conteggi e verifiche delle pause, target ed esito del flashback e riferimenti. Anche i confronti prestazionali e gli oggetti pace coincidono. Il riepilogo dei giri in `raw-laps.json` coincide con `live-laps.json`.

Le differenze sono così distribuite:

| Gruppo | Differenze |
| --- | --- |
| diagnostica | 2 |
| qualità dei canali | 204 |
| timestamp di ricezione | 35 |

I due contatori divergenti sono `$.analysis.diagnostics.frames` (306883 Live → 306882 raw) e `$.analysis.diagnostics.duplicate_input_observations` (258142 → 258141). Gli altri scostamenti riguardano età/skew/conteggi dei canali e timestamp di ricezione di sessioni, giri, pause ed eventi.

Il percorso raw ricostruisce parser, stato e normalizzazione usando i timestamp dei datagrammi e pubblica un frame quando `TelemetryState::apply` produce un aggiornamento. Il report raw dichiara che questa modalità non riproduce la cadenza originale di pubblicazione, gli eventi del ricevitore del sistema operativo, gli indirizzi peer o i mapping Swofty. Questo rende gli scostamenti osservati coerenti con i limiti dichiarati, ma non dimostra da solo la causa precisa della differenza di un frame. Non è assunta una perdita di dati per deduzione.

Questa elaborazione non è una replica identica dei frame registrati e viene mantenuta separata dal verdetto deterministico Live vs Replay normalizzato. La parità normalizzata da sola non certifica eventuali modifiche del parser. Non sono stati modificati parser, recorder o RIE per ottenere l’esito.

Evidenze: `command-raw.json`, `recalculation.raw.json`, `raw-summary.json`, `raw-vs-live-differences.json`.

## 7. Verdetto finale

**Live vs Replay normalizzato: PASS.** Integrità preliminare PASS, tutti i sei segmenti letti, RIE v5 e configurazione corrispondenti al Live, intero `analysis` identico senza tolleranze, verifiche separate di giri, pause, flashback, tempi e riferimenti PASS, originali e codice preservati.

**Raw UDP: elaborazione completata; identità completa con il Live FAIL**, con 241 differenze esplicitate sotto. L’esito raw non viene presentato come parità deterministica.

Questo risultato riguarda questa registrazione reale e gli eseguibili identificati nel report. Non è una dichiarazione di validazione generale di tutte le sessioni o delle prestazioni dell’overlay. Non sono state eseguite build o modifiche al codice durante questo audit.

## Appendice A — tutte le differenze raw UDP vs Live

Indici degli array a base zero; valori senza arrotondamenti. Il campo `replay` nel JSON delle differenze indica qui il risultato di `reparse-udp`. Il confronto normalizzato non ha righe divergenti. Il file JSON associato contiene anche il JSON Pointer RFC 6901 per ogni percorso.

| N. | Percorso JSON esatto | Live | Raw UDP |
| --- | --- | --- | --- |
| 1 | `$.analysis.diagnostics.duplicate_input_observations` | `258142` | `258141` |
| 2 | `$.analysis.diagnostics.frames` | `306883` | `306882` |
| 3 | `$.analysis.quality.channels[0].counts.age_max_us` | `182048` | `182028` |
| 4 | `$.analysis.quality.channels[0].counts.age_total_us` | `262740850` | `260141788` |
| 5 | `$.analysis.quality.channels[0].counts.aligned_observations` | `306829` | `306828` |
| 6 | `$.analysis.quality.channels[0].counts.available` | `306829` | `306828` |
| 7 | `$.analysis.quality.channels[0].counts.duplicate_observations` | `258173` | `258172` |
| 8 | `$.analysis.quality.channels[0].counts.game_clock_skew_samples` | `306829` | `306828` |
| 9 | `$.analysis.quality.channels[0].counts.observations` | `306883` | `306882` |
| 10 | `$.analysis.quality.channels[0].counts.source_observations[0]` | `306829` | `306828` |
| 11 | `$.analysis.quality.channels[1].counts.age_max_us` | `181895` | `181875` |
| 12 | `$.analysis.quality.channels[1].counts.age_total_us` | `2665293844` | `2662666633` |
| 13 | `$.analysis.quality.channels[1].counts.available` | `306799` | `306798` |
| 14 | `$.analysis.quality.channels[1].counts.different_frame` | `145936` | `145935` |
| 15 | `$.analysis.quality.channels[1].counts.duplicate_observations` | `258142` | `258141` |
| 16 | `$.analysis.quality.channels[1].counts.game_clock_skew_samples` | `306796` | `306795` |
| 17 | `$.analysis.quality.channels[1].counts.game_clock_skew_total_us` | `2433043114` | `2433020475` |
| 18 | `$.analysis.quality.channels[1].counts.observations` | `306883` | `306882` |
| 19 | `$.analysis.quality.channels[1].counts.receive_skew_total_us` | `2433987747` | `2433959284` |
| 20 | `$.analysis.quality.channels[1].counts.source_observations[0]` | `306799` | `306798` |
| 21 | `$.analysis.quality.channels[2].counts.age_max_us` | `182025` | `182005` |
| 22 | `$.analysis.quality.channels[2].counts.age_total_us` | `1057151450` | `1054524125` |
| 23 | `$.analysis.quality.channels[2].counts.available` | `306818` | `306817` |
| 24 | `$.analysis.quality.channels[2].counts.different_frame` | `48646` | `48645` |
| 25 | `$.analysis.quality.channels[2].counts.duplicate_observations` | `258162` | `258161` |
| 26 | `$.analysis.quality.channels[2].counts.game_clock_skew_samples` | `306818` | `306817` |
| 27 | `$.analysis.quality.channels[2].counts.game_clock_skew_total_us` | `811029464` | `811006825` |
| 28 | `$.analysis.quality.channels[2].counts.observations` | `306883` | `306882` |
| 29 | `$.analysis.quality.channels[2].counts.receive_skew_total_us` | `822069345` | `822040831` |
| 30 | `$.analysis.quality.channels[2].counts.source_observations[0]` | `306818` | `306817` |
| 31 | `$.analysis.quality.channels[3].counts.age_max_us` | `181895` | `181875` |
| 32 | `$.analysis.quality.channels[3].counts.age_total_us` | `2665293844` | `2662666633` |
| 33 | `$.analysis.quality.channels[3].counts.available` | `306799` | `306798` |
| 34 | `$.analysis.quality.channels[3].counts.different_frame` | `145936` | `145935` |
| 35 | `$.analysis.quality.channels[3].counts.duplicate_observations` | `258142` | `258141` |
| 36 | `$.analysis.quality.channels[3].counts.game_clock_skew_samples` | `306796` | `306795` |
| 37 | `$.analysis.quality.channels[3].counts.game_clock_skew_total_us` | `2433043114` | `2433020475` |
| 38 | `$.analysis.quality.channels[3].counts.observations` | `306883` | `306882` |
| 39 | `$.analysis.quality.channels[3].counts.receive_skew_total_us` | `2433987747` | `2433959284` |
| 40 | `$.analysis.quality.channels[3].counts.source_observations[0]` | `306799` | `306798` |
| 41 | `$.analysis.quality.channels[4].counts.age_max_us` | `182025` | `182005` |
| 42 | `$.analysis.quality.channels[4].counts.age_total_us` | `1057151450` | `1054524125` |
| 43 | `$.analysis.quality.channels[4].counts.available` | `306818` | `306817` |
| 44 | `$.analysis.quality.channels[4].counts.different_frame` | `48646` | `48645` |
| 45 | `$.analysis.quality.channels[4].counts.duplicate_observations` | `258162` | `258161` |
| 46 | `$.analysis.quality.channels[4].counts.game_clock_skew_samples` | `306818` | `306817` |
| 47 | `$.analysis.quality.channels[4].counts.game_clock_skew_total_us` | `811029464` | `811006825` |
| 48 | `$.analysis.quality.channels[4].counts.observations` | `306883` | `306882` |
| 49 | `$.analysis.quality.channels[4].counts.receive_skew_total_us` | `822069345` | `822040831` |
| 50 | `$.analysis.quality.channels[4].counts.source_observations[0]` | `306818` | `306817` |
| 51 | `$.analysis.quality.channels[5].counts.age_max_us` | `182007` | `181987` |
| 52 | `$.analysis.quality.channels[5].counts.age_total_us` | `1861121688` | `1858494425` |
| 53 | `$.analysis.quality.channels[5].counts.available` | `306807` | `306806` |
| 54 | `$.analysis.quality.channels[5].counts.different_frame` | `97291` | `97290` |
| 55 | `$.analysis.quality.channels[5].counts.duplicate_observations` | `258151` | `258150` |
| 56 | `$.analysis.quality.channels[5].counts.game_clock_skew_samples` | `306807` | `306806` |
| 57 | `$.analysis.quality.channels[5].counts.game_clock_skew_total_us` | `1622036289` | `1622013650` |
| 58 | `$.analysis.quality.channels[5].counts.observations` | `306883` | `306882` |
| 59 | `$.analysis.quality.channels[5].counts.receive_skew_total_us` | `1630200025` | `1630171531` |
| 60 | `$.analysis.quality.channels[5].counts.source_observations[0]` | `306807` | `306806` |
| 61 | `$.analysis.quality.channels[6].counts.age_max_us` | `181895` | `181875` |
| 62 | `$.analysis.quality.channels[6].counts.age_total_us` | `2665293844` | `2662666633` |
| 63 | `$.analysis.quality.channels[6].counts.available` | `306799` | `306798` |
| 64 | `$.analysis.quality.channels[6].counts.different_frame` | `145936` | `145935` |
| 65 | `$.analysis.quality.channels[6].counts.duplicate_observations` | `258142` | `258141` |
| 66 | `$.analysis.quality.channels[6].counts.game_clock_skew_samples` | `306796` | `306795` |
| 67 | `$.analysis.quality.channels[6].counts.game_clock_skew_total_us` | `2433043114` | `2433020475` |
| 68 | `$.analysis.quality.channels[6].counts.observations` | `306883` | `306882` |
| 69 | `$.analysis.quality.channels[6].counts.receive_skew_total_us` | `2433987747` | `2433959284` |
| 70 | `$.analysis.quality.channels[6].counts.source_observations[0]` | `306799` | `306798` |
| 71 | `$.analysis.quality.channels[7].counts.age_max_us` | `181881` | `181861` |
| 72 | `$.analysis.quality.channels[7].counts.age_total_us` | `3469399249` | `3466772093` |
| 73 | `$.analysis.quality.channels[7].counts.available` | `306787` | `306786` |
| 74 | `$.analysis.quality.channels[7].counts.duplicate_observations` | `258130` | `258129` |
| 75 | `$.analysis.quality.channels[7].counts.observations` | `306883` | `306882` |
| 76 | `$.analysis.quality.channels[7].counts.source_observations[0]` | `306787` | `306786` |
| 77 | `$.analysis.quality.channels[8].counts.age_max_us` | `233579` | `233558` |
| 78 | `$.analysis.quality.channels[8].counts.age_total_us` | `12706165822` | `12703538317` |
| 79 | `$.analysis.quality.channels[8].counts.available` | `306816` | `306815` |
| 80 | `$.analysis.quality.channels[8].counts.duplicate_observations` | `298702` | `298701` |
| 81 | `$.analysis.quality.channels[8].counts.observations` | `306883` | `306882` |
| 82 | `$.analysis.quality.channels[8].counts.source_observations[0]` | `306816` | `306815` |
| 83 | `$.analysis.quality.channels[9].counts.age_max_us` | `181881` | `181861` |
| 84 | `$.analysis.quality.channels[9].counts.age_total_us` | `3469399249` | `3466772093` |
| 85 | `$.analysis.quality.channels[9].counts.available` | `306787` | `306786` |
| 86 | `$.analysis.quality.channels[9].counts.duplicate_observations` | `258130` | `258129` |
| 87 | `$.analysis.quality.channels[9].counts.observations` | `306883` | `306882` |
| 88 | `$.analysis.quality.channels[9].counts.source_observations[0]` | `306787` | `306786` |
| 89 | `$.analysis.quality.channels[10].counts.age_max_us` | `597584` | `597564` |
| 90 | `$.analysis.quality.channels[10].counts.age_total_us` | `73811594356` | `73808659633` |
| 91 | `$.analysis.quality.channels[10].counts.available` | `306678` | `306677` |
| 92 | `$.analysis.quality.channels[10].counts.duplicate_observations` | `305052` | `305051` |
| 93 | `$.analysis.quality.channels[10].counts.observations` | `306883` | `306882` |
| 94 | `$.analysis.quality.channels[10].counts.source_observations[0]` | `306678` | `306677` |
| 95 | `$.analysis.quality.channels[11].counts.age_max_us` | `597611` | `597591` |
| 96 | `$.analysis.quality.channels[11].counts.age_total_us` | `72946529969` | `72943594659` |
| 97 | `$.analysis.quality.channels[11].counts.available` | `306701` | `306700` |
| 98 | `$.analysis.quality.channels[11].counts.duplicate_observations` | `305075` | `305074` |
| 99 | `$.analysis.quality.channels[11].counts.observations` | `306883` | `306882` |
| 100 | `$.analysis.quality.channels[11].counts.source_observations[0]` | `306701` | `306700` |
| 101 | `$.analysis.quality.channels[12].counts.age_max_us` | `3817113` | `3817089` |
| 102 | `$.analysis.quality.channels[12].counts.age_total_us` | `119508230004` | `119505650582` |
| 103 | `$.analysis.quality.channels[12].counts.observations` | `306883` | `306882` |
| 104 | `$.analysis.quality.channels[12].counts.unavailable` | `2213` | `2212` |
| 105 | `$.analysis.sessions[0].observed_end_us` | `23766901` | `23766886` |
| 106 | `$.analysis.sessions[1].flashbacks[0].detected_us` | `890079562` | `890079554` |
| 107 | `$.analysis.sessions[1].flashbacks[0].resumed_us` | `890096524` | `890096494` |
| 108 | `$.analysis.sessions[1].laps[0].end_us` | `263383917` | `263383879` |
| 109 | `$.analysis.sessions[1].laps[0].pauses[0].end_us` | `152192946` | `152192934` |
| 110 | `$.analysis.sessions[1].laps[0].start_us` | `141221700` | `141221684` |
| 111 | `$.analysis.sessions[1].laps[1].end_us` | `357799384` | `357799362` |
| 112 | `$.analysis.sessions[1].laps[1].start_us` | `263383917` | `263383879` |
| 113 | `$.analysis.sessions[1].laps[2].end_us` | `461135363` | `461135294` |
| 114 | `$.analysis.sessions[1].laps[2].pauses[0].end_us` | `369060920` | `369060901` |
| 115 | `$.analysis.sessions[1].laps[2].start_us` | `357799384` | `357799362` |
| 116 | `$.analysis.sessions[1].laps[3].end_us` | `631135856` | `631135809` |
| 117 | `$.analysis.sessions[1].laps[3].pauses[0].end_us` | `550712596` | `550712556` |
| 118 | `$.analysis.sessions[1].laps[3].start_us` | `461135363` | `461135294` |
| 119 | `$.analysis.sessions[1].laps[4].end_us` | `746509303` | `746509244` |
| 120 | `$.analysis.sessions[1].laps[4].pauses[0].end_us` | `654025064` | `654025038` |
| 121 | `$.analysis.sessions[1].laps[4].pauses[1].end_us` | `673774683` | `673774661` |
| 122 | `$.analysis.sessions[1].laps[4].pauses[2].end_us` | `739074336` | `739074308` |
| 123 | `$.analysis.sessions[1].laps[4].start_us` | `631135856` | `631135809` |
| 124 | `$.analysis.sessions[1].laps[5].end_us` | `844396800` | `844396772` |
| 125 | `$.analysis.sessions[1].laps[5].pauses[0].end_us` | `841890100` | `841890079` |
| 126 | `$.analysis.sessions[1].laps[5].start_us` | `746509303` | `746509244` |
| 127 | `$.analysis.sessions[1].laps[6].end_us` | `970350904` | `970350845` |
| 128 | `$.analysis.sessions[1].laps[6].pauses[0].end_us` | `862916138` | `862916118` |
| 129 | `$.analysis.sessions[1].laps[6].rejection_events[0].detected_us` | `890096524` | `890096494` |
| 130 | `$.analysis.sessions[1].laps[6].rejection_events[1].detected_us` | `890096524` | `890096494` |
| 131 | `$.analysis.sessions[1].laps[6].rejection_events[2].detected_us` | `890096524` | `890096494` |
| 132 | `$.analysis.sessions[1].laps[6].rejection_events[3].detected_us` | `890096524` | `890096494` |
| 133 | `$.analysis.sessions[1].laps[6].rejection_events[4].detected_us` | `890096524` | `890096494` |
| 134 | `$.analysis.sessions[1].laps[6].rejection_events[5].detected_us` | `890096524` | `890096494` |
| 135 | `$.analysis.sessions[1].laps[6].start_us` | `844396800` | `844396772` |
| 136 | `$.analysis.sessions[1].laps[7].end_us` | `1101397548` | `1101397521` |
| 137 | `$.analysis.sessions[1].laps[7].pauses[0].end_us` | `1009246378` | `1009246353` |
| 138 | `$.analysis.sessions[1].laps[7].start_us` | `970350904` | `970350845` |
| 139 | `$.analysis.sessions[1].observed_end_us` | `1103849361` | `1103849341` |
| 140 | `$.analysis.sessions[1].quality.channels[0].counts.age_max_us` | `182048` | `182028` |
| 141 | `$.analysis.sessions[1].quality.channels[0].counts.age_total_us` | `262740850` | `260141788` |
| 142 | `$.analysis.sessions[1].quality.channels[0].counts.aligned_observations` | `306829` | `306828` |
| 143 | `$.analysis.sessions[1].quality.channels[0].counts.available` | `306829` | `306828` |
| 144 | `$.analysis.sessions[1].quality.channels[0].counts.duplicate_observations` | `258173` | `258172` |
| 145 | `$.analysis.sessions[1].quality.channels[0].counts.game_clock_skew_samples` | `306829` | `306828` |
| 146 | `$.analysis.sessions[1].quality.channels[0].counts.observations` | `306882` | `306881` |
| 147 | `$.analysis.sessions[1].quality.channels[0].counts.source_observations[0]` | `306829` | `306828` |
| 148 | `$.analysis.sessions[1].quality.channels[1].counts.age_max_us` | `181895` | `181875` |
| 149 | `$.analysis.sessions[1].quality.channels[1].counts.age_total_us` | `2665293844` | `2662666633` |
| 150 | `$.analysis.sessions[1].quality.channels[1].counts.available` | `306799` | `306798` |
| 151 | `$.analysis.sessions[1].quality.channels[1].counts.different_frame` | `145936` | `145935` |
| 152 | `$.analysis.sessions[1].quality.channels[1].counts.duplicate_observations` | `258142` | `258141` |
| 153 | `$.analysis.sessions[1].quality.channels[1].counts.game_clock_skew_samples` | `306796` | `306795` |
| 154 | `$.analysis.sessions[1].quality.channels[1].counts.game_clock_skew_total_us` | `2433043114` | `2433020475` |
| 155 | `$.analysis.sessions[1].quality.channels[1].counts.observations` | `306882` | `306881` |
| 156 | `$.analysis.sessions[1].quality.channels[1].counts.receive_skew_total_us` | `2433987747` | `2433959284` |
| 157 | `$.analysis.sessions[1].quality.channels[1].counts.source_observations[0]` | `306799` | `306798` |
| 158 | `$.analysis.sessions[1].quality.channels[2].counts.age_max_us` | `182025` | `182005` |
| 159 | `$.analysis.sessions[1].quality.channels[2].counts.age_total_us` | `1057151450` | `1054524125` |
| 160 | `$.analysis.sessions[1].quality.channels[2].counts.available` | `306818` | `306817` |
| 161 | `$.analysis.sessions[1].quality.channels[2].counts.different_frame` | `48646` | `48645` |
| 162 | `$.analysis.sessions[1].quality.channels[2].counts.duplicate_observations` | `258162` | `258161` |
| 163 | `$.analysis.sessions[1].quality.channels[2].counts.game_clock_skew_samples` | `306818` | `306817` |
| 164 | `$.analysis.sessions[1].quality.channels[2].counts.game_clock_skew_total_us` | `811029464` | `811006825` |
| 165 | `$.analysis.sessions[1].quality.channels[2].counts.observations` | `306882` | `306881` |
| 166 | `$.analysis.sessions[1].quality.channels[2].counts.receive_skew_total_us` | `822069345` | `822040831` |
| 167 | `$.analysis.sessions[1].quality.channels[2].counts.source_observations[0]` | `306818` | `306817` |
| 168 | `$.analysis.sessions[1].quality.channels[3].counts.age_max_us` | `181895` | `181875` |
| 169 | `$.analysis.sessions[1].quality.channels[3].counts.age_total_us` | `2665293844` | `2662666633` |
| 170 | `$.analysis.sessions[1].quality.channels[3].counts.available` | `306799` | `306798` |
| 171 | `$.analysis.sessions[1].quality.channels[3].counts.different_frame` | `145936` | `145935` |
| 172 | `$.analysis.sessions[1].quality.channels[3].counts.duplicate_observations` | `258142` | `258141` |
| 173 | `$.analysis.sessions[1].quality.channels[3].counts.game_clock_skew_samples` | `306796` | `306795` |
| 174 | `$.analysis.sessions[1].quality.channels[3].counts.game_clock_skew_total_us` | `2433043114` | `2433020475` |
| 175 | `$.analysis.sessions[1].quality.channels[3].counts.observations` | `306882` | `306881` |
| 176 | `$.analysis.sessions[1].quality.channels[3].counts.receive_skew_total_us` | `2433987747` | `2433959284` |
| 177 | `$.analysis.sessions[1].quality.channels[3].counts.source_observations[0]` | `306799` | `306798` |
| 178 | `$.analysis.sessions[1].quality.channels[4].counts.age_max_us` | `182025` | `182005` |
| 179 | `$.analysis.sessions[1].quality.channels[4].counts.age_total_us` | `1057151450` | `1054524125` |
| 180 | `$.analysis.sessions[1].quality.channels[4].counts.available` | `306818` | `306817` |
| 181 | `$.analysis.sessions[1].quality.channels[4].counts.different_frame` | `48646` | `48645` |
| 182 | `$.analysis.sessions[1].quality.channels[4].counts.duplicate_observations` | `258162` | `258161` |
| 183 | `$.analysis.sessions[1].quality.channels[4].counts.game_clock_skew_samples` | `306818` | `306817` |
| 184 | `$.analysis.sessions[1].quality.channels[4].counts.game_clock_skew_total_us` | `811029464` | `811006825` |
| 185 | `$.analysis.sessions[1].quality.channels[4].counts.observations` | `306882` | `306881` |
| 186 | `$.analysis.sessions[1].quality.channels[4].counts.receive_skew_total_us` | `822069345` | `822040831` |
| 187 | `$.analysis.sessions[1].quality.channels[4].counts.source_observations[0]` | `306818` | `306817` |
| 188 | `$.analysis.sessions[1].quality.channels[5].counts.age_max_us` | `182007` | `181987` |
| 189 | `$.analysis.sessions[1].quality.channels[5].counts.age_total_us` | `1861121688` | `1858494425` |
| 190 | `$.analysis.sessions[1].quality.channels[5].counts.available` | `306807` | `306806` |
| 191 | `$.analysis.sessions[1].quality.channels[5].counts.different_frame` | `97291` | `97290` |
| 192 | `$.analysis.sessions[1].quality.channels[5].counts.duplicate_observations` | `258151` | `258150` |
| 193 | `$.analysis.sessions[1].quality.channels[5].counts.game_clock_skew_samples` | `306807` | `306806` |
| 194 | `$.analysis.sessions[1].quality.channels[5].counts.game_clock_skew_total_us` | `1622036289` | `1622013650` |
| 195 | `$.analysis.sessions[1].quality.channels[5].counts.observations` | `306882` | `306881` |
| 196 | `$.analysis.sessions[1].quality.channels[5].counts.receive_skew_total_us` | `1630200025` | `1630171531` |
| 197 | `$.analysis.sessions[1].quality.channels[5].counts.source_observations[0]` | `306807` | `306806` |
| 198 | `$.analysis.sessions[1].quality.channels[6].counts.age_max_us` | `181895` | `181875` |
| 199 | `$.analysis.sessions[1].quality.channels[6].counts.age_total_us` | `2665293844` | `2662666633` |
| 200 | `$.analysis.sessions[1].quality.channels[6].counts.available` | `306799` | `306798` |
| 201 | `$.analysis.sessions[1].quality.channels[6].counts.different_frame` | `145936` | `145935` |
| 202 | `$.analysis.sessions[1].quality.channels[6].counts.duplicate_observations` | `258142` | `258141` |
| 203 | `$.analysis.sessions[1].quality.channels[6].counts.game_clock_skew_samples` | `306796` | `306795` |
| 204 | `$.analysis.sessions[1].quality.channels[6].counts.game_clock_skew_total_us` | `2433043114` | `2433020475` |
| 205 | `$.analysis.sessions[1].quality.channels[6].counts.observations` | `306882` | `306881` |
| 206 | `$.analysis.sessions[1].quality.channels[6].counts.receive_skew_total_us` | `2433987747` | `2433959284` |
| 207 | `$.analysis.sessions[1].quality.channels[6].counts.source_observations[0]` | `306799` | `306798` |
| 208 | `$.analysis.sessions[1].quality.channels[7].counts.age_max_us` | `181881` | `181861` |
| 209 | `$.analysis.sessions[1].quality.channels[7].counts.age_total_us` | `3469399249` | `3466772093` |
| 210 | `$.analysis.sessions[1].quality.channels[7].counts.available` | `306787` | `306786` |
| 211 | `$.analysis.sessions[1].quality.channels[7].counts.duplicate_observations` | `258130` | `258129` |
| 212 | `$.analysis.sessions[1].quality.channels[7].counts.observations` | `306882` | `306881` |
| 213 | `$.analysis.sessions[1].quality.channels[7].counts.source_observations[0]` | `306787` | `306786` |
| 214 | `$.analysis.sessions[1].quality.channels[8].counts.age_max_us` | `233579` | `233558` |
| 215 | `$.analysis.sessions[1].quality.channels[8].counts.age_total_us` | `12706165822` | `12703538317` |
| 216 | `$.analysis.sessions[1].quality.channels[8].counts.available` | `306816` | `306815` |
| 217 | `$.analysis.sessions[1].quality.channels[8].counts.duplicate_observations` | `298702` | `298701` |
| 218 | `$.analysis.sessions[1].quality.channels[8].counts.observations` | `306882` | `306881` |
| 219 | `$.analysis.sessions[1].quality.channels[8].counts.source_observations[0]` | `306816` | `306815` |
| 220 | `$.analysis.sessions[1].quality.channels[9].counts.age_max_us` | `181881` | `181861` |
| 221 | `$.analysis.sessions[1].quality.channels[9].counts.age_total_us` | `3469399249` | `3466772093` |
| 222 | `$.analysis.sessions[1].quality.channels[9].counts.available` | `306787` | `306786` |
| 223 | `$.analysis.sessions[1].quality.channels[9].counts.duplicate_observations` | `258130` | `258129` |
| 224 | `$.analysis.sessions[1].quality.channels[9].counts.observations` | `306882` | `306881` |
| 225 | `$.analysis.sessions[1].quality.channels[9].counts.source_observations[0]` | `306787` | `306786` |
| 226 | `$.analysis.sessions[1].quality.channels[10].counts.age_max_us` | `597584` | `597564` |
| 227 | `$.analysis.sessions[1].quality.channels[10].counts.age_total_us` | `73811594356` | `73808659633` |
| 228 | `$.analysis.sessions[1].quality.channels[10].counts.available` | `306678` | `306677` |
| 229 | `$.analysis.sessions[1].quality.channels[10].counts.duplicate_observations` | `305052` | `305051` |
| 230 | `$.analysis.sessions[1].quality.channels[10].counts.observations` | `306882` | `306881` |
| 231 | `$.analysis.sessions[1].quality.channels[10].counts.source_observations[0]` | `306678` | `306677` |
| 232 | `$.analysis.sessions[1].quality.channels[11].counts.age_max_us` | `597611` | `597591` |
| 233 | `$.analysis.sessions[1].quality.channels[11].counts.age_total_us` | `72946529969` | `72943594659` |
| 234 | `$.analysis.sessions[1].quality.channels[11].counts.available` | `306701` | `306700` |
| 235 | `$.analysis.sessions[1].quality.channels[11].counts.duplicate_observations` | `305075` | `305074` |
| 236 | `$.analysis.sessions[1].quality.channels[11].counts.observations` | `306882` | `306881` |
| 237 | `$.analysis.sessions[1].quality.channels[11].counts.source_observations[0]` | `306701` | `306700` |
| 238 | `$.analysis.sessions[1].quality.channels[12].counts.age_max_us` | `3817113` | `3817089` |
| 239 | `$.analysis.sessions[1].quality.channels[12].counts.age_total_us` | `119508230004` | `119505650582` |
| 240 | `$.analysis.sessions[1].quality.channels[12].counts.observations` | `306882` | `306881` |
| 241 | `$.analysis.sessions[1].quality.channels[12].counts.unavailable` | `2212` | `2211` |

## Appendice B — riproducibilità e file prodotti

La cartella locale dell’audit è dedicata a questa verifica. `stage_inputs.ps1` e `scan.cs` documentano preservazione e preflight; `compare.py` documenta i comandi e il confronto completo; `finalize_checks.ps1` documenta i controlli finali; `create_report.py` documenta le verifiche di coerenza e la costruzione del presente report. I comandi hanno già prodotto gli output: non rilanciare gli script nella stessa cartella, perché le scritture usano la creazione esclusiva e rifiutano file esistenti.

Il manifest della sessione rimane quello originale; `report-summary.json` riassume invece il verdetto di questo audit e l’impronta del report originale nella cartella locale dell’audit.
