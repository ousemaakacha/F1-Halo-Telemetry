# RIE v7.3 — Final Validation Audit

Data: **11 dicembre 2026**, fuso **Europe/Rome**. Audit della release esistente; nessuna modifica funzionale.

**Decisione: CONDITIONAL PASS per l'affidabilità recorder/storage nel perimetro verificato. Il Validation Gate complessivo della Fase 1 resta CLOSED; Fase 2 CLOSED e non autorizzata.**

I sei report richiesti sono disponibili. Stop & Save, finalizzazione, verifica e associazione degli export risultano riusciti sulla build attesa, anche senza UDP. Non emerge un nuovo difetto bloccante del recorder. `SourceTransitionPending` è riproducibile come conservazione intenzionale del dominio analitico EA durante silenzio UDP, mentre il fallback Swofty alimenta gli HUD. Non è un errore soltanto grafico e non autorizza a concatenare identità o clock diversi.

La chiusura del gate richiede ancora evidenze reali del protocollo residuo. Inoltre, le **9 nuove catture reali non hanno protezione persistente**: oggi il cleanup le rifiuta per dipendenze JSON irrisolte, ma questo blocco incidentale non sostituisce Protect. Nessuna correzione o registrazione di protezione è stata applicata durante l'audit.

## 1. Baseline, metodo e limiti di osservazione

| Proprietà | Verifica |
| --- | --- |
| Applicazione / piattaforma | F1 Halo Telemetry / F1 ZEBBILEMETRY, Rust Win32 nativa, Windows NTFS |
| Versione / algoritmo / schema | `0.2.0` / `rie-deterministic-7.3` / `2` |
| Build release attesa e osservata | `rie-07bcea3df586-0.2.0-a50540438087317f-release` |
| HEAD / branch | `07bcea3df586ccb6a77e41e5a91d6d1ad2c51be4` / `feature/swofty-telemetry` |
| Working tree | Modifiche v7.3 preesistenti, preservate; `dirty=true` coerente con la consegna |
| Release effettiva | `.cache/rie-v7-3-20261210-6a1e/target/release` |
| Launcher | `Avvia-RIE-v7.3.cmd`, preservato; non eseguito per evitare l'avvio dell'app |
| Feature release | `test_sources=false`, sia nella CLI ufficiale sia nei metadati dei sei report |
| Sorgenti reali documentate | F1 25 EA UDP, Swofty Official, Swofty Live SDK **10** |

SHA-256 dei binari ufficiali, verificati senza sovrascriverli:

| Binario | SHA-256 |
| --- | --- |
| `f1-halo-telemetry.exe` | `690568e9fc7d0421db30f32241fb099d83ec18e8f2ec6f0ab3fd5fbcccf2f22c` |
| `race-intelligence.exe` | `153ca90478435f9b85a669bc0d107641c7cd673a11639653ca275aa15a5c5a10` |
| `f1-telemetry-gateway.exe` | `43354dce585607bc945cbc794779c57572801e6a7dc3fd36b14a93f46c39d7ed` |

Il preflight confronta **129 input compilati** con la mappa della consegna v7.3: nessuna differenza. L'audit ricompila in una nuova directory, `.cache/rie-v7-3-final-audit-20261211-e4c31f11/target`, senza usare come destinazione la release ufficiale. Anche la nuova CLI release restituisce lo stesso Build ID.

L'app Halo risultava già chiusa: nessuna registrazione corrente da arrestare o stato REC da osservare direttamente. All'inizio dell'audit erano presenti F1 25 e processi Swofty; al controllo finale risulta soltanto `swofty-launcher.exe` PID 19632. L'audit non ha emesso comandi di avvio, terminazione o controllo del gioco/provider. Le variazioni esterne dei processi non sono attribuite ai test.

Le registrazioni sono evidenza reale fornita dall'utente, analizzata offline. Log e timestamp dimostrano i percorsi software descritti; non sostituiscono osservazioni indipendenti di guida, sessione, validità ufficiale dei giri, FPS o latenza ottica.

Evidenze: [preflight e impronte originali](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/preservation-before.json), [contesto finale del sistema](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/environment-after.json), [gate v7.3 alla consegna](RIE_V7_3_VALIDATION_GATE.json).

## 2. Evidenze reali richieste

Tutti i sei report sono presenti in `exports/`. Per ciascuno sono stati verificati:

- Build del recorder, analisi ed esportatore, Capture ID e associazione al manifest.
- Uguaglianza dei conteggi tra manifest, `.run.json`, `.diagnostics.json` e report esportato.
- `complete=true`, `integrity_verified=true`, `dropped_inputs=0`, errori analisi/registrazione assenti.
- `export.finalized=true` e intero oggetto `analysis` dell'export identico al run salvato.
- Replay completo di tutti i record, footer e analisi deterministica identica al run originale.

