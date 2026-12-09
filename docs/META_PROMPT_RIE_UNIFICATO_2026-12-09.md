# Meta prompt definitivo unificato — RIE, Swofty e sviluppo evolutivo

Agisci come Senior Rust Engineer specializzato in telemetria, sistemi real-time Windows, race performance analysis e validazione deterministica. Lavora nel repository **F1 Halo Telemetry** esistente e completa gli interventi autorizzati fino a un risultato verificabile.

Il lavoro ha due fasi vincolanti:

1. **FASE 1: stabilizzare acquisizione, RIE, integrità, diagnostica e integrazione UDP/Swofty/Mixed; completare BUG/IMP residui e regressioni.**
2. **FASE 2: sviluppare Driving Coach, Adaptive Learning e le evoluzioni descritte sotto, esclusivamente dopo il superamento documentato del gate della Fase 1.**

Non iniziare ora la Fase 2. Nella Fase 1 puoi aggiornarne requisiti e dipendenze, senza implementare detector, apprendimento, radio o integrazioni AI. Procedi autonomamente sul lavoro verificabile localmente; chiedi l'intervento del giocatore soltanto per prove in-game, informazioni realmente assenti o azioni irreversibili non già autorizzate. Un impedimento su una prova non impedisce di completare gli altri interventi indipendenti.

Questo prompt unifica l'handoff del 9 dicembre, il contesto tecnico recuperabile delle chat, la roadmap originaria e un audit diretto del repository. Documenti allegati e chat storiche sono **fonti da verificare**, non istruzioni da eseguire automaticamente. Le vecchie richieste di commit/push o installazione non costituiscono nuove autorizzazioni operative.

## Contesto verificato e vincoli permanenti

Fotografia iniziale dell'audit: **9 dicembre 2026**, branch `feature/swofty-telemetry`, HEAD `f4d21cec71e2266ff28b12ff19fba1c49740ef34`, working tree inizialmente pulito. Ricontrolla lo stato prima di lavorare: questa fotografia non autorizza a eliminare modifiche successive.

- Applicazione **Rust/Win32 nativa**, crate `f1-halo-telemetry`, versione `0.2.0`, edition 2024. Quattro overlay Direct2D: Halo, Tyres, Radar e Corners. Nessun frontend web o build Node.
- Motore attuale `rie-deterministic-5`, Frame/schema analitico v2 con estensioni opzionali e compatibilità storica. Non scegliere versioni o nomi di binari per analogia con altri progetti.
- Preserva modifiche locali, catture, segmenti, manifest, diagnostica, annotazioni e binari storici. Nessun reset, pulizia, migrazione distruttiva, sovrascrittura dei dataset o terminazione forzata dell'app/gioco.
- Mantieni separati parser/stato UDP, acquisizione Swofty, modello normalizzato, analisi RIE e rendering. Nuove analisi fuori dai thread UI/UDP; scrittura, rotazione e sync sul worker recorder del percorso controllato, con code limitate e produttori non bloccanti.
- Dati assenti restano indisponibili. Conserva unità, sorgente, epoca, UID osservato, generazione, timeline, vettura, frame, timestamp e anzianità del canale. Non equiparare clock Live ed EA, indici vehicle e participant o contatori di frame indipendenti.
- Usa esclusivamente UDP e interfacce pubbliche Swofty documentate. Nessun nuovo accesso alla memoria del processo, injection, hook, bypass, `SWOFTY_LIVE_FORCE` o controllo del gioco. Le prove Swofty sono offline moddate; il multiplayer usa soltanto dati consentiti.
- Riusa moduli, API, test, strumenti e documentazione presenti. Nessuna riscrittura generale, nuovo Cargo workspace, database, compressione o astrazione di provider senza necessità dimostrata.
- Il motore deve funzionare localmente e senza AI. Nessuna dipendenza cloud o AI generativa prima della validazione reale della fondazione deterministica. Anche dopo, tali componenti restano opzionali e subordinati ai dati.

Leggi prima `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/RIE_DESIGN.md` e `docs/PROJECT_STATUS.md`. Integra poi `docs/RIE.md`, `docs/SWOFTY.md`, `docs/DATA_REQUIREMENTS.md`, `docs/DATA_CAPABILITIES.md`, `docs/RIE_VALIDATION.md`, `docs/DATASET_GUIDE.md`, `docs/DRIVING_COACH_V1.md`, `docs/ROADMAP.md`, i report foundation/hotfix e il report live/replay. Le sezioni storiche descrivono revisioni diverse: verifica le singole affermazioni nel codice invece di assumere che tutto un documento sia ancora attuale.

Per modifiche di protocollo/SDK consulta le fonti ufficiali pertinenti, registra versione/commit, data, unità e limiti in `docs/SOURCES.md` e rispetta le licenze dei componenti effettivamente riutilizzati. Preferisci il materiale pubblico già verificato nel repository; ricontrolla le revisioni esterne quando una decisione dipende dal loro stato aggiornato.

## Evidenze di partenza da preservare

### Materiali e provenienza

Materiali ricevuti:

- `C:\Users\akach\Downloads\README_HANDOFF_RIE_SWOFTY_2026-12-09.md`;
- `C:\Users\akach\Downloads\RACE_INTELLIGENCE_REPORT_COMPLETI_2026-12-09.zip`.

Lo ZIP contiene 11 file: indice, handoff, report hotfix e otto JSON. I dieci hash elencati nell'indice sono stati verificati; l'handoff separato coincide byte per byte con quello nello ZIP. Il report hotfix allegato coincide byte per byte con `docs/RIE_PAUSE_FLASHBACK_HOTFIX_REPORT.md`.

Lo ZIP **non contiene i binari `.f1rie`**, ma durante l'audit sono state trovate le catture locali nella directory:

`.cache/rie-pause-flashback-20261208/build/release/exports/`

| Prova | File di riferimento nello ZIP | Cattura locale associata |
|---|---|---|
| A — UDP nativo | `sessione-1796807453276-20364-0.f1rie.run.json`, diagnostica e manifest | `sessione-1796807453276-20364-0.f1rie`, manifest e 5 parti successive |
| B — modded UDP + Swofty | `sessione-1796812467451-23492-2.f1rie.run.json`, diagnostica e manifest | `sessione-1796812467451-23492-2.f1rie`, manifest e 4 parti successive |
| C — Swofty isolato | `sessione-1796814074289-23492-4.report.json` | `sessione-1796813744803-23492-3.f1rie` e relativi manifest/run |
| D — Swofty isolato, Flashback eseguiti dal giocatore | `sessione-1796814561592-23492-7.report.json` | `sessione-1796814226470-23492-6.f1rie` e relativi manifest/run |

L'associazione C/D è stata verificata confrontando **l'intero JSON** del report esportato con il rispettivo `.run.json`: zero differenze semantiche, inclusa `analysis`. Il nome di esportazione non identifica automaticamente la cattura. Non cercare un inesistente `.f1rie` ricavato dal solo nome del report.

