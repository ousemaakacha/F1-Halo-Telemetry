# RIE v7.3 — V6-C: Protected e preparazione dell'ultima prova

Data: **14 dicembre 2026**, Europe/Rome. Branch `feature/swofty-telemetry`,
HEAD `c7f03e8706057c237d9c8cc840f02caf961fe836`.

## 1. Esito della protezione persistente

**Protected persistente PASS. Rilievo operativo attuale G risolto. D rimane
INCONCLUSIVE; V6-C complessivo PARTIAL. Validation Gate globale e Fase 2 CLOSED.**

Il pilota dichiara che la precedente mancata protezione era una propria
dimenticanza e di avere poi premuto Protect. La dicitura riferita dello
screenshot, `Protected / Saved · 18f11405a8b93900-4fd8`, è coerente con i nuovi
riscontri su disco. La dichiarazione viene accolta; non si attribuisce il
rilievo a un comportamento inatteso di RIE. Non è stato premuto nuovamente Protect.

L'archivio effettivo è
`.cache/rie-v7-3-v6c-diagnostics-20261213/target/release/exports/`.
Il suo registro `.f1rie-protection.json` esiste, schema_version=1, e contiene
il Capture ID **`18f11405a8b93900-4fd8`**. La protezione non è desunta dal diverso
registro exports/ della radice e il dataset non viene copiato o migrato.


Registro: **75 B**, SHA-256
`80e1ddfbda9a31094f0e4998fc38545f771747b6094a6c49b2831d1d10889667`.
Mtime osservata: **14/12/2026 10:56:50.237157900 Europe/Rome**.
Questa datazione documenta la scrittura persistita, non il timestamp esatto
del clic. È successiva a E2 (10:18:12.852); non viene retrodatata al test.

## 2. Inventari e hash verificati

Due nuove invocazioni indipendenti della CLI release già disponibile,
`race-intelligence.exe storage-inventory <archivio> <nuovo-output>`, rileggono
registro e dataset. Sono gli unici due comandi applicativi eseguiti: entrambi
offline/read-only ed exit 0. Nessuna nuova build, registrazione o prova reale.

| Riscontro | Inventario 1 | Inventario 2 |
| --- | --- | --- |
| Capture ID | 18f11405a8b93900-4fd8 | 18f11405a8b93900-4fd8 |
| complete / verified | true / true | true / true |
| protected | true | true |
| protection_locked | false | false |
| deletion_block | Protected dataset | Protected dataset |
| Dataset / segmenti | 1 / 1 | 1 / 1 |
| Frame / raw | 6016 / 6641 | 6016 / 6641 |
| Byte del gruppo protetto | 29645444 | 29645444 |
| Byte reclaimable | 0 | 0 |
| Data lettura | 2026-12-14T11:11:40.008+01:00 | 2026-12-14T11:11:40.034+01:00 |
| SHA-256 JSON inventario | `c9b7d658fdb2c2b217569ad234469566ccd58fc873a0c20988bc7e58c9f9153a` | `de3d7be5ad1faca393963cb4d90bf5d6be6eda5de84237504eee35360c03d9b6` |

`protection_locked=false` è la normale protezione utente persistente, distinta
da un vincolo compiled; non è un difetto. Il catalogo conta otto file,
29.645.519 B complessivi: 29.645.444 B del gruppo protetto e 75 B di registro.
unprotected_bytes=0, reclaimable_bytes=0, nessun errore. `phase=null` del
catalogo offline non è una lettura live della fase Recorder e non certifica D.

I sette originali precedenti hanno **identici SHA-256, byte, mtime e identità
fisica** rispetto all'audit E0/E1/E2. Nessuna modifica a segmento, manifest,
run, diagnostica o export. L'unico nuovo file nell'archivio rispetto a quella
baseline è il registro Protected scritto dal pilota.