| Caso | Report reale | Capture ID | Recorder applicato | Frame | Datagrammi raw | Input persi | Stop richiesto fino a Saved verificato |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: |
| A | [sessione-1796981765108-21068-1.report.json](../exports/sessione-1796981765108-21068-1.report.json) | `18f0293c544b5a88-524c` | Automatic | 12.778 | 0 | 0 | **149,241 ms** |
| B | [sessione-1796982187952-21068-7.report.json](../exports/sessione-1796982187952-21068-7.report.json) | `18f029b7c19d4ff8-524c` | Manual | 7.672 | 0 | 0 | **92,863 ms** |
| C1 | [sessione-1796982302399-21068-9.report.json](../exports/sessione-1796982302399-21068-9.report.json) | `18f029d3635e3238-524c` | Manual | 19.906 | 22.040 | 0 | **435,082 ms** |
| C2 | [sessione-1796982416354-21068-11.report.json](../exports/sessione-1796982416354-21068-11.report.json) | `18f029f39210486c-524c` | Manual | 11.731 | 13.003 | 0 | **279,996 ms** |
| Test 5 | [sessione-1796983073091-20292-1.report.json](../exports/sessione-1796983073091-20292-1.report.json) | `18f02a849afab390-4f44` | Manual | 7.827 | 0 | 0 | **100,810 ms** |
| Gateway | [sessione-1796983243833-20756-1.report.json](../exports/sessione-1796983243833-20756-1.report.json) | `18f02ab4590d48c8-5114` | Manual | 12.207 | 13.224 | 0 | **265,596 ms** |

Ogni cattura ha **un segmento**, rispettivamente 30.442.149, 18.503.780, 103.977.887, 61.405.298, 19.448.536 e 61.632.255 byte fisici del file segmento. Sono esclusi da questi numeri manifest e sidecar. Lo zero di `dropped_inputs` riguarda l'ammissione alle code del recorder: non dimostra l'assenza di datagrammi mai arrivati dal gioco o di ogni scarto del parser/fusore.

Tutti gli Stop esaminati hanno origine **Ui** e un Command ID coerente lungo `requested`, `enqueued`, `worker_received`, `accepted`, `Draining`, `Finalizing`, `Verifying`, `completed/Saved`. Le latenze di presa in carico sono, nell'ordine della tabella, 4,495 / 3,300 / 27,631 / 27,102 / 0,661 / 14,424 ms. Il journal di C2 dichiara **10 eventi precedenti omessi** per il limite di memoria; la sequenza del suo Stop è comunque completa. Non si presume una cronologia illimitata.

Evidenze consolidate e ripetibili: [risultati macchina](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/audit-results.json), [estrazione originale dei sei report e nove catture](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/real-evidence.json), [timeline dei frame](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/timeline-summary.json), [tempi fisici dei record](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/real-physical-timing.json).

### Test A — Swofty Automatic

**PASS**: avvio `Lifecycle/Automatic` registrato nel journal, Stop da UI in Automatic senza UDP, salvataggio verificato, export e replay. I 12.778 frame appartengono a Swofty, epoca 0. Stato analitico finale `SwoftyLimited`, HUD Swofty, Live/Official Ready, SDK 10.

Non risulta una nuova cattura sulla stessa SessionKey dopo lo Stop nel tratto osservabile. Il successivo avvio Automatic compare soltanto nell'epoca 1, circa **165,7 s dopo la finalizzazione** di A. Gli ulteriori avvii automatici sono nelle epoche 2 e 3. Questo dimostra il riarmo dopo cambio epoca e non evidenzia riavvii indesiderati a epoca invariata nel campione.

**PARZIALE rispetto al protocollo reale completo**: questi cambi epoca non dimostrano da soli ingresso in una nuova sessione autentica senza Reset/reconfigurazione. Gli Stop conservati sono Ui: il percorso hotkey in gioco e pausa/ripresa o riconnessione durante la sospensione Automatic non sono certificati da questi artefatti. I corrispondenti test locali sono verdi, ma non sostituiscono la prova reale richiesta.

### Test B — Swofty Manual

**PASS**: Start Ui in modalità Manual, Stop Ui, zero UDP, verifica ed export. Il report B conserva lo Start Command ID 16 e Stop ID 17; la cattura è distinta dalle precedenti Automatic. Timeline di 7.672 frame Swofty, epoca 5, dominio Live conservato. Nessun riavvio implicito osservato prima del successivo Start esplicito di C1.

La ripetizione reale della hotkey dopo Saved, prevista nel piano esteso, resta **NOT TESTED**. Non è stata inviata alcuna hotkey al gioco o all'app durante questo audit.

### Test C — due registrazioni UDP/Mixed

**PASS** per isolamento, Stop, salvataggio, export e integrità dei dati effettivamente acquisiti.

- Capture ID, percorsi e gruppi di file differenti; nessuna identità fisica di file condivisa tra C1 e C2.
- Finestre recorder disgiunte: C1 termina a `817074229 us`, C2 inizia a `896023067 us`, sul medesimo clock RIE del processo 21068.
- C1 contiene 25 frame Udp e 19.881 Mixed; C2 contiene 19 Udp e 11.712 Mixed.
- Stesso UID EA `15105870130841123583`, generation 1, epoca 5: la stessa sessione di gioco può produrre due catture indipendenti. Questo non costituisce contaminazione.
- Ogni nuova analisi ricostruita dal solo file coincide integralmente con il proprio run originale. Nessun prefisso della prima cattura è stato riutilizzato nella seconda.

Fusioni nel delta osservato di ciascuna cattura: **C1 26.023 riuscite / 22 rifiutate; C2 15.360 riuscite / 14 rifiutate**. Tutti i rifiuti sono `LapNumberMismatch`; sono decisioni conservative di compatibilità, distinte dalle perdite di input, pari a zero. Il totale lifetime/epoca mostrato a fine C2, **41.383 / 36**, non è il conteggio della sola C2. I delta sono campionati ai confini osservati, come dichiara `acquisition_window`, non rappresentano contatori fisici esatti per file.

Il confronto con i Test UDP/Mixed 1–3 precedenti conferma il percorso positivo di Stop/finalizzazione. Le sette catture reali precedenti, incluso il Test 4 originale, mantengono l'intera analisi della baseline v7.3 nei replay attuali. Non sono state allentate regole di fusione o ammissione dei giri.