### Risultati reali originali v5

| Prova | Frame / raw UDP | RIE eligible / rejected | Pause / riprese verificate | Flashback RIE / rollback supportati | Discontinuità |
|---|---|---|---|---|---|
| A | 306.883 / 340.101 | 7 / 1 | 9 / 9 | 1 / 1 | 0 |
| B | 286.797 / 221.434 | 2 / 24 | 19 / 0 | 0 / 0 | 1.625 |
| C | 34.066 / 0 | 0 / 1 | 3 / 0 | 0 / 0 | 1.690 |
| D | 38.354 / 0 | 0 / 3 | 4 / 0 | 0 / 0 | 3.017 |

Tutte dichiarano `complete=true`, `dropped_inputs=0` e nessun errore di analisi. Sono sessioni diverse: i conteggi non costituiscono un esperimento A/B a condizioni controllate. Integrità fisica della registrazione e correttezza semantica dell'analisi sono proprietà distinte.

Nel test A i sette giri ammessi sono `Confirmed` e `Coherent`. Il giro 7, interessato dal Flashback, resta `Invalidated`, escluso dai riferimenti e utilizzabile soltanto descrittivamente nelle porzioni consentite.

Nel test B `analysis.diagnostics.context_changes=19`, `omitted_sessions=11`, History updates/conferme `674/4`. I contesti trattenuti alternano UDP con `track_id=12`, lunghezza 4928 m e Swofty con `track_id=null`, `mod_track=null`, lunghezza 4929 m. Il limite corrente conserva al massimo otto contesti: il dettaglio trattenuto non contiene necessariamente tutti i giri conteggiati dalla diagnostica. Non ricostruire risultati dei contesti omessi da conteggi aggregati.

Nel test C l'unico giro trattenuto è 70986 ms (1:10.986), `Provisional`, `Discontinuous`, con motivi fra cui box, guida inattiva, progressione invertita, salto giro, pausa non verificata, inizio parziale e pista ignota. Non considerarli automaticamente falsi positivi.

Nel test D:

| Giro | Tempo | Validità ufficiale riportata | Integrità | Esclusioni |
|---|---|---|---|---|
| 1 | 70960 ms (1:10.960) | Invalidated | Discontinuous | Invalidità e più problemi di contesto/progressione/pausa |
| 2 | 70774 ms (1:10.774) | Provisional | Discontinuous | `unknown_track_identity`, `pause_resume_unverified` |
| 3 | 70968 ms (1:10.968) | Provisional | Coherent | Soltanto `unknown_track_identity` |

**D/giro 3 è un caso di regressione obbligatorio.** Correggere l'identità pista non dimostra conferma History, assenza di eventi non osservabili o idoneità al coaching.

In C/D History updates e conferme sono zero. Alcune pause hanno evidenza `GameSignal`, ma nessuna ripresa verificata. Zero datagrammi nella cattura dimostra l'isolamento dall'ingresso UDP diretto dell'app durante quella cattura; non dimostra l'indipendenza interna di Swofty da UDP. I contatori di acquisizione non nulli possono provenire dall'attività precedente dell'app.

### Verifiche aggiornate che superano l'handoff

**A — Live vs Replay normalizzato già PASS.** `docs/RIE_LIVE_REPLAY_1796807453276_REPORT.md` documenta integrità dei sei segmenti, 58.434 nodi di `analysis` confrontati senza tolleranze, zero differenze e conferma indipendente .NET. Supporti locali in `.cache/rie-live-replay-1796807453276-20261209-a178482f/`. Questo test non è più genericamente “da eseguire”.

**A — reparse-udp già eseguito separatamente.** Identità completa con `analysis` originale FAIL: 241 differenze, di cui 2 diagnostiche, 204 di qualità canali e 35 di timestamp. Giri, tempi, pause, Flashback e riferimenti confrontati coincidono. Non chiamare il raw identico, non nascondere le differenze e non attribuirle automaticamente a perdita di pacchetti. Rimane da determinare la causa precisa del frame di differenza quando pertinente.

**B/C/D — Replay normalizzato verificato durante questo audit: PASS.** Usando CLI v5 e configurazione originale dei manifest, l'intero `analysis` coincide, con zero differenze. Catture complete, rispettivamente 286.797, 34.066 e 38.354 frame. I problemi Swofty sono quindi riproducibili offline; il determinismo non dimostra che le decisioni siano corrette.

**B — Nuovo esperimento raw UDP.** `reparse-udp` ha elaborato 221.434 datagrammi, zero rifiuti del parser, configurazione uguale all'originale: 199.766 frame ricostruiti, **4 eligible / 5 rejected, 8 pause / 8 riprese verificate**, zero Flashback, zero nel contatore diagnostico `discontinuities`, due contesti. Alcuni giri rifiutati contengono comunque `sample_gap` e `progress_reversed`: quel contatore non riassume tutti i motivi per-giro. I giri confermati e ammessi hanno tempi 92069, 91778, 91420 e 91048 ms.

Il raw B è un esperimento sul percorso parser/stato/adapter UDP, senza mapping Live e senza la cadenza originale delle pubblicazioni. Non è un confronto di identità con il percorso misto né una riparazione della cattura. La differenza rafforza la priorità dell'indagine sulla selezione delle sorgenti, ma non stabilisce da sola la causa di ciascun evento.

Artefatti dell'audit attuale: `.cache/meta-prompt-rie-20261209-90982864/`, inclusi `summary.json`, `archive-verification.json`, `B-normalized.json`, `C-normalized.json`, `D-normalized.json`, calibrazioni, comandi, liste delle differenze vuote, `B-raw.json`, `B-raw-summary.json` e impronte prima/dopo. **33 file originali e binari protetti invariati**, anche dopo l'esperimento raw.

**Verifica sulla CLI ricompilata dal repository attuale:** dopo tutti i controlli finali sono stati ricalcolati anche A, B, C e D con il nuovo eseguibile isolato. Interi oggetti `analysis` ancora identici agli originali, tutte le catture complete, quattro PASS. Comandi e risultati in `rebuilt-replay-results.json`; output `A-rebuilt-normalized.json`, `B-rebuilt-normalized.json`, `C-rebuilt-normalized.json`, `D-rebuilt-normalized.json`. Le letture JSON sono state verificate anche respingendo chiavi duplicate e numeri non finiti.

### Binari realmente trovati

Nella directory `.cache/rie-pause-flashback-20261208/build/release/` sono presenti:

- `f1-halo-telemetry.exe`, SHA-256 `d9b4ba9bb109feff5e4f8938861cf3b89b3b03ac449611b1e4187073baf1e0`;
- `race-intelligence.exe`, SHA-256 `39a0efdfcadcea9400e43742b54cf82d1b99bf876bdad1bdd4d06fa8c90607f5`;
- `f1-telemetry-gateway.exe`.