| Originale verificato | SHA-256 invariato |
| --- | --- |
| sessione-1797239740833-20440-0.f1rie | `777fa0a5209a06398c2433476a8c8e163674f12a92a22688dda40f0a89ffaf60` |
| sessione-1797239740833-20440-0.f1rie.manifest.json | `cc72ff6a64bb86faa3a758109f0ead299757ff8b9840dba3c8f682aaeb0012c4` |
| sessione-1797239740833-20440-0.f1rie.run.json | `95a387cb87aae2fb509abfc19ed8dedfc9d74e32806c9d89270e787ccc14aa2b` |
| sessione-1797239740833-20440-0.f1rie.diagnostics.json | `50130c7fdf6cf1fcb8b2b3952eaa05634203bab5e6f47323afa2656309232a12` |
| sessione-1797239771675-20440-1.report.json | `9cbb06ef0b135a8f79eed90f6680cd1a6c3e885dbc744b8b28fc0277e0ae92d5` |
| sessione-1797239844217-20440-2.report.json | `4460f4748ba1aa5a6e514573b47b524907786a214669bfeccbfa19e904003687` |
| sessione-1797239892852-20440-3.report.json | `2645e797d6fedd8e6ae799a14754b2fc34d8727d36aedc88eb27205010c7b384` |

Tutti i 960 originali dell'audit precedente coincidono già all'ingresso di
questo lavoro; nessun altro dataset protetto è alterato. Conservati anche
i 130 input compilati, i sei EXE candidata/storici e i registri/gate storici.
L'integrità completa e il replay già certificati restano PASS per continuità
esatta dei file: non sono stati ripetuti. Nessun Protect/Delete/cleanup inviato.

## 3. Stato aggiornato del criterio G, senza riscrivere il passato

| Componente | Stato |
| --- | --- |
| Integrità | **PASS già certificato**, file oggi identici |
| Replay normalizzato | **PASS già certificato**, nessun nuovo replay |
| Protezione nel perimetro originale E0/E1/E2 e alla precedente lettura | **Storicamente assente**; rilievo confermato allora e riconosciuto dal pilota |
| Protezione corrente su disco | **PASS**, due inventari indipendenti e registro persistente nel percorso corretto |
| Criterio G operativo attuale | **RISOLTO / PASS nello stato aggiornato** |

La precedente [certificazione E0/E1/E2](RIE_V7_3_V6C_E0_E1_E2_FINAL_CERTIFICATION.md)
resta identica, compreso il suo G FAIL storico. Il nuovo riscontro è successivo;
non trasforma il passato in Protected. Nessun bug del comando Protect è
dimostrato o mantenuto aperto sulla base della dimenticanza dichiarata.
Il solo G risolto non promuove V6-C a PASS.

## 4. Criterio D ancora aperto

Resta da conservare **la SessionKey autorevole invariata e fresca durante il
ritorno UDP Ready, con valutazione effettiva del lifecycle su un nuovo accepted
EA ancora fresco e blocco Automatic mantenuto**.

Nella prova originale la chiave è esattamente
`(0, 8771691521105201819, 2, false)`. Ready e nuovo accepted sono dimostrati,
ma E2 ha EA age 4.222.780 us e la valutazione lifecycle dell'osservazione 9810
ha signal_age_us 4.189.478, valid_at_observation=false. Il PASS E è limitato
alla reale valutazione post-ritorno di un segnale già cached; non soddisfa D.
La nuova protezione e lo screenshot Protected/Saved non aggiungono quel dato.

Non bastano chiavi uguali, etichette HUD Ready, received crescente o un nuovo
timestamp di export. Servono Instant EA originali, accepted, chiave completa,
età e valutazione correlate nello stesso processo. I campi mancanti restano
indisponibili; nessun UID viene ricostruito tramite valori HUD cached.

## 5. Recuperabilità della sessione originale

**Processo RIE recuperabile come processo; sessione originale non recuperabile
come continuazione certificabile sulla base delle prove disponibili.**

Il PID 20440 è ancora presente, stesso EXE e stessa creazione
14/12/2026 10:05:07.850488. Il gateway PID 7364 è ancora presente. La lettura
OS non trova F1_25.exe con quel nome; non è un'interrogazione dello stato del
gioco. Nessuna finestra o impostazione viene azionata per verificarlo.