### Test 5 — Cold Start

**PASS** per mapping inizialmente mancanti, acquisizione successiva di entrambi i feed, SDK 10 e salvataggio Swofty-only. **UDP NOT TESTED**, perché il gateway non era stato avviato durante questa prova, come dichiarato dall'utente.

Il log del processo **20292**, entro lo stesso avvio dell'app, documenta:

| Timestamp Unix ms | Evidenza |
| ---: | --- |
| `1796982855278` | Startup, Live Missing, Official Missing, UDP Missing |
| `1796982904471` | Official Ready; Live ancora Initializing, versione interna 0 |
| `1796982958846` | Live Ready e Official Ready, SDK Live 10 |
| `1796982960860` | HUD/analisi Swofty, `SwoftyLimited` |
| `1796983067964` | Cattura finalizzata; il report successivo contiene Saved verificato |

I contatori lifetime del reader conservano **43 MappingNotFound Live** e **47 Official**. Eventi intermedi Initializing/Stale indicano il provider non ancora pronto e i retry; non sono reinterpretati come frame validi. L'arrivo successivo di 7.827 frame registrati, il footer e il replay verificato dimostrano il recupero della connessione senza riavvio dell'app. Il solo stato Ready, senza queste evidenze, non sarebbe sufficiente.

## 3. Gateway attivato durante la sessione

**PASS nel perimetro registrato**, con i numeri indicati dall'utente confermati: **13.224 datagrammi, 12.207 frame, 15.628 fusioni riuscite, 0 fusioni rifiutate, 0 input persi**, Manual, Stop fino a Saved verificato **265,596 ms**, arrotondabile a **265,6 ms**.

La timeline del file contiene:

| Intervallo `captured_us` | Frame | Dominio |
| --- | ---: | --- |
| `14852180`–`17225188` | 275 | Swofty UID `86956777144443`, generation `9223372036854775809` |
| `17225253`–`17423166` | 8 | Udp UID `9671755249813965134`, generation 1 |
| `17423173`–`48936305` | 11.924 | Mixed, identità e cronometro EA conservati |

Il primo raw UDP è a `17225201 us`. Il log passa da Swofty a MixedCompatible a `1796983208249 ms`, con UDP Ready. Sono presenti **due contesti analitici distinti**, coerenti con il cambio sorgente; l'UID Live non viene equiparato a quello EA. Il numero di fusioni conta decisioni del manager su snapshot, anche ripetute, e non deve coincidere con il numero di frame Mixed salvati.

Il delta rete riporta 5 duplicati: **0 input persi non significa 0 duplicati UDP**. Non risultano rifiuti di fusione. Il successivo stato finale Pending deriva dal silenzio UDP documentato sotto, non smentisce il passaggio Swofty a UDP/Mixed.

## 4. Audit di SourceTransitionPending

### Causa dimostrata nel codice

[SourceManager::snapshots](../src/telemetry/sources/mod.rs), righe 346–449, mantiene il contesto analitico EA dopo aver osservato header EA fresco, formato 2025/2026 e UID non nullo. La chiave comprende epoca sorgente, UID e generation. L'identità viene rilasciata al cambio del contesto o a una fine sessione EA osservata; Reset ricrea il manager e il receiver in una nuova epoca.

Il fallback HUD può già usare Swofty. Se l'analisi conserva EA, UDP non è in guida e l'ultimo pacchetto è più vecchio di **FAST_TTL = 500 ms**, il ramo esplicito produce `SourceTransitionPending`, con `analysis_active=Udp`, `analysis_reason=EaContextRetained`, `active=Swofty`, `udp=Stale`. Il valore della TTL è definito in [telemetry/state.rs](../src/telemetry/state.rs).

Il segnale `analyze` avanza soltanto quando cambia lo stamp UDP, formato da ultimo pacchetto e contatori accepted/malformed/unsupported. Il solo polling Live non produce nuovi frame analitici del vecchio dominio EA. [udp::publish](../src/udp/mod.rs) inoltra separatamente snapshot HUD e analisi; il test `publication_sends_the_timing_domain_to_rie_and_the_live_fallback_to_huds` è passato nella suite corrente.

### Riscontro nelle timeline reali

| Caso | Ultimo raw UDP `us` | Stop Ui richiesto `us` | Silenzio raw prima dello Stop | Ultimo frame analitico `us` |
| --- | ---: | ---: | ---: | ---: |
| C1 | 814.593.353 | 817.037.821 | **2.444,468 ms** | 814.239.083 |
| C2 | 931.207.963 | 932.949.143 | **1.741,180 ms** | 931.116.430 |
| Gateway | 49.217.290 | 50.766.190 | **1.548,900 ms** | 48.936.305 |

I tempi sono locali al clock RIE di ciascun processo; non vengono sottratti timestamp appartenenti a clock provider indipendenti. I tre intervalli superano 500 ms. Nei raw conservati non compare un evento `SEND` di fine sessione; i raw possono proseguire brevemente dopo l'ultimo frame normalizzato senza fornire nuova guida analiticamente utilizzabile.

Nei log, Pending compare **prima** dello Stop, rispettivamente a `1796982296971`, `1796982413135` e `1796983240287 ms`. Nel caso gateway resta visibile fino allo shutdown a `1796983296508 ms`, senza incremento dei datagrammi oltre 13.224. Non è quindi una fase imposta dal comando Stop, né una garanzia di ritorno spontaneo immediato a Swofty.