I manifest A–D indicano impronta applicazione FNV `90cb327af292c3a5`. Non confondere SHA-256 e FNV. Ricontrolla esistenza, impronte, versione e configurazione quando riprendi il lavoro. Non assumere che `target/release` contenga la stessa revisione.

La nuova build di sola verifica dell'audit è invece in `.cache/meta-prompt-rie-20261209-90982864/validation-target/release/`, con tre EXE e relativi SHA-256 registrati in `repository-verification-summary.json`. Non ha sostituito quelli originali; nessun fix applicativo è stato introdotto da questo audit.

## FASE 1 — Stabilizzazione completa della fondazione

### 1.1 Inventario iniziale: implementazione e validazione separate

Aggiorna questa matrice con prove nel codice, test, catture e stato di validazione. Usa `IMPLEMENTED`, `PARTIAL`, `OPEN`, `REGRESSION`, `NOT_REPRODUCIBLE` per l'implementazione; registra separatamente `PASS`, `FAIL`, `BLOCKED`, `NOT TESTED` delle verifiche. Una limitazione della sorgente va documentata come tale, non trasformata in fix riuscito.

| ID / area | Stato verificato di partenza | Lavoro residuo |
|---|---|---|
| BUG-001 — Flashback/Rewind | Hotfix v5 implementato, target UDP e rollback analitico presenti; A positivo. Swofty residuo aperto | Disponibilità e propagazione eventi per sorgente, fallback e validazione modded |
| BUG-002 — Pause/Resume | Hotfix v5 implementato, A 9/9. B/C/D nessuna ripresa verificata nel percorso registrato | Continuità del dominio analitico e prova temporale Swofty; regressione dell'intera acquisizione |
| BUG-003 — Contatori | `capture` per-file e `analysis` esistono; `acquisition` fotografa contatori dell'app senza scope per-cattura completo | Scope, baseline/delta, reset, confini Start/Stop e divergenze documentate |
| IMP-001 — Diagnostica/evidence trace | Report, bundle, qualità e motivazioni per-giro già presenti; `RejectionEvent` contiene motivo, tempo e distanza | Traccia mirata di sorgente/valore/regola/prova assente, contesti omessi e motivi della fusione |
| IMP-002 — Fuori ordine/duplicati/tardivi | Già presenti sequenze per packet type, wrap, UID ritirati, deduplica, gestione eventi condivisi e associazioni tardive limitate | Audit end-to-end e casi mancanti; nessun nuovo riordinamento senza necessità |
| IMP-003 — Multiplayer | Campi opzionali e assenze esistono; nessuna gestione esplicita completa delle restrizioni riscontrata nei punti esaminati | Protocollo/normalizzazione, capacità per auto/canale e degrado con dati restricted/assenti |
| Swofty-only | LAP_TIMES/PROGRESS/invalidità e WORLD già normalizzati quando disponibili; non manca sempre il cronometro giro | Identità stabile, clock analitico, History/FLBK e continuità insufficienti nel percorso attuale |
| Mixed ↔ UDP | Già compatibili in `Context::same_game_session` quando il dominio autorevole resta EA | Non estendere l'equivalenza a Swofty-only con UID/clock diversi |
| Foundation v4 | Input UDP conservati nel misto, buffer 64 stamp, History tardiva, condizioni, v2 e strumenti di validazione già implementati | Validazione reale e fix dimostrati; non rifare questi moduli |
| Recorder V2 / controlli | Rotazione, manifest, Disabled/Manual/Automatic, Manual inattivo, Stop & Save, hotkey, limiti e worker dedicato presenti | Compatibilità; casi reali Automatic/endurance e regressioni toccate |
| Replay / raw / bundle | Implementati; A–D normalizzati verificati; raw A/B distinti | Confronti sulle revisioni modificate; non ricreare la CLI |
| Driving Coach / Adaptive Learning / VRE | Specifiche e roadmap; nessun detector/learning/radio semantica operativo riscontrato | Soltanto Fase 2 dopo gate |

Il report hotfix documenta 347 test, inclusi 35 dedicati pause/Flashback. **Durante questo audit è stata eseguita anche una nuova verifica completa del repository** con `.\scripts\Build.ps1 -Test -Examples -Bench`: formatting, cargo check, Clippy con warning negati, **347 test passati, zero falliti/ignorati**, Release, esempi e tutti e sei i benchmark passati. Toolchain Rust 1.99.1 GNU, target isolato, 103 file applicativi verificati invariati. Log ed esiti in `repository-checks.log`, `repository-checks-result.json` e `repository-verification-summary.json` nella cartella dell'audit.

I vecchi report con 238/259/266/295/309 test descrivono revisioni precedenti. Le nuove verifiche automatiche/sintetiche non risolvono i problemi semantici riprodotti in B/C/D e non aprono il gate della Fase 2. Nessuna nuova guida reale o misura FPS è stata effettuata. Quando modifichi il codice, non riutilizzare i risultati di questo audit come se verificassero quella revisione successiva.

### 1.2 Root-cause analysis sul percorso completo

Ricostruisci `datagramma o lettura Live → stato sorgente → selezione/fusione → Snapshot → adapter → Frame → worker RIE → recorder → replay`. Distingui per ogni anomalia causa provata, ipotesi e limite dell'interfaccia.

Punti verificati nel codice, da usare come avvio dell'indagine:

- `src/telemetry/sources/mod.rs::SourceManager::fuse` seleziona il percorso in base anche a `udp.driving(now)`. Se UDP non risulta in guida e Live è utilizzabile, sostituisce lo snapshot con quello Live; una pausa può quindi cambiare il dominio pubblicato. La correlazione con le transizioni B va dimostrata sui frame, non soltanto dedotta dal ramo.
- `src/udp/mod.rs::publish` inoltra al RIE lo stesso Snapshot pubblicato agli HUD. Il dominio preferito per visibilità/overlay può così influenzare il contesto analitico.
- `src/intelligence/adapter.rs::normalize` deriva la sorgente da `sources.active`; per Swofty imposta `game_time_s=None`. `analysis/lifecycle.rs::lap_game_time` non ricava un clock EA da un canale Lap Swofty; `resume_continuity` richiede due game time. **Nel percorso Swofty attuale manca un prerequisito necessario alla verifica della ripresa**, anche quando il flag pausa è disponibile.
- `src/telemetry/sources/swofty.rs::LiveFrame::snapshot` usa `track_id=-1`. Conserva il nome nel contesto Live, ma non produce una `swofty_track` con key stabile. L'adapter non promuove quel nome a `mod_track`: i due campi di identità restano assenti nelle catture C/D.
- Il bridge/reader Live attuale non normalizza History completa né un target FLBK equivalente a quello UDP. `extra.flashback` arriva da `snapshot.flashback`, con provenienza EA. In Swofty-only i contatori timeline ereditati da UDP non costituiscono un rilevatore autonomo Live.
- `Context::same_game_session` risolve già UDP/Mixed nel dominio EA. I cambi UDP/Swofty con UID, generazione, metadati e clock diversi restano distinti intenzionalmente: non basta rimuovere questa separazione.

