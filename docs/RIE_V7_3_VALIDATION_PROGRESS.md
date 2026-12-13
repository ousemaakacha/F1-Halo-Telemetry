# RIE v7.3 — Validation Progress

Data: **12 dicembre 2026**, fuso **Europe/Rome**.

**Manual + Hotkey: PASS. Protezioni persistenti dei due nuovi ID: PASS. Validation Gate complessivo: CLOSED. Fase 2: CLOSED e non autorizzata.**

Questo aggiornamento chiude il test reale Manual richiesto: primo Start dalla UI, seconda cattura avviata con hotkey da Saved, salvataggi ed export corretti. Non amplia il PASS ai requisiti analitici o ai test reali non eseguiti. Gli audit e gli snapshot storici rimangono immutati.

## 1. Baseline e metodo

- Algoritmo **`rie-deterministic-7.3`**, build attesa e osservata **`rie-07bcea3df586-0.2.0-a50540438087317f-release`**, schema 2, release senza `test_sources`.
- SHA-256 dei tre binari ufficiali identici al [gate v7.3](RIE_V7_3_VALIDATION_GATE.json); **129 input compilati invariati** rispetto alla revisione già testata.
- HEAD del repository `691550be6d34d6c21c53fbc9779201acbc003b9f`. La release validata conserva il proprio Build ID precedente: nessuna ricompilazione o sostituzione del binario.
- Due analisi replay complete e due timeline offline, usando la CLI release esistente. Uguaglianza dell'intero oggetto `analysis`, senza tolleranze numeriche o esclusioni di campi.
- Due inventari read-only da processi CLI distinti, con rilettura del registro persistente dal disco. Nessun Protect, anteprima o Delete inviato contro l'archivio reale.
- Prima delle attività: impronte di **561 file originali**, inclusi archivio, sorgenti, configurazione, release e documenti storici. Output nuovi soltanto in `.cache/rie-v7-3-validation-progress-20261212-4576/` e nei due documenti autorizzati.

Non sono stati rieseguiti Cargo, build o benchmark. I risultati storici **415 test / 57 replay / 7 benchmark PASS**, e i tre replay PID 1944 del post-audit, restano attribuiti alle rispettive esecuzioni. I nuovi replay di questo aggiornamento sono **due**, per **12.732 frame**.

Evidenze: [risultati strutturati](../.cache/rie-v7-3-validation-progress-20261212-4576/validation-evidence.json), [comandi ed esiti](../.cache/rie-v7-3-validation-progress-20261212-4576/commands.json), [baseline di preservazione](../.cache/rie-v7-3-validation-progress-20261212-4576/before.json).

## 2. Manual + Hotkey — evidenze reali

| Proprietà | Prima cattura | Seconda cattura |
| --- | --- | --- |
| Report | [sessione-1797073374390-4576-1.report.json](../exports/sessione-1797073374390-4576-1.report.json) | [sessione-1797073438738-4576-3.report.json](../exports/sessione-1797073438738-4576-3.report.json) |
| File cattura | `sessione-1797073270764-4576-0.f1rie` | `sessione-1797073390018-4576-2.f1rie` |
| Capture ID | `18f07c9e542c94bc-11e0` | `18f07cba18174208-11e0` |
| Recorder applicato / processo | Manual / 4576 | Manual / 4576 |
| Start | **Ui, Command ID 3** | **Hotkey, Command ID 6, richiesto da Saved** |
| Stop | Ui, Command ID 4 | Ui, Command ID 7 |
| Frame / UDP / input persi | **7.340 / 0 / 0** | **5.392 / 0 / 0** |
| Complete / integrity verified | **true / true** | **true / true** |
| Segmenti / byte del segmento | 1 / 18.189.333 B | 1 / 13.498.690 B |
| Stop fino alla presa in carico | **6,492 ms** | **6,920 ms** |
| Stop fino a Saved verificato | **99,978 ms** | **82,343 ms** |
| Export finalizzato / ID corretto | **true / sì** | **true / sì** |
| Intera analysis export = run = replay | **PASS** | **PASS** |

Build di recorder, analisi ed esportatore corretta per entrambi. Manifest, run, diagnostica, report e footer replay concordano su ID e conteggi. Errori di registrazione e analisi assenti. Entrambi i report mostrano Swofty/`SwoftyLimited`, UDP Missing, Live e Official Ready, SDK Live **10**. Lo zero UDP è coerente con questo test Swofty-only e non certifica il percorso UDP.

### Verifiche richieste