### Riproduzione isolata e classificazione

L'[harness dell'audit](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/audit_harness.rs) usa la fixture pubblica SDK 10 e `SourceManager::accept`, senza `poll`, socket o mapping reali. Dopo l'aggancio EA, simula 3 s senza nuovi pacchetti UDP e un nuovo frame Live: HUD Swofty, analisi Udp/Pending, UID EA conservato, **`analyze=false`**. Fine sessione EA esplicita e Reset su nuova epoca rilasciano il contesto. Tutte le asserzioni passano.

**Conclusione:** comportamento intenzionale e conservativo previsto dall'architettura v6/v7, coerente con il silenzio UDP reale. È una sospensione della scelta analitica mentre gli HUD continuano, quindi **non soltanto diagnostica/UI**. Può durare finché non arriva evidenza sufficiente: ripresa EA, confine osservato o Reset. Non è dimostrata un'anomalia di selezione e non viene aperto un bug né applicato un cambio di sorgente automatico.

Se si vuole analizzare Swofty dopo aver disattivato definitivamente UDP senza fine sessione EA, il comportamento già documentato è **Stop & Save, Saved, Reset acquisition, nuova epoca**. Un requisito futuro di commutazione automatica richiederebbe una decisione sul contratto d'identità, non una correzione cosmetica. L'audit non modifica tale contratto.

## 5. Evento Stop, worker e lifecycle

Il percorso UI in [app/mod.rs](../src/app/mod.rs), righe 1091–1118, invia `toggle(Origin::Ui)` quando il recorder è attivo. La hotkey usa lo stesso servizio con `Origin::Hotkey`, riga 1035. [panel.rs](../src/app/panel.rs), righe 916–958, abilita Stop secondo lo stato autorevole; la modalità Manual è necessaria per Start inattivo, non per Stop attivo.

[recorder_control.rs](../src/intelligence/recorder_control.rs) usa code distinte: **16 comandi**, **512 input dati**. La richiesta accoda un envelope con Command ID, origine e Capture ID; aggiorna StopRequested soltanto dopo accodamento riuscito, rende espliciti errori di coda e rifiuta target obsoleti. Il worker esamina i comandi separatamente dagli input e attende questi ultimi con timeout di 20 ms. **Stop non attende l'arrivo di un datagramma UDP.** I tre casi UDP/Mixed completano lo Stop dopo più di 1,5 s senza raw nuovo; A/B/Cold Start non hanno UDP in tutto il file.

Il percorso verificato è Recording, StopRequested, Draining, Finalizing, Verifying, Saved. Le fasi brevi possono non apparire in un singolo refresh UI, ma risultano nel journal. Nessuno dei sei Stop mostra comando perso, errore di accodamento, target rifiutato o blocco in REC. Questo non certifica l'assenza universale di deadlock; dimostra il completamento dei casi disponibili e dei test locali pertinenti.

Reset acquisition è rifiutato durante registrazione o fasi occupate; da fermo riusa il reset sincrono del receiver, aumenta l'epoca e ricrea SourceManager ([app/mod.rs](../src/app/mod.rs), righe 1182–1199; [udp/mod.rs](../src/udp/mod.rs), righe 204–232). Stop Automatic sospende la SessionKey corrente; perdita temporanea del feed o restart del provider non devono riarmarla. Le regressioni correnti coprono questi casi, nuovo epoch/sessione, Stop durante Start accodato e shutdown con producer ancora vivo.

L'originario click bloccante v7.2 di BUG-014 non è stato osservato in questo audit: **la sua causa runtime puntuale resta non dimostrata**. I risultati v7.3 non vengono usati retroattivamente per attribuirgli una dipendenza UDP o un deadlock.

## 6. Test D — Storage Management safety audit

### Isolamento dei test

La suite Rust è stata eseguita con TEMP/TMP del solo processo sotto la directory dell'audit. Le **14 regressioni storage** creano archivi sintetici separati; nessuna usa `exports/` reale per mutazioni. L'harness supplementare crea directory esclusive sotto `synthetic-extra-r2`, verifica la containment dei percorsi e utilizza il worker pubblico esistente. Nessuna modifica al codice prodotto o ai test del repository.

Il primo passaggio dell'harness ha concluso nove casi, poi è terminato per una sua aspettativa troppo forte: pretendeva un replay completo anche con manifest deliberatamente bloccato e rimasto obsoleto. Log e dati sono conservati in `extra-native.log` / `synthetic-extra`. È stato corretto **solo l'harness**, esplicitando l'errore atteso e il recupero del prefisso su copia sintetica; il secondo passaggio usa un archivio nuovo. Questo tentativo non è nascosto come esecuzione completamente verde e non ha richiesto una modifica al prodotto.

### Risultati