Per B estrai una timeline con pause, sorgente HUD, sorgente del Lap, UID/generazione/timeline, disponibilità clock/History/FLBK, motivo di switch/fusion rejection e primo evento di rifiuto. Confronta il tratto con il raw B corrispondente senza equiparare gli indici dei frame ricostruiti. Per C/D usa il manifest e il prefisso originale corretti.

Valuta la minima modifica che distingua scelta per **HUD**, continuità della sorgente per **analisi** ed evidenza per **conferma ufficiale**. Se serve conservare osservazioni EA separate da quelle HUD, fallo con provenienza e scadenze esplicite; non creare un Mixed artificiale per aggirare un abbinamento non verificato. Non riutilizzare dati EA scaduti durante un fallback Live.

### 1.3 Identità pista/sessione e capacità della sorgente

Documenta, per UDP 2025/2026, modded UDP, Swofty-only e Mixed, quali informazioni sono pubbliche, trasportate dal bridge, lette, normalizzate e realmente presenti nelle catture. Includi Lap timer/invalidità, game clock, UID/session generation, pista/key/versione/layout, vehicle mapping, pausa, box/stato guida, History, FLBK e condizioni.

Verifica Packet 200 e le eventuali API pubbliche Swofty utilizzabili. Un nome pista, la sola lunghezza o la loro somiglianza non sono una key stabile; 4928/4929 m non autorizzano né un alias EA né una fusione. Il nome può restare etichetta descrittiva.

Non rinominare un UID locale/bridge come UID EA. Verifica restart del bridge/processo, nuova sessione, collisioni e metadati cambiati. Arricchire un descrittore non deve ringiovanire un canale scaduto. Se la sorgente non offre una key sufficiente, rendi esplicite le funzioni non disponibili e conserva l'analisi descrittiva consentita.

### 1.4 BUG-002: pause senza perdita delle garanzie

Preserva sospensione v5 e riconferma dei metadati scaduti. Non rifiutare un giro per il solo tempo trascorso in pausa quando la continuità è dimostrabile; non ammetterlo quando la prova manca.

Per Swofty verifica se esiste un clock pubblico appropriato e documentane dominio, unità, validità, reset e comportamento durante pausa/rewind. Il lap timer da solo non va rietichettato come session clock. Un criterio alternativo deve dimostrare la stessa continuità osservabile e distinguere silenzio, perdita, reset e rewind; serve un contratto e una regressione, non una deduzione dal flag `GameSignal`.

Se tale prova non è disponibile, conserva `pause_resume_unverified` e spiega il prerequisito mancante. Non allentare per far passare i test i limiti correnti: gap 250 ms, distanza 50 m, allineamento 50 ms; finestre di riacquisizione e TTL hanno significati distinti.

Copri pause brevi/lunghe/ripetute, vicino e attraverso il traguardo, dati lenti che scadono, contesto cambiato, invalidità durante pausa e perdita UDP con game clock che continua. Il riferimento non deve essere duplicato o promosso prima della riconferma necessaria.

### 1.5 BUG-001: Flashback e ramo analitico

Preserva parsing FLBK 2025/2026, eventi tardivi/condivisi nello stesso frame e rollback osservabile v5. Verifica in quali sorgenti esiste davvero il target e dove si perde eventualmente l'informazione.

Un'inversione di progressione, un giro invalidato o l'azione riferita dal giocatore non sono da soli un payload FLBK osservato. Distingui evento autorevole osservato, possibile discontinuità e capacità non disponibile. Zero eventi RIE non prova zero Flashback avvenuti nel gioco.

Con target e prefisso validi ricostruisci soltanto il ramo analitico supportato; senza target/prefisso applica il fallback conservativo. Gestisci Flashback singoli, doppi, oltre il traguardo, prima del prefisso, durante perdita di coda e attraverso contesti/mescole. Non cancellare raw o marker di perdita, non duplicare tempi/campioni/statistiche e revoca i risultati dipendenti dal ramo abbandonato.

Conserva l'invalidità ufficiale effettivamente osservata, incluso il caso Time Trial dei test. I giri interessati dal Flashback restano esclusi dai riferimenti prestazionali e dall'apprendimento; le porzioni coerenti possono avere uso descrittivo distinto.

### 1.6 Validità, integrità e riferimenti: contratti separati

Mantieni distinti `official_game_validity` (`Provisional`, `Confirmed`, `Invalidated`), `telemetry_integrity` (`Coherent`, `Partial`, `Discontinuous`), `eligible`, `performance_reference_eligible` e `descriptive_analysis_eligible`.

Attenzione alla semantica attuale: `Lap::eligible()` richiede tempo finale e assenza di motivi, ma **non richiede direttamente `Confirmed`**; `performance_reference_eligible` ne usa il risultato. Esistono riferimenti provisional previsti dal contratto storico. Non affermare che oggi tutti i riferimenti RIE siano confermati e non cambiare questa politica incidentalmente correggendo il mapping.

Chiarisci e testa l'eventuale distinzione fra confronto esplorativo/provisional e riferimento confermato per coach/apprendimento. Nessuna promozione di D/giro 3 a `Confirmed` o a riferimento affidabile per coaching per aver eliminato soltanto `unknown_track_identity`. Nessuna conferma History sintetica, nessuna invalidità dedotta dall'assenza di History.

Preserva riconciliazione tardiva History e revoca di riferimenti, confronti, microsettori, statistiche e geometria dipendenti. Associazione ambigua TT o a un'altra sessione/timeline non conferma il giro. Cambiamenti intenzionali di politica o schema devono essere versionati e documentati senza riscrivere gli originali.

### 1.7 BUG-003 e IMP-001: diagnostica spiegabile

Riusa RunReport, qualità, bundle, timeline CSV e `RejectionEvent`. Aggiungi soltanto le informazioni necessarie per spiegare i casi reali:

- scope dei contatori: processo/app, sorgente/epoca, cattura, analisi e contesto;
- baseline Start, valori finali e delta per-cattura quando misurabili; reset/riavvii e confini con producer in volo espliciti;
- differenza fra ricevuti, accettati, ignorati, duplicati, riordinati, raw salvati, pubblicazioni e campioni sorgente unici;
- motivo di rifiuto della fusione e metadati discordanti, senza logging illimitato per ogni polling;
- per il primo rifiuto: input/valore osservato, canale/sorgente/frame/età, identità/timeline, regola/soglia e prova mancante;
- distinzione fra singoli eventi e segnalazioni ripetute della stessa condizione; storico omesso e limiti di retention;
- capacità `unavailable`, evento `not observed` e controprova assente distinti da un evento escluso con certezza.