| Requisito | Riscontro / esito |
| --- | --- |
| 1. Modalità Manual in entrambe | **PASS**: configurazione acquisizione dei manifest e modalità applicata nel journal |
| 2. Primo Start dalla UI | **PASS**: richiesta Ui #3 e `Capture opened` associato al primo ID |
| 3. Secondo Start Hotkey dopo Saved | **PASS**: richiesta Hotkey #6 con `phase=Saved`, seguita dall'apertura del secondo ID |
| 4. Fasi di Stop e salvataggio | **PASS**: per #4 e #7, requested/enqueued/worker_received/accepted, Draining, Finalizing, Verifying, completed/Saved |
| 5. Capture ID distinti e associati agli export | **PASS**: nessun ID o file fisico condiviso fra i gruppi; export finalizzati per il proprio ID |
| 6. Nessun Reset acquisition fra le catture | **PASS nel processo osservato**: epoca 0 in tutti i frame e nelle finestre dei due run; identità della sessione conservata |
| 7. Completezza, verifica e perdite | **PASS**: complete=true, integrity_verified=true, dropped_inputs=0; replay completi |
| 8. Replay deterministici | **PASS**: intera analisi e footer di ciascun file uguali al proprio run originale |
| 9. Nessun riavvio indesiderato o contaminazione | **PASS nel campione**: esattamente due richieste Start, Ui #3 e Hotkey #6; nessuno Start Lifecycle; due gruppi separati e replay indipendenti |

### Saved e nuovo Start: cronologia

Il journal del secondo export conserva integralmente quello del primo; **0 eventi omessi** in entrambi. La sequenza decisiva, sul clock RIE del processo 4576, è:

| Evento | Timestamp `us` | Fase / origine |
| --- | ---: | --- |
| Primo Stop #4 richiesto | 300.729.949 | Recording / Ui |
| Primo Draining | 300.736.452 | Draining / Ui |
| Primo Finalizing | 300.736.456 | Finalizing / Ui |
| Primo Verifying | 300.743.626 | Verifying / Ui |
| Primo Saved verificato | **300.829.927** | Saved / Ui |
| Secondo Start #6 richiesto | **354.073.746** | **Saved / Hotkey** |
| Seconda cattura aperta | 354.115.675 | Recording / Hotkey |
| Secondo Stop #7 richiesto | 400.489.751 | Recording / Ui |
| Secondo Draining | 400.496.678 | Draining / Ui |
| Secondo Finalizing | 400.496.682 | Finalizing / Ui |
| Secondo Verifying | 400.506.102 | Verifying / Ui |
| Secondo Saved verificato | **400.572.093** | Saved / Ui |

Il secondo Start viene richiesto **53,243819 s dopo il primo Saved**. Non è un accodamento prematuro durante Verifying. Il relativo evento requested contiene ancora il primo Capture ID, perché Saved seleziona la cattura precedente; l'evento `Capture opened` dello stesso Command ID 6 assegna il nuovo ID. Non viene interpretato come riuso della prima registrazione.

Entrambe le timeline hanno la stessa identità analitica Swofty: source epoch **0**, UID provider **`71334143298277`**, generation **`9223372036854775811`**, timeline 0, car 0. È quindi dimostrato il nuovo Start Manual nella stessa sessione analitica, con Capture ID indipendente. Il percorso Reset incrementa l'epoca ([Receiver::source](../src/udp/mod.rs)): nessun incremento compare fra le catture nello stesso processo. Non è richiesta una nuova sessione autentica per questa prova Manual.

Finestre recorder disgiunte: `234864853–300743603 us` e `354115660–400506066 us`. Le identità fisiche di tutti i file associati ai due ID sono disgiunte. Il processo ha esattamente due catture conservate e il journal mostra solo i due Start espliciti attesi. L'assenza di riavvii è riferita alle evidenze disponibili, non a ogni possibile futuro uso dell'applicazione.

## 3. Protezioni persistenti — inventario read-only

**PASS 2/2**, confermato da due istanze CLI indipendenti che rileggono il registro su disco:

| Capture ID | Esiste / complete / verified | `protected` | `protection_locked` | `deletion_block` |
| --- | --- | --- | --- | --- |
| `18f07c9e542c94bc-11e0` | sì / true / true | **true** | false | **`Protected dataset`** |
| `18f07cba18174208-11e0` | sì / true / true | **true** | false | **`Protected dataset`** |

`exports/.f1rie-protection.json` è valido, `schema_version=1`, **14 ID distinti**, inclusi entrambi i nuovi ID. SHA-256: `f958ef13a2b5e2d12b3ba09d8f9d73734346b501e7bd8eab23c2942db904bf72`. Il registro viene soltanto letto; nessuna modifica o riapertura forzata della GUI.