| Verifica | Esito ed evidenza |
| --- | --- |
| Inventario, segmenti, budget globale | **PASS**: conteggi di gruppi, metadati, file sconosciuti e sottodirectory; hard link conteggiato una sola volta; limiti distinti da quelli della singola registrazione |
| Protezione persistente e rifiuto cleanup | **PASS** su sintetici: Protect tramite worker, riapertura del catalogo, preview rifiutata con `Protected dataset`, segmento identico; protezione compiled non rimovibile nei test Rust |
| Cancellazione esplicita selettiva | **PASS**: anteprima di un ID sintetico, elenco controllato entro root, cancellati **4 file / 83.060 byte logici**; seconda cattura conservata e rigiocata integralmente, 7 frame |
| Budget insufficiente | **PASS**: budget 65.536 B inferiore al margine; Start/prepare rifiutato con errore chiaro, nessun file creato e nessuna eliminazione |
| Riserva insufficiente | **PASS** senza riempire il disco: riserva valida 1 TiB, superiore al libero misurato; `insufficient free disk space for recording and finalization`, nessun file creato |
| Segmento non finalizzato | **PASS**: drop deliberato del writer senza finish, 5 frame recuperabili, footer assente, `unfinished_segments=[0]`, complete=false e cleanup bloccato |
| Manifest mancante | **PASS**: rimosso esclusivamente manifest sintetico; segmento e 5 frame conservati, `missing_manifest=true`, replay non completo, reclaimable=0 |
| Manifest corrotto | **PASS**: errore parsing esplicito, nessuna sessione considerata eliminabile, file dati conservato |
| Path assoluto fuori root e traversal | **PASS**: path assoluto esterno al singolo archivio, `../` e traversal annidato rifiutati; sentinel esterno, ma sempre sotto la root sintetica dell'audit, invariato |
| Junction | **PASS fisico** nella suite Rust: root junction rifiutata, target preservato |
| Symlink | **BLOCKED fisico**: Windows error **1314**, privilegio mancante. Nessun tentativo di elevazione o cambio impostazioni host; test junction non spacciato per test symlink riuscito |
| Hard link / reparse | **PASS**: dedup dell'uso, cleanup bloccato; ancoraggio e rifiuto reparse coperti dalla suite |
| Modifica dopo anteprima / race registry / cattura attiva | **PASS** nella suite: rivalidazione identità/protezioni e lease impediscono cleanup, file conservati |
| Interruzione ordinata storage | **PASS**: Delete accettato, subito seguito dal drop del Service; l'operazione precede Quit nella coda e termina senza errori, cattura non selezionata integra |
| Interruzione forzata/power loss/hot unplug | **NOT TESTED**: shutdown ordinato e writer incompleto sono casi riprodotti distinti, non certificazione di crash hardware durante delete |
| Errore I/O di finalizzazione | **PASS del comportamento di errore**: lock Windows sul manifest, errore primario Finalization/0x80070020 preservato, fase Error, complete=false, segmento conservato; nessun falso Saved |
| UI reale del dialogo di conferma/rifiuto cleanup | **NOT TESTED in questo audit**: worker e backend esercitati direttamente; nessuna preferenza reale cambiata per aprire un archivio di test nella GUI |

Nel caso I/O, il manifest rimane obsoleto e il replay del gruppo segnala `session manifest counts mismatch` dopo il prefisso disponibile. **Non c'è recupero automatico certificato.** Una copia separata del solo segmento sintetico consente di leggere il frame preservato con `missing_manifest=true`; il gruppo non viene dichiarato completo. L'originale del caso viene mantenuto.

Totale harness supplementare: **11 PASS**, dei quali 10 storage e 1 sorgenti, **1 BLOCKED** symlink. Non sono aggiunti al conteggio dei 415 test Rust del repository.

Evidenze: [risultati supplementari](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/extra-native-results.json), [log riuscito](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/extra-native-r2.log), [primo tentativo con limite di recupero](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/extra-native.log), [14 test storage esistenti](../src/intelligence/storage/tests.rs), [log della suite completa](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/full-build.log).

### Archivio reale — controllo esclusivamente read-only

Il comando ufficiale `storage-inventory exports <output-nuovo.json>` rileva:

| Metrica | Valore |
| --- | ---: |
| Catture / file | **28 / 248** |
| Uso logico unico | **14.176.489.806 B**, circa **13,203 GiB** |
| Protetto | **13.831.373.273 B** |
| Non protetto | **317.893.475 B** |
| Non classificato nella contabilità | **27.223.058 B** |
| Incompleto, sottoinsieme del totale | **2.188.047.534 B** |
| Reclaimable sicuro attuale | **0 B** |
| Budget / riserva | **21.474.836.480 B / 2.147.483.648 B**, 20 / 2 GiB |
| Margine di finalizzazione | **67.108.864 B**, 64 MiB |
| Volume libero al campionamento | **1.062.496.186.368 B** |
| Tempo scansione | **227,368 ms** |

Uso logico non equivale a cluster allocati. Incompleto è una classificazione sovrapposta, non una quantità da sommare al totale. Il budget ha circa **6,797 GiB** di margine logico prima delle riserve operative. Il controllo finale del volume registra circa 1.058.614.312.960 B liberi; build e file di audit consumano spazio fuori da `exports/`. Nessuna saturazione imminente risulta da queste misure. L'app chiusa non sta facendo crescere segmenti e i 679 originali restano stabili nella verifica SHA/size/mtime.

Le protezioni compiled della consegna restano **24 Capture ID / 217 percorsi**. Il Test 4 originale, ID **`18f0028e4261cd54-20c0`**, risulta `protected=true`, `protection_locked=true`, `Protected dataset`.

**Finding operativo P2:** tutti i nove nuovi ID reali dell'esecuzione v7.3 risultano `protected=false`, `protection_locked=false`; `exports/.f1rie-protection.json` non esiste. Il loro `deletion_block` è oggi `Unresolved metadata dependencies in archive`. Esistono **27 JSON non associati**: per esempio `HALO-Angoli-Trasparenti-v2/VERIFICA.json` e report storici senza collegamento risolto, incluso `sessione-1796854808877-20700-2.report.json`. L'elenco completo è in `audit-results.json`. È la barriera conservativa del catalogo, non una protezione persistente di questi nuovi dati.