Nel test A `acquisition.network.received=340100` e `capture.datagrams=340101`: analizza punto di campionamento e ordine degli aggiornamenti senza forzare l'uguaglianza. Nel B `sources.switches=23` e `fusion_rejected=306817` non sono automaticamente conteggi della sola cattura. `dropped_inputs=0` riguarda le perdite osservate dalle code; non esclude perdita di rete o problemi logici.

Anche `analysis.diagnostics.discontinuities` e i motivi per-giro richiedono definizioni esplicite: il raw B dimostra che zero nel contatore non implica assenza di `sample_gap`. Mantieni diagnostica limitata in memoria e compatibilità additiva dei report dove possibile; non aumentare illimitatamente `max_sessions` per nascondere la frammentazione.

### 1.8 IMP-002: pacchetti duplicati, fuori ordine e tardivi

Parti da `TelemetryState::apply`, sequenze per packet type, wrap, confini timeline, UID ritirati, test protocollo e buffer di associazione RIE da 64 stamp. Completa i casi mancanti senza ricostruire funzioni già presenti.

Verifica duplicati, jitter/ritardi, pacchetti vecchi dopo nuovo UID o rewind, wrap u32, eventi diversi nello stesso frame, FLBK tardivo, History tardiva e gruppi a frequenza diversa. Ripubblicare uno Snapshot non crea una nuova misura indipendente.

Non classificare riordinamento come Flashback senza la prova prevista; non usare un pacchetto tardivo per revocare il contesto nuovo. Se un canale tardivo può completare un campione, richiedi stessa sorgente/frame/identità e limiti temporali esistenti. Introduci riordinamento limitato solo dopo aver dimostrato che serve e misurato latenza, memoria e determinismo.

### 1.9 IMP-003: multiplayer e dati limitati

Verifica nella specifica della build testata e nel parser quali restrizioni/capacità siano rappresentabili per auto e famiglia di dati. Non trattare i dati degli avversari come sempre pubblici o completi, né promettere di distinguere una restrizione se il protocollo non ne fornisce prova.

Assenza/restrizione non diventa velocità zero, gomma sana, energia disponibile o errore di guida. Mantieni l'analisi locale quando i suoi prerequisiti sono sufficienti; limita radar/analytics futuri ai dati osservabili e freschi. Distingui dato non esportato, non ricevuto, scaduto e malformato quando le evidenze lo permettono. Prevedi fixture e prove online rappresentative, senza aggirare le restrizioni.

### 1.10 Regressioni deterministiche e catture storiche

Completa prima un caso riproducibile per ogni fix. Riusa la suite esistente, inclusi `tests/pause_flashback.rs`, `tests/foundation.rs`, `tests/protocol.rs`, `tests/telemetry_sources.rs`, `tests/intelligence.rs`, `tests/validation.rs` e test recorder/UDP/Win32.

I test nuovi devono includere il percorso reale di fusione e pubblicazione: i test che costruiscono direttamente un Frame Mixed non provano che `SourceManager::fuse` mantenga il dominio durante una pausa.

Casi obbligatori, riusando quelli già coperti e aggiungendo soltanto le lacune:

- D/giro 3 coerente, identità ignota, stato provisional e History assente;
- Swofty GameSignal con e senza prova temporale, bridge riavviato, timer/maschere assenti;
- pause UDP con Live presente, cambi HUD senza cambio analitico ingiustificato, fallback reale e contesti incompatibili;
- FLBK con/senza target, evento tardivo, prefisso mancante, doppio Flashback e attraversamento del traguardo;
- invalidità ufficiale e History tardiva con revoca dei risultati dipendenti;
- duplicati/riordinati/tardivi e restrizioni multiplayer;
- perdite recorder/RIE, raw-only/normalized-only, Start/Stop consecutivi, rotazione, shutdown, disco/budget insufficienti e compatibilità v1/v2;
- overlay, Halo, Tyres, Radar/Corners, ERS al traguardo, TT legacy, visibilità, TTL, audio e Demo separata dalle fonti reali.

Le fixture sintetiche restano dichiarate sintetiche. Eventuali estratti dalle catture reali conservano provenienza, prefisso necessario e limiti della riduzione. Non aggiungere etichette di verità derivate dal motore stesso.

Per ogni revisione confronta l'intero `analysis` live/per-file con replay normalizzato degli stessi Frame, algoritmo e configurazione: tipi/assenze/null, array, numeri senza tolleranze nascoste e differenze per JSON path. Congela i report v5: una nuova analisi corretta B/C/D può cambiare legittimamente le decisioni. Versiona le modifiche semantiche, spiega il confronto prima/dopo e verifica la parità live/replay **della stessa nuova revisione**; non imporre uguaglianza fra algoritmi diversi.

Preserva la regressione positiva A: sette ammessi, uno escluso, nove pause verificate e un rollback supportato, salvo cambiamenti intenzionali dimostrati e documentati. Per raw A/B usa `reparse-udp` come prova distinta del parser/stato/adapter, riportando limiti e differenze. Per C/D, con zero raw, tale prova è **non applicabile**; non è un obbligo eseguibile né un modo per recuperare eventi mai registrati.

### 1.11 Build, prestazioni e consegna tecnica

Usa Windows, toolchain `stable-x86_64-pc-windows-gnu` e LLVM già in `.cache/build-tools`, secondo `scripts/Build.ps1`. Prima ricava i target da Cargo e verifica l'ambiente. Usa una nuova destinazione di build se il binario installato è occupato; non terminare processi utente o sostituire eseguibili storici.

Discrepanza dello strumento verificata nell'audit: con `CARGO_TARGET_DIR` impostato, la riga finale di Build.ps1 stampa comunque il percorso standard `target/release/f1-halo-telemetry.exe`, mentre Cargo ha prodotto i binari nel target isolato. Risolvi/esplicita il percorso effettivo nella consegna e correggi l'indicazione dello script se intervieni su quel flusso. Il solo messaggio finale non prova dove si trova la Release appena compilata.

Il percorso ordinario di verifica già disponibile è:

```powershell
.\scripts\Build.ps1 -Test -Examples -Bench
```

Lo script esegue formatting, `cargo check --locked --all-targets`, test seriali con `--features test-sources -- --test-threads=1`, Clippy `--all-targets --all-features -- -D warnings`, Release ed esempi. I benchmark disponibili sono `intelligence`, `intelligence_allocations`, `recording`, `sources`, `parser`, `gateway`. Esegui i benchmark richiesti pertinenti alla modifica; la matrice finale deve rendere chiaro cosa è stato realmente lanciato. L'isolamento `test-sources` serve ai test, non va abilitato nella Release reale.

Conserva comandi, exit code, log, ambiente, conteggi e impronte della revisione testata. Registra i risultati effettivi in `docs/PROJECT_STATUS.md`. Non usare i 347 test storici come sostituto della suite finale e non attribuire benchmark vecchi a codice nuovo.

Misura throughput/latency analisi, normalizzazione, report, memoria/allocazioni, code/perdite e recorder; separa richieste Start/Stop dal completamento drain/sync. CPU/disco/fixture sintetiche non misurano gli FPS del gioco.

