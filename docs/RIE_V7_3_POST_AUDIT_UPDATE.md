# RIE v7.3 — Post-Audit Validation Update

Data: **11 dicembre 2026**, fuso **Europe/Rome**.

**Protezioni: PASS. Automatic + Hotkey: PASS nel test reale dichiarato e corroborato dagli artefatti. Validation Gate complessivo: CLOSED. Fase 2: CLOSED, non autorizzata.**

Questo aggiornamento integra [l'audit finale](RIE_V7_3_FINAL_VALIDATION_AUDIT.md), che rimane immutato. Non modifica gli snapshot storici del gate, il codice, la release, le protezioni o le registrazioni. L'autenticità delle azioni nel menu del gioco è attribuita espressamente all'osservazione dell'utente; il report software non viene presentato come una registrazione video del gioco.

## Baseline e metodo

- Algoritmo **`rie-deterministic-7.3`**, build **`rie-07bcea3df586-0.2.0-a50540438087317f-release`**, schema 2.
- SHA-256 dei tre binari ufficiali identici al [gate della consegna](RIE_V7_3_VALIDATION_GATE.json); **129 input compilati invariati** rispetto alla mappa v7.3 verificata.
- Nessuna nuova build. Utilizzata esclusivamente la CLI release già verificata, senza `test_sources`.
- Due inventari indipendenti `storage-inventory exports <output-nuovo.json>`, eseguiti da processi CLI distinti: lettura del registro dal disco, senza riuso dello stato in memoria della GUI.
- Tre replay `analyze` e tre esportazioni offline `timeline` delle catture PID 1944. Output nuovi soltanto in `.cache/rie-v7-3-post-audit-20261211-1944/`.
- Copia read-only dei log applicativi per correlare startup, pausa, disponibilità della sessione e shutdown. Nessun avvio/arresto di processi dell'utente, controllo del gioco, modifica di porte, mapping o impostazioni.

Il conteggio storico **415 test / 57 replay / 7 benchmark PASS** appartiene all'audit precedente. **Non è stato rieseguito** in questo aggiornamento documentale. I controlli nuovi sono inventario, registro, correlazione dei file e tre replay reali. Evidenze e verifiche: [post-audit-evidence.json](../.cache/rie-v7-3-post-audit-20261211-1944/post-audit-evidence.json), [baseline di preservazione](../.cache/rie-v7-3-post-audit-20261211-1944/before.json).

## Task 1 — Protezioni persistenti

**PASS: tutti i nove ID richiesti esistono, sono completi, verificati, protetti dal registro persistente e bloccati per cleanup dal motivo `Protected dataset`.** Nessuna richiesta di cancellazione è stata inviata contro dati reali: il rifiuto deriva dalla policy del catalogo, il cui backend era già coperto dai test distruttivi su sintetici dell'audit precedente.

| Capture ID | File/segmenti presenti | `complete` / `verified` | `protected` | `protection_locked` | `deletion_block` |
| --- | --- | --- | --- | --- | --- |
| `18f0293c544b5a88-524c` | Sì, 1 segmento e associati | true / true | **true** | false | `Protected dataset` |
| `18f0297cf87cef3c-524c` | Sì, 1 segmento e associati | true / true | **true** | false | `Protected dataset` |
| `18f02994b233cbdc-524c` | Sì, 1 segmento e associati | true / true | **true** | false | `Protected dataset` |
| `18f0299d923b2ac4-524c` | Sì, 1 segmento e associati | true / true | **true** | false | `Protected dataset` |
| `18f029b7c19d4ff8-524c` | Sì, 1 segmento e associati | true / true | **true** | false | `Protected dataset` |
| `18f029d3635e3238-524c` | Sì, 1 segmento e associati | true / true | **true** | false | `Protected dataset` |
| `18f029f39210486c-524c` | Sì, 1 segmento e associati | true / true | **true** | false | `Protected dataset` |
| `18f02a849afab390-4f44` | Sì, 1 segmento e associati | true / true | **true** | false | `Protected dataset` |
| `18f02ab4590d48c8-5114` | Sì, 1 segmento e associati | true / true | **true** | false | `Protected dataset` |

### Registro e riaperture

`exports/.f1rie-protection.json` è presente, **307 byte**, JSON valido, `schema_version=1`, esattamente nove ID distinti e coincidenti con quelli richiesti. La CLI lo accetta con i controlli del backend, senza errori del catalogo. SHA-256:

`880081cd1a9eb3e717edf5538cdc745953c06accfaffef03b275b7d259a33512`

La mtime del registro è `1796985851059 ms` Unix. Nei log esistono startup successivi, tra cui PID **16392** a `1796985880948 ms`, PID **1944** a `1796985958005 ms`, PID **19136** a `1796987690592 ms` e PID **11580** a `1797005717349 ms`. Gli inventari correnti sono quindi successivi alle riaperture osservate, e due nuove istanze CLI leggono nuovamente tutti i nove ID come protetti. Non è stato necessario riaprire l'app per conto dell'utente.

La mtime non è un audit trail autonomo dell'azione Protect; la persistenza è verificata dal contenuto effettivo del registro e dalla sua rilettura. Non si presume una rilevazione visiva attuale della pagina Storage: il risultato è quello del medesimo backend su disco.

`protection_locked=false` è corretto: identifica l'assenza del vincolo immutabile compiled per questi ID. La protezione utente persistente è invece fornita dal registro. Non è richiesto modificare il seed compiled né ottenere `protection_locked=true`. Nel codice attuale l'operazione Protect aggiunge ID al registro; non si deduce da questo flag l'esistenza di un comando UI per rimuoverli.

Il precedente impedimento incidentale `Unresolved metadata dependencies in archive` non è più il motivo del blocco per questi nove ID. La protezione è ora esplicita e sopravvive alla rilettura. Le dipendenze JSON storiche restano irrisolte e immutate.

Inventario corrente: **31 catture, 262 file, 14.188.874.210 byte logici**, `reclaimable_bytes=0`, nessun errore. I file dei nove gruppi sono stati confrontati con le impronte del precedente audit, preservando la catena della verifica integrale già effettuata. Evidenze: [primo inventario](../.cache/rie-v7-3-post-audit-20261211-1944/inventory-first.json), [rilettura da nuovo processo](../.cache/rie-v7-3-post-audit-20261211-1944/inventory-fresh-process.json), [confronto dei gruppi originali](../.cache/rie-v7-3-post-audit-20261211-1944/nine-captures-preserved.json).

**Chiuso AUD-01 per i nove ID oggetto del precedente audit.** Le nuove catture PID 1944 sono trattate separatamente sotto: non vengono implicitamente considerate protette dal PASS di Task 1.

## Task 2 — Automatic + Hotkey

Report richiesto: [sessione-1796986270213-1944-3.report.json](../exports/sessione-1796986270213-1944-3.report.json).

Il report identifica la cattura **`18f02d7869728770-798`**, file `sessione-1796986246493-1944-2.f1rie`, processo **1944**, Recorder **Automatic**, Swofty-only, **2.415 frame, 0 UDP, 0 input persi**. `complete=true`, `integrity_verified=true`, errori assenti. Manifest, run, diagnostica e footer replay concordano; export finalizzato con lo stesso Capture ID. Intera analisi dell'export uguale al run, e intera analisi replay uguale al run.

### Verifiche richieste

| Verifica | Esito e fonte |
| --- | --- |
| 1. Build ID | **PASS**: recorder, analisi ed esportatore sulla build attesa, release senza test-sources |
| 2. Recorder Automatic | **PASS**: configurazione acquisizione, modalità nel journal e Start `Origin::Lifecycle` |
| 3. Stop `Hotkey` | **PASS**: Command ID **7**, stesso ID cattura lungo tutta l'operazione |
| 4. Fasi Stop/Draining/Finalizing/Verifying/Saved | **PASS**: otto eventi completi, inclusi richiesta, accodamento, presa in carico e completamento |
| 5. Completezza e integrità | **PASS**: true in manifest/diagnostica, replay completo |
| 6. Input persi | **PASS**: `dropped_inputs=0` nel file; non è una misura di ogni possibile perdita a monte del recorder |
| 7. Export | **PASS**: `export.finalized=true`, ID corretto e analisi integrale uguale al run |
| 8. Nessun riavvio stessa SessionKey | **PASS nel campione**: nessun altro Start sulla prima chiave; nuovo Start solo con generation diversa; pausa e guida successive documentate nei log |
| 9. Nuova sessione autentica, senza Reset | **PASS con evidenza combinata**: nuova sessione dichiarata dall'utente, coerente con assenza temporanea del contesto e successivo TT; epoca sempre 0, stesso processo, nuovi contesti. Il solo report non prova l'azione nel menu |
| 10. Identità e isolamento | **PASS**: tre ID distinti, chiavi diverse, finestre disgiunte, file senza identità fisiche condivise e tre replay integrali indipendenti |

Il PASS della verifica 9 utilizza l'osservazione reale fornita nel task come evidenza dell'operatore, corroborata dai log. **Non attribuisce al report una prova indipendente del menu del gioco.** Video o marcature esterne delle singole azioni non sono disponibili e non vengono dichiarati verificati. Se fosse richiesta una certificazione strumentale indipendente dell'azione umana, quella specifica evidenza resterebbe mancante; non è stata inventata.

### Stop Hotkey — cronologia esatta

| Evento Command ID 7 | Timestamp RIE `us` | Fase |
| --- | ---: | --- |
| `requested`, dettaglio Stop | 309.798.066 | Recording |
| `enqueued` | 309.798.070 | StopRequested |
| `worker_received` | 309.804.728 | StopRequested |
| `accepted` | 309.804.729 | StopRequested |
| `transition` | 309.804.732 | Draining |
| `transition` | 309.804.734 | Finalizing |
| `transition` | 309.813.609 | Verifying |
| `completed`, Saved verified | 309.844.212 | Saved |

Origine **Hotkey**, modo **Automatic**, epoca **0** in tutti gli eventi. Presa in carico **6,662 ms**, Stop fino a Saved verificato **46,146 ms**. Journal esportato: **0 eventi omessi**. Export successivo, Command ID 8 Ui, riferito alla cattura corretta. Nessuna dipendenza dall'arrivo di UDP: tutti e tre i file PID 1944 hanno zero datagrammi.

### Catture correlate e SessionKey

La SessionKey del recorder comprende epoca sorgente, UID, generation e indicazione del dominio Live; non comprende il Capture ID. I tre file condividono il dominio Swofty, epoca **0**, UID provider **`86163054215185`**, ma hanno **generation differenti**. L'UID provider non viene reinterpretato come UID univoco della sessione EA.

| Cattura / file | Capture ID | Frame | Generation | Chiusura |
| --- | --- | ---: | ---: | --- |
| Prima, `sessione-1796986061028-1944-0.f1rie` | `18f02d4d3adc810c-798` | 2.476 | 9223372036854775810 | Stop Ui #3; Saved verificato in 48,903 ms |
| Intermedia, `sessione-1796986172974-1944-1.f1rie` | `18f02d674b2b7b98-798` | **30** | 9223372036854775811 | Close Lifecycle #5; Saved verificato |
| Finale, `sessione-1796986246493-1944-2.f1rie` | `18f02d7869728770-798` | 2.415 | 9223372036854775814 | Stop Hotkey #7; Saved verificato in 46,146 ms |

Tutte complete, verificate, zero perdite. Start #2, #4 e #6 hanno origine Lifecycle/Automatic. Nessun Start manuale tra il primo Stop e la Hotkey. Le finestre RIE sono, rispettivamente, `103256368–124887834`, `215205586–215664817`, `288731807–309813590 us`, senza sovrapposizioni.

Il primo Saved è a `1796986082714 ms`; il successivo Start Lifecycle è a `1796986172974 ms`, **90,264 s dopo**. Nel frattempo il log mostra guida Live a `1796986094485 ms`, pausa a `1796986146086 ms`, ripresa a `1796986159875 ms` e altra pausa a `1796986167603 ms`. Non risulta una nuova cattura sulla prima SessionKey durante queste fasi.

Il contesto diventa Waiting senza sessione a `1796986173436 ms`; ritorna TT tipo 18 a `1796986246478 ms`, seguito da guida Live. La cattura finale parte automaticamente a `1796986246493 ms`. Le epoche start/end di tutti i run e tutti i frame delle tre timeline sono **0**. Il percorso Reset acquisition incrementa l'epoca ([udp/mod.rs](../src/udp/mod.rs), `Receiver::source`): non risulta dunque un Reset tra queste catture. Il contatore `provider_restarts` rimane 0; non si confonde il riarmo con un restart del provider.

### Osservazione utente e limite della correlazione

L'utente dichiara che, dopo il primo Stop, il recorder è rimasto fermo mentre guidava e durante la pausa; uscita dal TT e ingresso in una nuova sessione hanno riarmato Automatic; la nuova registrazione è stata fermata con hotkey. Questa è la fonte per l'autenticità delle azioni nel gioco. Guida/pausa, cambio contesto, nuova chiave, assenza di Reset e Stop Hotkey hanno riscontri software compatibili e distinti.

**Dato aggiuntivo da non omettere:** il processo ha prodotto **tre**, non due catture. Quella intermedia dura **459,231 ms** di finestra recorder, contiene 30 frame e una generation distinta dalla prima. Il suo snapshot iniziale è SwoftyLimited; quello finale è Waiting/NoTimingSource. Il Close è Lifecycle, senza uno Stop Ui o Hotkey corrispondente. Ciò è coerente con una breve segmentazione durante la perdita/cambio del contesto, ma il journal non marca l'esatto click di uscita dal TT: **l'associazione a una singola azione del menu non è dimostrata**.

La cattura breve non viene cancellata o nascosta, né classificata come riavvio sulla stessa SessionKey: la generation è diversa. Non esiste una riproduzione che dimostri qui un bug di ripartenza indesiderata. Le due sessioni analitiche interne alla cattura finale hanno la stessa identità e cambiano metadato compound (8/16): non sono due Capture ID e non dimostrano contaminazione. Tutti i **4.921 frame** delle tre catture sono stati rigiocati con analisi identiche ai rispettivi run.

## Task 3 — Requisiti chiusi e gate aggiornato

| Requisito | Aggiornamento |
| --- | --- |
| Protezione persistente dei nove ID dell'audit, AUD-01 | **Chiuso / PASS**: registro valido, riletture dopo riapertura, blocco esplicito indipendente dai JSON irrisolti |
| Stop reale da Hotkey in Automatic senza UDP | **Chiuso / PASS**: Command ID 7, tutte le fasi, Saved verificato e export |
| Sospensione Automatic durante guida e pausa sulla stessa SessionKey | **Chiuso nel test reale fornito**: dichiarazione utente corroborata da cronologia, log e assenza di Start sulla stessa chiave |
| Riarmo dopo nuova sessione senza Reset | **Chiuso con osservazione operatore**: epoca invariata, Start Lifecycle su nuova generation e sequenza Waiting/TT compatibile; nessuna prova video indipendente dichiarata |
| Isolamento dei file dopo il riarmo | **Chiuso / PASS nel campione**: tre ID/chiavi/finestre distinti, analisi replay integrali |

Il test Automatic esteso aggiunge quindi l'evidenza reale che mancava nell'audit. Non chiude automaticamente tutti i criteri del piano né certifica ogni possibile riconnessione, sessione di gioco o condizione di guida.

### Requisiti ancora aperti

- **Protezione dei tre nuovi gruppi PID 1944:** tutti attualmente `protected=false`, `protection_locked=false`, con blocco `Unresolved metadata dependencies in archive`. Sono fuori dalla lista dei nove del Task 1. Il catalogo non li rende oggi eliminabili, ma il blocco incidentale non sostituisce Protect. La protezione non è stata modificata nell'audit.
- **Ripetizione Manual/Hotkey dopo Saved** del protocollo B: la Hotkey mentre Automatic è REC è ora provata; ciò non certifica il comportamento del toggle da inattivo in Manual né la Hotkey ripetuta a Saved in Automatic.
- **Riconnessione breve del feed durante sospensione Automatic:** nessuna interruzione controllata dedicata in questo nuovo test; non si promuove a PASS per inferenza dalla sola pausa.
- **Storage:** dialoghi GUI conferma/rifiuto su sintetici non rieseguiti; symlink fisico ancora BLOCKED per privilegio Windows 1314; crash/hot unplug e filesystem diversi non certificati.
- **Stabilizzazione reale residua:** pause/Flashback nel dominio analitico del contesto d'uso, modalità/piste modificate, identità pista sufficiente, online/traffico, sessioni lunghe con rotazione, interruzioni controllate e misure indipendenti FPS/frametime/latency.
- **Input confermati e annotati per il coach:** criteri analitici e osservazioni indipendenti ancora necessari. Le nuove analisi hanno `eligible_laps=0`; il successo del recorder non autorizza riferimenti confermati o coaching.
- Restano i limiti diagnostici e di recupero I/O documentati nell'audit precedente. Nessuna nuova evidenza li elimina.

Riferimenti di gate: [piano reale v7.3](RIE_V7_3_REAL_WORLD_TEST_PLAN.md), [snapshot v7.3](RIE_V7_3_VALIDATION_GATE.json), criteri 7–8 del [gate di stabilizzazione](RIE_STABILIZATION_GATE.json), [protocollo reale residuo](DATASET_GUIDE.md).

**Validation Gate: CLOSED. Fase 2: CLOSED e non autorizzata.** La precedente decisione CONDITIONAL PASS dell'audit resta il giudizio storico di quel perimetro. Questo aggiornamento chiude evidenze specifiche ma non apre il gate complessivo. Nessuno snapshot storico è stato riscritto.

### Prossimo test reale minimo necessario

Per il successivo incremento delle evidenze recorder basta completare **la parte residua del Test B Manual**: con la build attesa, salvare una cattura Manual; da Saved usare la hotkey, verificare che inizi una nuova cattura Manual con ID distinto; fermarla e salvare/esportare, conservando entrambi gli ID e il journal. È una prova mirata del toggle inattivo, non una ripetizione del successo Hotkey durante REC già verificato. Non basta, da sola, a chiudere il gate globale.

**Unico prossimo passo operativo raccomandato adesso:** l'utente protegga in Storage Management le tre nuove catture PID 1944, ID `18f02d4d3adc810c-798`, `18f02d674b2b7b98-798` e `18f02d7869728770-798`. È la conservazione delle nuove evidenze appena validate; non richiede codice, nuova build o gestione di file con Explorer. Il test B è il successivo test reale residuo, non un'ulteriore azione da eseguire contemporaneamente.

## Conservazione e anomalie

Anomalie/limiti osservati: cattura intermedia di 30 frame, legittimamente distinta per chiave ma senza marcatura indipendente del preciso evento di menu; tre nuovi gruppi non ancora protetti; limiti analitici e di ambiente già aperti. Nessun errore Stop, perdita recorder, export errato o contaminazione dimostrati. Nessun nuovo P0/P1 o hotfix al codice giustificato da questi dati.

Sono stati congelati **550 file originali** prima delle attività; soltanto la sezione corrente di `docs/PROJECT_STATUS.md` viene aggiornata. La cronologia dalla sezione «Recorder e storage RIE v7.3» in poi resta identica byte per byte. L'audit precedente e i gate JSON rimangono invariati. Evidenza della verifica finale: [preservation-after.json](../.cache/rie-v7-3-post-audit-20261211-1944/preservation-after.json).

Nessuna modifica Rust, UI, impostazione attiva, registro reale o dato di registrazione. Nessuna cancellazione, migrazione, nuova build, avvio/arresto di processi dell'utente, commit/push o sviluppo v7.4. Gli output dell'analisi sono nuovi e separati dall'archivio reale.