| Nuova cattura reale | ID da proteggere, azione non eseguita |
| --- | --- |
| A | `18f0293c544b5a88-524c` |
| Automatic epoca 1 | `18f0297cf87cef3c-524c` |
| Automatic epoca 2 | `18f02994b233cbdc-524c` |
| Automatic epoca 3 | `18f0299d923b2ac4-524c` |
| B | `18f029b7c19d4ff8-524c` |
| C1 | `18f029d3635e3238-524c` |
| C2 | `18f029f39210486c-524c` |
| Cold Start | `18f02a849afab390-4f44` |
| Gateway | `18f02ab4590d48c8-5114` |

Oggi **nessuna di queste catture è eliminabile dal cleanup**, e non esiste retention automatica. Se le dipendenze irrisolte venissero risolte in futuro, tale impedimento potrebbe cessare. Intervento minimo: Protect esplicito dei nove ID con il percorso già disponibile, poi verifica della persistenza. È un'azione sui metadati dell'archivio, **non richiede una modifica al codice**. È stata lasciata all'operazione successiva perché l'audit autorizza soltanto lettura dei dati reali.

Budget globale e riserva sono policy applicative, non quote del filesystem. Il ledger è campionato e il writer controlla freshness e margini; scritture esterne concorrenti possono consumare spazio. Il budget non autorizza cancellazioni automatiche. Il limite sessione e la rotazione dei segmenti non sono stati modificati.

Inventario completo: [storage reale read-only](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/storage-real-readonly.json).

## 7. Regressioni e confronto con la baseline

Comando: `scripts/Build.ps1 -Test -Examples -Bench`, target e TEMP/TMP esclusivi dell'audit. Esecuzione **2026-12-11T11:13:48.3958996+01:00–2026-12-11T11:19:29.1649521+01:00**.

| Controllo | Esito attuale | Confronto |
| --- | --- | --- |
| `cargo fmt -- --check` | **PASS** | Nessun file riformattato |
| `cargo check --locked --all-targets` | **PASS** | Baseline preservata |
| `cargo test --locked --features test-sources -- --test-threads=1` | **415 PASS, 0 failed, 0 ignored** | Stesso totale della consegna, inclusi i 393 precedenti e 22 aggiunti nella v7.3 |
| Clippy `--all-targets --all-features -- -D warnings` | **PASS** | Nessuna soppressione aggiunta |
| Release ordinaria ed esempi | **PASS** | Target isolato; release ordinaria senza test-sources, Build ID atteso |
| Benchmark | **7 PASS** | intelligence, intelligence_allocations, recording, sources, parser, gateway, storage |
| Replay storici normalizzati/raw | **41 PASS** | Intera `analysis` identica alla baseline v7.3, **zero esclusioni o tolleranze** |
| Replay reali precedenti | **7 PASS** | Intera analisi e dati fisici confrontabili identici alla baseline v7.3 |
| Nove nuove catture reali v7.3 | **9 PASS** | Replay completo, footer/ID/conteggi corretti, intera analisi uguale al proprio run originale |
| Export reali selezionati | **6 PASS** | Analisi integrale uguale al run, finalizzati e associati al proprio ID |
| Supplemento nativo isolato | **11 PASS / 1 BLOCKED** | Backend pubblico invariato, fixture SDK 10 e archivi sintetici |

I **57 confronti replay** sono 41 storici + 7 reali precedenti + 9 nuovi reali. Non tutti i file contengono raw UDP: `reparse-udp` è ripetuto dove previsto nella matrice originale; non viene rivendicato su catture Swofty-only. Baseline, comando, output e differenze sono registrati per ogni caso in [replay-results.json](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/replay-results.json).

La consegna precedente confrontava versioni diverse consentendo soltanto `/algorithm_version`. Questo audit confronta **la medesima v7.3** e non consente neppure tale differenza. Preserva così la catena di evidenza precedente, senza aggiornare golden, Config di riferimento o snapshot per ottenere il verde. Non significa certificare comportamenti mai osservati in gioco.

La suite corrente include controlli di Manual/Automatic, Stop/hotkey con UDP/Swofty/Mixed anche senza nuovi frame e in pausa, sospensione stessa chiave, nuovi epoch/sessione, provider restart, code piene/disconnesse, target Stop obsoleto, drain/rotazione, export corretto dopo due catture, errori I/O, storage e ABI Live SDK 7/9/10. Le fixture SDK 10 positive e i layout/versioni non supportati negativi passano; i sei report reali osservano SDK 10.

Limitazione nota, confermata senza omissioni: la CLI replay lascia `capture_identity.source_epoch_start/end=null`, mentre il run originale conserva 0, 1, 2, 3 o 5. È metadato esterno a `analysis`; i frame, i contesti e le finestre acquisizione conservano le epoche. Tutti i nove scostamenti sono riportati esplicitamente nei verdetti, non trattati come uguaglianza completa del JSON report. Nessun file è stato riscritto per completarli.

### Benchmark: risultati e portata

| Metrica rappresentativa | Consegna v7.3 | Audit attuale |
| --- | ---: | ---: |
| Engine, ns/frame medi | 794,0 | 807,3 |
| Heap engine 801 frame, picco richiesto Rust | 174.939 B | 174.939 B |
| Recorder singolo segmento, write medio | 21,246 ms | 23,795 ms |
| Recorder rotazione forzata, write medio | 181,841 ms | 207,623 ms |
| Sessione lunga simulata, write medio | 446,860 ms | 481,900 ms |
| Catalogo sintetico 20 catture, scan medio | 18,943 ms | 19,394 ms |
| Guard ledger, ns medi | 26,973 | 26,970 |