`protection_locked=false` distingue queste protezioni utente persistenti dai vincoli immutabili compiled. Non è un fallimento: `protected=true` e `Protected dataset` soddisfano la protezione richiesta senza affidarsi alle dipendenze JSON irrisolte.

Anche i tre ID PID 1944 segnalati come non protetti nel post-audit risultano ora protetti: `18f02d4d3adc810c-798`, `18f02d674b2b7b98-798`, `18f02d7869728770-798`, tutti con blocco `Protected dataset`. Questa azione eseguita dall'utente chiude quel rilievo operativo; non è stata applicata dall'agente.

Inventario attuale: **33 catture, 272 file**, **14.221.176.559 B** logici; **14.193.953.052 B protetti**, **0 B non protetti**, reclaimable **0 B**, nessun errore. File sconosciuti e altri metadati restano conservati e non vengono automaticamente associati o eliminati. Il catalogo applica il blocco protected senza effettuare un tentativo di Delete contro dati reali.

Evidenze: [inventario](../.cache/rie-v7-3-validation-progress-20261212-4576/inventory.json), [rilettura indipendente](../.cache/rie-v7-3-validation-progress-20261212-4576/inventory-fresh.json).

## 4. Anomalie e rischi residui

Nessuna nuova anomalia del recorder, dell'export o dell'isolamento è dimostrata nei due test. Restano distinti i limiti seguenti:

- Il primo file contiene due contesti analitici con la medesima identità e compound 8/16; il secondo ne contiene uno. Sono confini di metadati, non una contaminazione fra Capture ID. Il replay del solo secondo file ricostruisce esattamente il suo run.
- In entrambi i report **eligible_laps=0, rejected_laps=1**. Le ragioni osservate includono `unknown_track_identity`, copertura iniziale incompleta e, nella prima cattura, pit/non-driving/finish non confermato. Sono riportate integralmente nelle evidenze strutturate. Il PASS del recorder non certifica giri ammessi, validità ufficiale o riferimenti confermati.
- SwoftyLimited non fornisce qui identità pista stabile, clock EA, History o target Flashback necessari alle rispettive verifiche. La lunghezza pista osservata non sostituisce un'identità stabile. Nessun dato mancante viene ricostruito o dichiarato disponibile.
- La CLI replay mantiene la limitazione nota `CaptureIdentity.source_epoch_start/end=null`; i run e tutti i frame conservano invece epoca 0. La differenza è registrata fuori da `analysis`, che coincide integralmente. Non è stata corretta riscrivendo i file.
- `dropped_inputs=0` riguarda il recorder, non ogni possibile perdita non osservata a monte. I due file senza UDP non misurano qualità o perdita della rete EA.
- Durate brevi e assenza di errori nei file non certificano endurance, performance del gioco, comportamento sotto ogni errore I/O o crash hardware. Nessuna prova sintetica nuova o misura FPS è stata eseguita.

## 5. Avanzamento dei requisiti e Validation Gate

| Requisito | Stato aggiornato |
| --- | --- |
| Parte residua Manual del Test B: UI Start, Saved, Hotkey da inattivo, nuovo ID, Stop, export | **Conclusa / PASS** nei due file richiesti |
| Protezione persistente dei due nuovi ID | **Conclusa / PASS** |
| Protezione dei tre ID PID 1944, aperta nel post-audit | **Conclusa / PASS** al nuovo inventario |
| Stop Automatic/Hotkey, sospensione e riarmo su nuova sessione | Evidenze precedenti conservate, con attribuzione all'osservazione dell'utente dove prevista; nessuna nuova certificazione in questo test Manual |
| Due catture UDP/Mixed ed export, Cold Start Live/Official SDK 10 | Evidenze precedenti conservate; non rieseguite oggi |
| Hotkey ripetuta a Saved in Automatic / riconnessione breve del feed durante sospensione Automatic | **Non chiuse** da queste catture Manual |
| Pause/Flashback nel dominio analitico reale, interruzioni controllate, modalità/piste modificate, online/traffico | **Ancora aperti** per i protocolli residui |
| Identità, History e input confermati con annotazioni indipendenti per coach | **Ancora aperti / gate coach CLOSED** |
| Endurance reale, rotazione lunga e impatto FPS/frametime/latency | **NOT TESTED** dalle nuove evidenze |
| Percorso GUI di conferma/rifiuto cleanup su sintetici e symlink fisico | Evidenza nuova assente; limiti dell'audit conservati, incluso symlink **BLOCKED** Windows 1314 |
| Crash/power loss, hot unplug e filesystem diversi | Non certificati; nessuna prova su archivi reali |