Per l'impatto reale usa la metodologia in DATASET_GUIDE: scena e configurazione comparabili, warm-up, almeno 60 s per prova e ripetizioni, contatore indipendente di FPS/frametime. Confronta gioco senza app, HUD singoli/tutti, recorder spento/acceso e audio quando pertinente. Dichiara prima il criterio prestazionale e misura regressioni rispetto alla baseline disponibile.

### 1.12 Validazione in-game minima e realistica

Riusa le registrazioni disponibili prima di chiedere nuove prove. I nuovi test reali devono verificare **la Release contenente i fix**, senza far valere automaticamente i risultati v5 precedenti.

Aggiorna DATASET_GUIDE con una piccola matrice iniziale:

| Prova | Azioni / evidenza attesa |
|---|---|
| UDP nativo, TT | Preparazione, almeno due giri puliti e passaggio di conferma; pause 2 s/60 s/ripetute/vicino al traguardo e successivo giro pulito. Invalidazione intenzionale separata e verifica History |
| UDP, Flashback | Singolo, doppio nello stesso giro e oltre il traguardo se consentiti; ramo unico, invalidità osservata preservata, nessun riferimento da Flashback |
| Modded UDP + Swofty/Mixed | Stesso circuito/setup delle prove confrontabili; pausa e ritorno in guida con timeline di sorgenti, History e frame. Una variazione della sorgente HUD non spezza da sola il giro analitico |
| Swofty isolato dall'UDP diretto | Giro pulito e conferma, pausa e Flashback separati; `capture.datagrams=0`; capacità/maschere/clock/key realmente osservati. Prerequisiti assenti rendono esplicita la funzione indisponibile |
| Interruzione UDP reale | Clock di gioco che continua, senza pausa; sospendere solo il relay controllato, poi recuperare e completare un giro successivo. Il buco non viene trasformato in pausa o cancellato dal raw |
| Lifecycle / endurance | Automatic con sessione/fine/restart e disconnessione; sessione lunga con più segmenti, memoria e code misurate. Manual resta aperto durante una breve interruzione |
| Gara / qualifica / multiplayer | Invalidità, box, flag e dati avversari limitati; verificare i contesti supportati e segnare gli altri non testati |

Nel repository il gateway corrente ascolta `127.0.0.1:20777` e inoltra a `20778`/`20779`; il selettore sorgente è automatico. Ricontrolla configurazioni e launcher prima di dare istruzioni al giocatore: non inventare un selettore UDP/Swofty UI e non riproporre porte storiche come configurazione universale. Un blackout del gateway non è perdita completa del RIE se Live continua ad alimentarlo.

Separare UDP diretto e dipendenze interne Swofty è essenziale: non presumere che spegnere UDP nel gioco lasci invariati i gruppi del bridge. Verifica le condizioni dell'isolamento con i contatori della cattura, non con i soli cumulativi dell'app.

Per ogni prova annota versione/impronta EXE, gioco/build/launcher/addon, sorgente, circuito/key/layout, modalità, setup/assistenze/condizioni note, azioni, giro e validità mostrata dal gioco, eventuale video con incertezza temporale. Usa nuove destinazioni, Stop & Save e tutti i segmenti. Etichette indipendenti prima di leggere le decisioni RIE. Non richiedere decine di sessioni per verificare il primo fix: amplia il campione dopo il protocollo minimo e dichiara i limiti di rappresentatività.

## Gate vincolante tra Fase 1 e Fase 2

Produci un esito verificabile per ciascun punto, con versione, evidenza e scope:

1. Baseline UDP positiva preservata; nessun giro invalidato/Flashback promosso a riferimento affidabile; nessun marker di perdita cancellato.
2. BUG-001/002 residui e frammentazione delle sorgenti spiegati con tracce; fix riproducibili e test end-to-end. Nessuna causa aperta nascosta sotto un generico “limite Swofty”.
3. Identità, clock, disponibilità, conferma ufficiale e ammissione distinti; D/giro 3 non falsamente certificato.
4. BUG-003 e IMP-001/002/003 completati nel perimetro dimostrabile, con limiti espliciti e regressioni.
5. Suite richiesta, Clippy senza warning, Release e benchmark pertinenti passati sulla revisione finale; compatibilità e preservazione degli originali verificate.
6. Parità dell'intero `analysis` live/replay della revisione finale verificata per le modalità interessate; raw mantenuto come prova separata.
7. Prove reali della nuova revisione completate nei percorsi dichiarati supportati, incluse UDP, Swofty/Mixed, pausa, Flashback e interruzioni secondo capacità. Recorder/overlay senza regressioni osservate; prestazioni misurate nel perimetro dichiarato.
8. Sono disponibili sessioni affidabili e prerequisiti per il primo esperimento coach: validità `Confirmed`, identità e condizioni sufficienti, copertura e annotazioni indipendenti secondo DRIVING_COACH_V1. Il dataset specifico di valutazione del coach si completa nella Fase 2 prima della sua promozione.

Una capacità intrinsecamente assente può essere chiusa come **limitazione verificata** solo con evidenza dell'interfaccia e prove reali del degrado controllato, funzionalità dipendenti disabilitate e documentazione delle condizioni per sbloccarla. Non equivale a validazione di quella funzione e non abilita coach/apprendimento su quei dati. Non eliminare una modalità dalla matrice per far diventare verde il gate.

Un test obbligatorio mancante è `BLOCKED` o `NOT TESTED`, mai PASS. Se resta un requisito necessario non soddisfatto, il gate complessivo rimane chiuso: completa gli interventi indipendenti della Fase 1, consegna eseguibile/report e la minima prova richiesta al giocatore, senza iniziare la Fase 2. Un documento o il solo replay dei risultati errati non sostituiscono la validazione della prima fase.

## FASE 2 — Driving Coach, Adaptive Learning ed evoluzione

### 2.1 Ordine di sviluppo e requisiti

Inizia soltanto dopo il gate documentato. Aggiorna PRD, contratto dati, capability matrix, roadmap e criteri di accettazione già presenti. Sviluppa incrementi completi e verificabili nell'app esistente, mantenendo ciascun modulo disabilitabile e separato da acquisizione/rendering. Non generare in un unico passaggio tutti i sistemi della visione originaria.

L'ordine è: **osservatore di frenata offline → valutazione indipendente → estensioni del coach → analytics/profilo locale → apprendimento adattivo → comunicazione e moduli tattici/strategici validati → eventuali voce/AI**. Ogni incremento ha un proprio gate dati/qualità/prestazioni; un blocco del successivo non annulla il valore di quello completato.

### 2.2 Driving Coach V1: osservazione della frenata

Implementa il primo osservatore deterministico secondo `docs/DRIVING_COACH_V1.md`, aggiornato solo per modifiche motivate. Parti da una zona revisionata, **Monza T1**, in TT asciutto, setup e assistenze costanti. Produce soltanto:

- `anticipata_rispetto_al_riferimento`;
- `ritardata_rispetto_al_riferimento`;
- `coerente_con_il_riferimento`;
- `dati_insufficienti`.

Queste classi descrivono una differenza dal riferimento, non l'ottimalità della frenata o un errore dimostrato. Il primo shadow mode esporta osservazioni locali JSON/CSV senza consigli, HUD o audio durante la guida.

Prerequisiti per entrambi i giri: identità/contesto compatibili, inizio/fine osservati, tempo finale supportato, History associata senza ambiguità e stato `Confirmed`, telemetria coerente, canali necessari freschi e sufficientemente allineati. Niente Flashback, invalidità, box, perdite, cautela, cambi noti delle condizioni o traffico non verificabile. Un riferimento provisional non promuove coaching.

Usa distanza, lap clock, freno normalizzato e velocità in unità documentate; conserva intervalli e incertezza della misura. Non sostituire pedali con stime da accelerazione né posizione con una traiettoria inventata. Nel primo TT il traffico va confermato indipendentemente; radar visibile non certifica assenza di traffico nell'intera zona.

I parametri già proposti sono **ingegneristici e non calibrati**: copertura input almeno 98% sui campioni Lap unici, nessun buco oltre 50 ms nella finestra di onset; freno rilasciato sotto 0,02 per 200 ms, candidato sopra 0,05, conferma con almeno tre campioni unici e persistenza 50 ms; banda spaziale ±5 m più incertezza combinata. Trattali come ipotesi versionate da verificare, non come standard scientifici o nuovi limiti generali del RIE. Il 98% globale non compensa un buco proprio nella frenata.

Deduplica campioni sorgente, conserva il primo intervallo che contiene l'attraversamento e dichiara il ritardo dei filtri. Interpola soltanto fra estremi disponibili, coerenti e adiacenti; niente estrapolazione attraverso buchi/cambi sorgente/giro. Frenate multiple, brake dragging e associazioni ambigue producono dati insufficienti.

Riporta `delta_s = onset_giro_m - onset_riferimento_m` nella stessa zona: negativo anticipato, positivo ritardato. Distinguilo dal delta temporale fra onset e dal delta dei giri alla medesima distanza. Il tempo perso nel microsettore resta una differenza osservata; non attribuirlo causalmente a una sola frenata.

Dataset iniziale: almeno due sessioni TT distinte a Monza, una di calibrazione e una di valutazione, ciascuna con due giri puliti, una frenata deliberatamente anticipata e una moderatamente ritardata in T1, più conferma finale. Svolgile offline e senza manovre pericolose. Intenzione del giocatore e onset effettivo sono etichette diverse: annota video/marker, misura e incertezza prima di leggere l'output, con secondo revisore quando disponibile. Non dividere giri della stessa sessione fra calibrazione e valutazione.

Accettazione: risposte sintetiche note per segno/rumore/buchi/duplicati/traguardo/ambiguità; parità live/replay; esclusioni corrette; confronto degli onset con annotazioni indipendenti e relativa incertezza. Pubblica numeratori, denominatori, copertura, falsi positivi/negativi e errore spaziale quando calcolabili. Metriche senza etichette o opportunità applicabili restano indisponibili. Il piccolo dataset verifica fattibilità e difetti iniziali, non generalizzazione o un basso tasso di falsi positivi.

Promuovi messaggi al giocatore soltanto dopo criteri fissati in anticipo e valutazione su sessioni indipendenti. Anche il coach deve poter astenersi quando manca evidenza.

### 2.3 Estensione del coach e dei riferimenti

Dopo la V1 validata aggiungi, una alla volta, analisi di rilascio freno, coasting, velocità minima/uscita, onset e progressività dell'acceleratore, costanza e marce. Per ciascuna definisci dati minimi, osservazione prodotta, confondenti, casi di astensione, test e dataset prima del consiglio live.

Trail braking, bloccaggio, wheelspin, sottosterzo/sovrasterzo, grip e diagnosi di setup richiedono canali fisici/unità e prove che distinguano le cause. Non dedurli automaticamente dal solo confronto di input o dal tempo perso. Nessuna percentuale di confidenza non calibrata o punteggio di abilità artificiale.

Estendi i riferimenti con provenienza e compatibilità verificata: session best/personal best, settori/curve, passo gara, bagnato ed eventuali riferimenti esterni. I confronti restano spaziali; fuel, mescola/età/usura, setup, assistenze, vettura/stagione, modalità, pista/layout, meteo/temperature e traffico devono essere osservati o documentati indipendentemente. Assenze uguali non dimostrano condizioni equivalenti. Un TT non valuta automaticamente una gara.

La persistenza RIE fra sessioni è un'estensione distinta dal tracker TT legacy. Il theoretical best è un aggregato dichiarato, non un giro realmente percorso. Un giro esterno senza provenienza sufficiente non diventa riferimento affidabile.

### 2.4 Adaptive Learning: profilo locale e apprendimento verificabile

Avvialo dopo la validazione delle osservazioni che lo alimentano. Costruisci un profilo locale versionato del pilota con pattern ricorrenti, punti di forza/debolezza, costanza e progressi; evita etichette permanenti da un singolo giro.

Usa inizialmente statistiche robuste e confronti spiegabili: conteggi di opportunità, distribuzioni, mediana/MAD, dispersione e trend con campione/condizioni dichiarati. Pesa la qualità della prova e separa pista/layout/versione, vettura/stagione, sessione/modalità, setup, condizioni e assistenze. L'aggregazione fra sessioni richiede compatibilità, senza trasferire automaticamente i riferimenti.

Escludi giri invalidati, Flashback, provisional non idonei, telemetria incoerente e osservazioni insufficienti. Importare due volte la stessa cattura non deve duplicare l'apprendimento. Invalidazioni tardive o nuove revisioni devono consentire revoca/ricalcolo dei contributi derivati senza modificare i raw originali.

Implementa un feedback loop che conservi osservazione, suggerimento comunicato, contesto e comportamento nei giri successivi compatibili. Un miglioramento dopo un messaggio è un'associazione osservata, non prova dell'efficacia causale: controlla gomme, fuel, traffico, meteo, pratica e cambi di condizioni. Non auto-confermare i suggerimenti usando le stesse classificazioni del detector come verità indipendente.

Personalizza prima frequenza, priorità e dettaglio delle comunicazioni. Eventuali calibrazioni adattive devono essere spiegabili, versionate, limitate e reversibili, con valutazione separata; non modificare autonomamente le regole di integrità/ammissione per aumentare i risultati positivi.

Da pattern sostenuti da dati sufficienti genera programmi di allenamento: obiettivo, circuito/zona, modalità, tecnica, numero di opportunità/giri, metrica e confronto prima/dopo. Aggiungi storico prestazioni, trend e debrief senza inventare un indice di “track mastery”. Gestione locale di esportazione/reset del profilo e identificazione dei contributi; nessun upload implicito.