Stop sintetico fino a Saved verificato: **11,660 / 11,872 / 10,564 ms** nei tre run; parser **49,31 ns/pacchetto**; gateway sintetico locale 15.000 datagrammi, **0 output errors**. Log completo con medie e distribuzioni, allocazioni e replay: [full-build.log](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/full-build.log). Confronto precedente: [benchmark v7.3](RIE_V7_3_BENCHMARK_REPORT.md).

Il carico desktop, la cache e l'attività dei processi dell'utente non erano controllati. I tempi più alti di rotazione sono riportati, senza dedurne causalità o una regressione prestazionale dimostrata. I benchmark sono controlli sintetici funzionali; **FPS, latenza ottica ed endurance reale non sono misurati**. La scansione dell'archivio reale attuale ha 28 gruppi contro i 19 della consegna: 227,368 ms contro 144,072 ms non è un confronto a parità di input.

## 8. Problemi, severità e riproducibilità

| ID audit | Severità / classificazione | Riproducibilità ed effetto | Intervento minimo |
| --- | --- | --- | --- |
| AUD-01 | **P2 operativo**, conservazione nuove evidenze | Scan reale ripetibile: nove ID privi di protezione persistente; attualmente non eliminabili per JSON irrisolti. Nessuna cancellazione automatica o difetto di lock dimostrato | Protect dei nove ID e verifica dopo riapertura; metadati, nessun hotfix codice |
| AUD-02 | **Informativo**, contratto selezione sorgente | UDP stale con EA trattenuto e Live fresco riproduce Pending; arresto dei nuovi frame analitici EA, HUD ancora Swofty | Nessun fix automatico; seguire confine/Reset documentato. Nuovo requisito separato solo se cambia il contratto desiderato |
| AUD-03 | **P3 diagnostico noto** | Epoche start/end null nella CaptureIdentity replay, conservate nei frame e nel run | Conservare run/acquisition e timeline insieme al replay. Miglioria metadati eventuale, fuori audit |
| AUD-04 | **Limite di recupero I/O**, errore indotto atteso | Manifest bloccato: Error/complete=false e dati conservati, ma replay gruppo interrotto per conteggi obsoleti | Recupero esplicito su copia, nessuna ricostruzione sopra l'originale. Nessuna evidenza che riguardi le nove catture reali complete |
| AUD-05 | **BLOCKED ambiente** | Creazione symlink negata, Windows 1314; junction reale passa | Ripetere solo il caso symlink in ambiente già autorizzato; non cambiare privilegi di questo host |

Nessun P0/P1 nuovo dimostrato nei percorsi esaminati. I `LapNumberMismatch` di C1/C2 sono rifiuti espliciti di fusione e non vengono promossi a bug o eliminati dalle evidenze. Tutte le sei analisi hanno `eligible_laps=0`: il successo recorder non certifica giri ammessi, riferimenti confermati o idoneità al coaching.

## 9. Recuperabilità, conservazione e sicurezza

Le **nove catture reali v7.3 sono complete e rigiocabili**, senza errori di analisi/registrazione o perdite recorder. **Non richiedono recupero**. Manifest, run, diagnostica, segmenti e report devono restare insieme. Il Test 4 originale v7.2 resta conservato e locked; l'app già chiusa non impedisce l'analisi dei dati salvati.

Prima di scrivere questo report e l'aggiornamento documentale, sono stati ricontrollati **679 file originali**, inclusi archivio, dataset storici, sorgenti, release, launcher, configurazione utente e protezioni. **SHA-256, dimensioni, mtime e identità fisiche tutti invariati**, così come i 129 input compilati, HEAD e branch. Evidenza: [preservation-before-report.json](../.cache/rie-v7-3-final-audit-20261211-e4c31f11/preservation-before-report.json).

Le sole modifiche documentali intenzionali dell'audit sono questo report e l'aggiunta dello stato audit a `docs/PROJECT_STATUS.md`, con contenuto storico preservato e impronte registrate nella verifica finale. Script, log, eseguibili di test e dati sintetici sono nuovi sotto la directory dedicata. Il [gate JSON della consegna](RIE_V7_3_VALIDATION_GATE.json) resta uno snapshot storico non riscritto: il suo `real_validation_v7_3=NOT_TESTED` descrive la consegna precedente; lo stato aggiornato e parziale è documentato qui e in `audit-results.json`.

Nessuna registrazione reale eliminata, spostata, rinominata, troncata o sovrascritta; nessuna configurazione attiva, porta o mapping modificati; nessun commit/push; nessuna Fase 2 o v7.4 implementata. Le cancellazioni autorizzate hanno riguardato soltanto file sintetici creati espressamente per Test D. Nessun accesso alla memoria dei processi, injection o controllo di gioco.

## 10. Test mancanti, rischi residui e gate finale

La decisione usa [RIE_V7_3_VALIDATION_GATE.json](RIE_V7_3_VALIDATION_GATE.json), [protocollo reale v7.3](RIE_V7_3_REAL_WORLD_TEST_PLAN.md) e i criteri reali ancora aperti del [gate di stabilizzazione](RIE_STABILIZATION_GATE.json), in particolare criteri 7–8.