Le preferenze persistite indicano **Manual**. Nel log del medesimo PID,
session_count passa da 2 durante E0/E1/E2 a 3 alle 10:41:52.265, a 4 alle
10:57:37.376 e a 5 alle 11:00:56.296. L'ultimo evento conservato, 11:07:58.562,
ha session_count=5. Non si trasformano questi contatori in un nuovo UID o in
una generation inventata; dimostrano comunque che non va presunto intatto
il contesto della prova originaria. Le preferenze non sostituiscono un nuovo
report del mode effettivamente applicato.

Non esistono export successivi a E2 nell'archivio e i 37 eventi del PID
nei log acquisiti non contengono runtime_diagnostics o valutazioni Recorder.
Un Ready successivo nel log non conserva la SessionKey/lifecycle fresca della
finestra originaria. Nessuna CLI attach/watch del Recorder è implementata.
Non è quindi corretto cercare di chiudere D riusando il vecchio ID Saved
o ripristinando a posteriori il mode. Occorre un nuovo caso breve con baseline
propria; non una ripetizione di V6-A, V6-B o della campagna già conclusa.

## 6. Procedura minima e precisa per il pilota

**Preparazione soltanto: la procedura seguente non è stata eseguita.**
Usare la stessa candidata diagnostica
`rie-36e033e9e8cc-0.2.0-64b66b41be7078a3-release`, senza nuove build o
sostituzioni. Quando F1 è già in esecuzione, usare una breve sessione EA
standard valida, senza giri obbligatori, pause, flashback, ritorni ai menu o
Reset acquisition durante la finestra. Non cambiare gateway, porte o cartella.
La directory rimane l'archivio della candidata, con il vecchio ID già protetto.

1. **Predisporre la raccolta prima della manovra.** Tenere visibile il pulsante
   Export session report e pronta la console/il launcher gateway già usato.
   Non aprire Explorer o leggere i JSON fra ritorno Ready ed export finale.
   Il passaggio di focus può coincidere con una cessazione dell'invio del gioco:
   non viene assunto come causa del vecchio Stale, ma l'export dovrà dimostrare
   da sé la freschezza. Non cambiare impostazioni del gioco per aggirare il test.
2. **Creare soltanto la baseline necessaria al nuovo D.** Applicare Recorder
   Automatic e leggere la riga effettivamente applicata. Lasciare che una
   sessione EA valida, UID nonzero e clock/frame in avanzamento, avvii una
   sola breve cattura Automatic. Se la vecchia sospensione impedisce l'avvio,
   utilizzare una vera nuova sessione tramite il gioco; non Reset o restart.
   Non premere Start manuale. Questa apertura iniziale è attesa, non un nuovo
   Start indesiderato dopo Saved.
3. **Stop & Save una sola volta da REC.** Usare il pulsante o la hotkey Stop
   già configurata; attendere Saved verified e Automatic suspended=true.
   Annotare il nuovo Capture ID **C**, diverso dall'ID storico, e la chiave
   completa **K**. Nessun altro Start/Stop/hotkey di registrazione dopo Saved.
   I contatori lifetime potrebbero ora essere 2/2 o superiori: il valore di
   baseline **N** viene letto, non forzato a 1/1.
4. **Export F0, baseline Saved e Ready.** Mantenere telemetria EA corrente e
   fare un nuovo Export session report. F0 deve mostrare Automatic, Saved,
   blocco esplicito, chiave corrente=blocked=explicit block, UDP Ready e EA
   fresca. Conservare Capture ID C e i contatori N. L'analisi dei JSON può
   avvenire dopo la raccolta; se la baseline risulta stale, riprendere il
   normale flusso e rifare solo l'export prima della manovra, senza Start/Reset.
5. **Una sola breve interruzione del relay.** Nella console esistente usare
   Ctrl+C; attendere oltre FAST_TTL 500 ms e fare **Export F1** da Saved per
   conservare Stale. Ripristinare soltanto il gateway con il launcher già
   usato (`Avvia-gateway.cmd`) e la configurazione invariata. Obiettivo
   operativo 3–5 s di relay fermo; annotare i tempi effettivi se maggiori.
   Il gap certificato sarà comunque accepted-to-accepted, non il tempo stimato
   fra i due comandi. Non terminare RIE/F1 o cambiare acquisizione.