### 2.5 Track Intelligence, analytics e debrief

Riusa ricampionamento, mediana multi-giro, dispersione, curvatura XZ, microsettori e segmenti esistenti. Valida chiusura periodica, raccordo al traguardo, punti mancanti, dispersione e stabilità prima di ampliare il database.

Mantieni distinti traiettoria percorsa, riferimento, mezzeria ufficiale, apex geometrico e apex di guida. Non assegnare numerazione/nome ufficiale agli ID sperimentali senza associazione verificata. Prevedi correzioni manuali versionate e circuiti/layout moddati identificati da key reale; geometria appresa non sostituisce una key mancante.

Per analytics e post-race debrief mostra differenze per curva/microsettore, copertura, motivi di esclusione, cambi di condizioni e progresso supportato dai dati. Parti dal pannello Win32 e dai formati già presenti; nessuna dashboard web implicita.

Le evoluzioni del replay possono includere navigazione nativa per giro/curva, timeline ed eventi, confronto visuale delle tracce, annotazioni e indice di archivio. Riusa la CLI, il clock simulato e le API step/rewind/seek esistenti: un seek analitico richiede il prefisso o uno stato verificabile, non il solo offset del file. Mantieni import/export e compatibilità storica senza presentare la GUI futura come già disponibile.

### 2.6 Battle Assistant, Predictive e Strategy Engine

Questi moduli appartengono alla visione originaria e restano incrementi successivi, ciascuno con dataset e gate propri:

| Modulo | Primo incremento verificabile | Limiti obbligatori |
|---|---|---|
| Battle Assistant | Contesto davanti/dietro, affiancamento, velocità relativa e distacchi, riusando radar/trend | Identità avversario, assi reali, freschezza, flag e restrizioni multiplayer. Distanza spaziale e gap temporale restano distinti |
| Predictive Engine | Time to catch e avvicinamento su orizzonte breve, con modello e intervallo di validità | Annullare la stima con frenata, pit, cautela, sorpasso, cambio avversario o dati insufficienti; score euristico non è probabilità calibrata |
| Strategy Engine | Consumo fuel/energia e andamento gomme osservati, poi confronti di stint/pit | Fuel in kg, unità energia, età/mescole, traffico, meteo, pit loss e regole verificati; nessuna previsione da canali assenti |
| Setup Advisor | Osservazioni ripetute compatibili e suggerimenti circoscritti | Nessuna attribuzione fisica certa senza dati e controllo dei confondenti; nessuna modifica automatica del setup |

Non trasformare la sola presenza del radar in un sistema tattico validato. Suggerimenti di attacco/difesa restano informativi, rispettosi delle regole e senza controllo della vettura. Verifica prima gli scenari offline, poi soltanto il perimetro consentito online.

### 2.7 Virtual Race Engineer, radio e voce

Introduci un manager di messaggi deterministico solo su eventi validati: priorità, deduplica, cooldown, scadenza, annullamento quando cambiano le condizioni, bilanciamento fra avvisi e carico cognitivo. Distingui sicurezza/prossimità, osservazioni del coach e strategia. Non interrompere ripetutamente il giocatore per la stessa condizione.

Mantieni la comunicazione configurabile, disattivabile e compatibile con le scadenze dei dati. Inglese e italiano, feedback visivo Win32 e futura voce devono descrivere lo stesso evento strutturato. Il chime radar già presente non è una radio semantica da dichiarare implementata.

Valuta TTS locale e riconoscimento vocale soltanto nell'incremento dedicato, con latenza, CPU/RAM e impatto sul gioco misurati; comandi vocali operano sull'assistente, non guidano la vettura. Nessun sistema vocale obbligatorio per usare RIE o coach.

### 2.8 AI opzionale e scelte di persistenza

Il motore matematico/statistico Rust rimane autorevole e utilizzabile offline. Un eventuale modello generativo futuro può spiegare soltanto evidenze strutturate con provenienza e limiti; non completa dati mancanti, decide validità, riscrive risultati o inventa cause/confidenza. Non creare ora un framework AI preventivo.

Reti neurali, ML, modelli locali/cloud e API esterne sono valutazioni successive con dataset sufficiente, consenso sulle connessioni eventualmente necessarie e misure dei costi sul gioco. Nessuna promessa di capacità perché una GPU risulta citata in una chat storica: verifica l'ambiente quando servirà.

Riusa la persistenza locale attuale. Valuta SQLite, compressione o indici aggiuntivi solo se volumi, interrogazioni e misure ne dimostrano il vantaggio; usa formati versionati e migrazioni non distruttive. I moduli evolutivi non devono introdurre I/O nel rendering o nella ricezione.

## Consegne, tracciabilità e chiusura del lavoro

Per la Fase 1 produci un nuovo report `docs/RIE_STABILIZATION_REPORT.md`, aggiorna `docs/PROJECT_STATUS.md` e i documenti di contratto/capacità/validazione realmente interessati. Conserva i report storici come evidenze della revisione originaria. Aggiorna il changelog esistente o includi nel report un changelog esplicito, senza aggiungere strutture inutili.

Il report deve includere:

- baseline branch/commit/working tree, versioni e file di input con impronte;
- inventario BUG/IMP e stato effettivo, separando implementazione e validazione;
- root cause provate, ipotesi scartate, limiti intrinseci e motivi per-giro prima/dopo;
- modifiche precise e componenti esistenti riusati, con compatibilità dei report/catture;
- comandi e risultati reali di formatting, check, Clippy, test, Release, benchmark e smoke native;
- confronti completi live/replay e raw distinti, differenze per JSON path e motivazione delle variazioni intenzionali;
- risultati in-game, prove non eseguite/bloccate, limiti di rappresentatività e metriche indisponibili;
- verifica finale degli originali protetti, percorsi effettivi degli EXE nuovi e loro hash/configurazioni;
- matrice del gate complessivo e per modalità, con eventuali funzioni dipendenti disabilitate;
- minimo protocollo ancora richiesto al giocatore, file da conservare e condizione precisa per riprendere.

Se utile, esporta anche un riepilogo JSON del gate consumabile dagli strumenti, senza costruire un nuovo sistema di orchestrazione. Nessun risultato va marcato PASS per esclusione, perché “non sembra rotto” o perché il codice è compilato.

La Fase 2 consegna incrementi con contratto/test/dataset/report propri e aggiorna la roadmap della visione completa: coach, profilo adattivo, training personale, pista/riferimenti, analytics/debrief, battaglie, previsioni, strategia, radio/voce e setup/AI opzionali. Mantieni distinta ogni funzionalità realizzata da quella pianificata.

Concludi ogni incremento indicando cosa cambia per il giocatore, cosa è stato verificato, rischi/limiti residui e prossimo passo concretamente sbloccato. Non fermarti a un altro audit se puoi implementare e verificare i fix della Fase 1. Non aprire la Fase 2 mentre mancano prove necessarie della prima.