| Condizione | Stato alla fine dell'audit |
| --- | --- |
| Baseline, integrità, build, regressioni locali | **PASS** |
| Stop reale Automatic e Manual senza UDP | **PASS** nei casi A/B/Cold Start |
| Due catture UDP/Mixed ed export indipendenti | **PASS** |
| Cold Start Live/Official SDK 10 | **PASS**; UDP della stessa prova **NOT TESTED**, gateway assente |
| Gateway abilitato durante sessione | **PASS** nel file e nei log disponibili |
| Nessun riavvio Automatic stessa chiave | **PASS nel tratto osservato**, casi locali estesi PASS |
| Riarmo reale su nuova sessione autentica senza Reset e hotkey reale | **NOT TESTED / evidenza insufficiente**; cambi epoca osservati, Stop soltanto Ui |
| Test D backend e archivi sintetici | **PASS applicabile**, symlink **BLOCKED**; crash hardware e percorso dialoghi GUI **NOT TESTED** |
| Conservazione dati reali correnti | Invariati e oggi non eliminabili; **protezione persistente dei nove nuovi ID da completare** |
| Pause/flashback nel contesto d'uso reale, modalità/piste modificate, online/traffico | Non chiusi da queste catture; prove reali indipendenti residue |
| Endurance, impatto FPS e latenza ottica | **NOT TESTED** |
| Input confermati e annotati indipendentemente per coach | **BLOCKED** dal gate analitico esistente; nessun giro eligible nelle sei analisi selezionate |

**CONDITIONAL PASS** significa: esito positivo dell'audit recorder/storage nella release e nei casi misurati, con limiti e condizioni espliciti. **Non significa gate Fase 1 superato.** Le prove mancanti e i limiti del filesystem non sono convertiti in PASS dai test sintetici verdi.

Minimo seguito necessario:

1. **Metadati:** proteggere esplicitamente i nove nuovi ID reali, riaprire normalmente e verificare la persistenza. Non eliminare JSON storici per aggirare il blocco del cleanup.
2. **Nuova evidenza reale mirata:** Automatic Swofty senza UDP, Stop, attesa nella stessa sessione e durante pausa/riconnessione, ingresso autentico in nuova sessione senza Reset, nuovo ID e Stop con hotkey. Conservare journal con `Origin::Hotkey`, report ed osservazione delle azioni. Completare anche le ripetizioni B previste nel protocollo.
3. **Evidenza storage/ambiente:** caso symlink su host con privilegio già disponibile; verifica guidata dei dialoghi conferma/rifiuto su archivio sacrificabile, quando richiesta. Crash, disconnessione fisica o filesystem diversi richiedono test dedicati, non un esperimento sui dati reali.
4. **Gate complessivo:** completare i protocolli reali residui di stabilizzazione e annotazione indipendente prima di autorizzare la Fase 2. Una sessione breve di salvataggio non sostituisce endurance, online o misure prestazionali.

**Nessun hotfix minimo al codice è giustificato dalle evidenze attuali.** I punti 1–2 richiedono protezione/metadati e osservazioni reali, non modifiche ad ammissione dei giri, tolleranze Mixed o lifecycle del recorder. Un eventuale nuovo difetto deve avere riproduzione, journal e file integri prima di una correzione separata.

## Appendice — possibile v7.4 Multi-Drive Recording & Archive Management, solo progetto

Proposta da discutere dopo le funzionalità principali; **nessuna implementazione o migrazione avviata**.

- **Active NVMe:** writer e rotazione continuano sull'unità attiva. Budget, riserva e stato del volume sono distinti da quelli dell'archivio HDD. Registrazioni attive o in verifica non vengono trasferite.
- **Worker trasferimento:** job fuori dai thread UI/UDP/telemetria, coda e concorrenza limitate. Seleziona un gruppo completo tramite Capture ID, manifest, segmenti e sidecar, acquisisce lease/identità e copia in staging sul volume di destinazione.
- **Integrità prima della rimozione:** confronta elenco, dimensioni e hash robusti per file, verifica manifest/identità e replay, sincronizza i dati e pubblica uno stato definitivo sul volume di destinazione. Copia tra volumi non è un rename atomico. La rimozione dell'originale è un'operazione separata e consentita soltanto dopo verifica durevole, rivalidazione delle protezioni e secondo policy/consenso espliciti.
- **Protezione e identità:** Capture ID stabile dopo trasferimento; catalogo distingue ID logico da repliche e stato di migrazione. Trasporta anche protezioni add-only e provenienza. Dataset protetto non diventa eliminabile perché compare una seconda copia, né la copia verificata autorizza implicitamente a rimuovere l'origine protetta.
- **HDD scollegato o pieno:** job sospeso/errore esplicito, origine NVMe conservata, nessun falso completamento e nessuna cancellazione per liberare spazio. Ripresa idempotente verifica le parti esistenti; staging incompleto non è una cattura archiviata valida. NVMe pieno segue l'attuale Stop sicuro/Error, senza affidarsi alla disponibilità futura dell'HDD.
- **Migrazione storica:** inventario read-only, dry run con selezione e conflitti, prima copia su destinazione nuova, confronto completo e log per gruppo; nessuna riscrittura dei dati o rigenerazione dei manifest sopra gli originali. Dati senza manifest o con metadati ambigui restano conservati fino a risoluzione esplicita.
- **Criteri prima di abilitare rimozioni:** interruzione in ogni fase, riavvio e ripresa, disco assente/pieno, destinazione modificata, ID duplicati, protezioni concorrenti, reparse/traversal, checksum errato, perdita dello staging e assenza di doppio delete. Prevedere rollback di catalogo e audit trail senza alterare input storici.

Il redesign completo della UI rimane successivo alle funzionalità principali. Una prima interfaccia deve mostrare origine, destinazione, ID, protezione, progresso e verifica, senza nascondere le condizioni che impediscono la rimozione.