La valutazione usa [audit finale](RIE_V7_3_FINAL_VALIDATION_AUDIT.md), [post-audit](RIE_V7_3_POST_AUDIT_UPDATE.md), [piano reale v7.3](RIE_V7_3_REAL_WORLD_TEST_PLAN.md), [gate di stabilizzazione](RIE_STABILIZATION_GATE.json), in particolare criteri **7–8**, e [protocollo reale residuo](DATASET_GUIDE.md).

**Validation Gate complessivo: CLOSED. Fase 2: CLOSED, non autorizzata.** I requisiti obbligatori reali e di annotazione non sono tutti soddisfatti. Non vengono modificati criteri, soglie di ammissione o snapshot storici per ottenere un PASS. Le nuove prove chiudono il comportamento Manual richiesto e le relative protezioni; non chiudono l'intera Fase 1.

## 6. Un solo prossimo test prioritario — V6-A UDP TT sulla release v7.3

**Prova consigliata: Time Trial su pista standard con UDP/Mixed, conferma dei giri e pause di 2 s e 60 s, Recorder Manual.** È il protocollo V6-A già previsto nel DATASET_GUIDE, eseguito sulla release v7.3 attesa. È prioritario perché i nuovi file sono Swofty-only e non verificano identità EA, clock e History: evidenze necessarie ai criteri analitici ancora aperti.

L'utente esegue un'unica sessione di test:

1. Verificare la build indicata sopra. Usare **Source AUTO e Recorder Manual applicato**, Time Trial su una pista standard, per esempio Canada, con il percorso UDP/gateway già configurato. Conservare porte e mapping esistenti. Prima di guidare, verificare UDP ricevuto e sorgente analitica Udp/Mixed; se rimane Swofty-only, annotare il problema e non classificare la prova come test UDP riuscito.
2. Annotare versione gioco/addon, pista/layout, vettura, setup, assistenze e condizioni. Preparare video o note temporali indipendenti del cronometro, numero giro e validità mostrati dal gioco, prima di leggere i risultati RIE.
3. Avviare una nuova cattura Manual e annotare il Capture ID. Completare **due giri puliti consecutivi** e il successivo passaggio necessario a osservare la conferma/History. Non usare Flashback in questo caso: resta una prova distinta del protocollo residuo.
4. Nella stessa cattura, effettuare una pausa di **2 s** e una di **60 s**, annotando entrata/uscita e giro. Ripetere la pausa breve vicino al traguardo come previsto dal protocollo, senza attraversarlo durante la pausa. Non usare Reset acquisition fra queste azioni. Annotare anche eventuale silenzio UDP e sorgenti HUD/analisi osservate.
5. Dopo le pause completare un ulteriore giro pulito. Separatamente dai giri puliti, nello stesso test, produrre un giro intenzionalmente invalidato e annotare la validità ufficiale/History. Non interpretare la sola assenza di eventi RIE come assenza di pause o invalidazioni nel gioco.
6. Usare Stop & Save, attendere Saved verificato, esportare e proteggere il nuovo ID. Conservare tutti i segmenti, manifest, run, diagnostica, report e note/video. Fornire il report e la sequenza annotata delle azioni.

Per la successiva valutazione serviranno raw UDP presenti, identità/clock/History effettivamente osservati, coerenza con tempi e validità del gioco, assenza di concatenazioni fra clock incompatibili e corretta esclusione dei dati insufficienti. Manual deve preservare la cattura durante la pausa lunga, senza false ripartenze. Silenzi e canali mancanti restano espliciti; un giro non viene promosso a confermato per far passare il test. Il successo di questa singola prova non aprirà da solo il gate globale.

## 7. Conservazione

Nessuna modifica Rust, UI, release, impostazione, registro o registrazione reale; nessuna build, cancellazione, migrazione, avvio di F1/Swofty, commit/push o sviluppo v7.4/Fase 2. Gli archivi storici restano integralmente conservati.

Le sole modifiche documentali autorizzate sono questo nuovo file e la sezione corrente di `docs/PROJECT_STATUS.md`. La cronologia dalla sezione «Recorder e storage RIE v7.3» in poi resta identica byte per byte; gli audit precedenti e i gate JSON rimangono invariati. Impronte e verifica finale: [preservation-after.json](../.cache/rie-v7-3-validation-progress-20261212-4576/preservation-after.json).