6. **Export F2 tempestivo durante Ready.** Tornare al normale flusso del gioco
   e attendere nuovi accepted EA e Ready; lasciare passare normali cicli RIE e
   lifecycle. Eseguire subito Export session report mentre il flusso è ancora
   fresco, senza passaggi intermedi a cartelle o lettura dei vecchi report.
   Un solo accepted o Ready HUD non basta. F2 deve soddisfare tutti i campi
   oggettivi del §7. Se F2 è stale o il lifecycle è indietro, non interpretarlo
   come PASS: riprendere il normale flusso e acquisire un ulteriore export
   F2b nella stessa sessione/blocco, senza Start, cambio mode o Reset.
7. **Conservare il nuovo gruppo.** Tutti i report F0/F1/F2/F2b devono riferirsi
   a C, con stessi contatori N dopo Saved. Il vecchio ID protetto rimane intatto.
   Il nuovo ID avrà una propria protezione da verificare una sola volta a fine
   prova; non ripremere Protect sul vecchio ID. Consegnare percorsi dei nuovi
   export, Capture ID, orari annotati e l'ordine delle azioni. Nessun replay,
   giro completo, benchmark, V6-A/V6-B o cleanup aggiuntivo è richiesto.

Queste sono istruzioni future manuali del pilota, non comandi eseguiti durante
il presente incarico. La nuova cattura è solo il setup necessario se il
contesto originale è perso. Nessuna cattura aggiuntiva è ammessa nella finestra
Saved–F2: un eventuale nuovo ID in quella finestra impedisce il PASS.

## 7. Condizioni oggettive per dichiarare V6-C PASS

Per il nuovo caso C la tabella seguente è congiuntiva. Non sono soglie allentate;
FAST_TTL resta 500 ms. Valutare il contenuto originale dei nuovi report con
interi u64 esatti. Il semplice clic sul pulsante non certifica il risultato.

| Evidenza | Condizione nel nuovo export finale fresco |
| --- | --- |
| Identità | Build attesa, stesso PID F0/F1/F2, stesso Capture ID C e finalized=true; nessun riferimento implicito al vecchio dataset |
| Recorder | runtime_diagnostics.recorder.applied_mode=Automatic, phase=Saved, automatic_suspended=true, explicit_block=true; Saved verified conservato e dati del dataset selezionato coerenti |
| UDP | runtime_diagnostics.udp.state=Ready, pubblicazione recente, accepted aumentato dopo il gap; evento Ready dopo Stale con primo accepted autentico EA |
| SessionKey | Tupla completa current_signal.key=blocked_key=explicit_block_key=last_lifecycle_evaluation.key=K di F0; live_source=false, UID nonzero |
| Ricezione originale | current_signal.ea_original_received_monotonic_us presente e successivo all'ultimo accepted prima del gap; policy_received_uses_observation_fallback=false; ea_accepted_at_observation avanzato e coerente con gli accepted dopo il ritorno |
| Freschezza export | current_signal.ea_fresh_at_export=true, ea_age_us<=500000, valid_at_export=true; sessione valida/fresca, cached_ea_at_export=false |
| Valutazione reale | last_lifecycle_evaluation.evaluated.monotonic_us successivo al nuovo accepted di ritorno; last_lifecycle_evaluation.valid_at_observation=true e signal_age_us<=500000; blocco presente prima e dopo la valutazione |
| Correlazione osservazione/valutazione | L'osservazione valutata deve essere riferibile al nuovo EA accepted, non alla sola chiave uguale. Criterio semplice: observation_sequence valutata uguale alla current e received valutato corrispondente all'EA originale fresco |
| Assenza Start/ID | captures_opened e lifecycle_start_attempts invariati rispetto a N di F0; nessun nuovo Start Lifecycle o Capture opened dopo l'anchor Saved; stesso C in tutti gli export |
| Copertura | Journal completo fino all'Export finale consegnato/accepted, anchor Saved conservato, omitted_events=0 o copertura sovrapposta dimostrata; ring senza espulsioni nella finestra e senza reset/cambio sessione |
| Storage/storia | Originali preservati, dataset finale completo/verificato e protetto; la protezione del nuovo C non è ereditata dal vecchio ID |

Per la correlazione temporale, i campi esistenti permettono di verificare:

`received_valutato_us = evaluated.monotonic_us - signal_age_us`

Il valore deve corrispondere, entro 1 us di quantizzazione, a un accepted EA
post-ritorno conservato e alla provenienza autorevole della chiave valutata.
Se le observation_sequence sono diverse per asincronia normale, non si forza
l'uguaglianza: serve una correlazione altrettanto esplicita con lo stesso
accepted fresco, per esempio tramite il received ricostruito e i suoi stamp
conservati. Se tale legame non è dimostrabile, la prova rimane INCONCLUSIVE e
serve F2b. Non basta evaluated recente con signal_age_us vecchio.

`new_ea_receipt=false` o kind=RepublishedSnapshot non sono da soli un FAIL:
una ripubblicazione può ancora riferirsi a un accepted post-ritorno realmente
fresco e valutato. Viceversa un timestamp observed corrente non ringiovanisce
un EA vecchio. Si verifica la ricezione originale e il segnale effettivamente
valutato, non l'HUD o un contatore Live/Official.

Solo con D dimostrato e gli altri criteri mantenuti nel perimetro dichiarato
si potrà certificare V6-C PASS. Un eventuale Stale successivo non cancella una
finestra fresca già documentata; se l'unico export è stale, quella finestra
non viene inventata. Un PASS V6-C non apre il gate globale o la Fase 2.

## 8. Un solo prossimo passo prioritario e conservazione

**Il pilota esegue soltanto la breve prova D del §6, conservando F0/F1 e un
F2 effettivamente fresco con valutazione lifecycle qualificante.**
La protezione del vecchio ID è già risolta: non richiede un'altra pressione
di Protect. Nessuna prova viene eseguita dall'auditor.

Baseline attuale: **962 originali**, inclusi il nuovo registro e la precedente
certificazione. Prima di questa attività tutti i 960 originali dell'audit
precedente sono identici; a fine attività l'unica modifica originale è la
sezione corrente di PROJECT_STATUS. I sette file del dataset, il registro,
gli altri dataset protetti, gli audit storici e tutti i gate restano invariati.
Prefisso e sezioni storiche PROJECT_STATUS conservati byte per byte.

Nessuna modifica codice, build, avvio/riavvio dei programmi in uso, nuova
registrazione, Reset, cambio gateway/porta, copia/migrazione/cancellazione,
modifica Protected, commit/push o sviluppo v7.4. Eseguite soltanto due CLI
inventory offline richieste e letture di file/processi. Output nuovi soltanto
nella nuova directory .cache e nella documentazione autorizzata.

Riferimenti: [audit E0/E1/E2 immutato](RIE_V7_3_V6C_E0_E1_E2_FINAL_CERTIFICATION.md),
[strumentazione](RIE_V7_3_V6C_DIAGNOSTIC_INSTRUMENTATION_REPORT.md),
[PROJECT_STATUS](PROJECT_STATUS.md).

Evidenze: [registro/hash e stato selezionato](../.cache/rie-v7-3-v6c-protection-final-readiness-20261214-20440/evidence.json),
[inventario 1](../.cache/rie-v7-3-v6c-protection-final-readiness-20261214-20440/inventory.json), [inventario 2](../.cache/rie-v7-3-v6c-protection-final-readiness-20261214-20440/inventory-fresh.json),
[comandi](../.cache/rie-v7-3-v6c-protection-final-readiness-20261214-20440/commands.json), [decisione e controlli](../.cache/rie-v7-3-v6c-protection-final-readiness-20261214-20440/decision.json),
[processi](../.cache/rie-v7-3-v6c-protection-final-readiness-20261214-20440/process-snapshot.json), [baseline](../.cache/rie-v7-3-v6c-protection-final-readiness-20261214-20440/before.json),
[conservazione finale](../.cache/rie-v7-3-v6c-protection-final-readiness-20261214-20440/preservation-final.json).
