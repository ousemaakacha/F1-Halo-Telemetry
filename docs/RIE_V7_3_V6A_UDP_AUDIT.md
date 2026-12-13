# RIE v7.3 — V6-A UDP Validation Audit

Data: **12 dicembre 2026**, fuso **Europe/Rome**.

**V6-A: PARTIAL per copertura del protocollo. Integrità e replay: PASS. Giri 2 e 3: esclusione corretta, EXPECTED BEHAVIOR. Nuovi bug confermati: nessuno. Validation Gate e Fase 2: CLOSED.**

History, tempi, validità, continuità delle pause e salvataggio risultano coerenti. La copertura positiva del confronto prestazionale a setup costante resta incompleta: il brake bias cambia realmente nei giri 2 e 3; i due giri ammessi, 1 e 4, appartengono a setup differenti e non producono un confronto. Non si modificano i criteri per ammettere i giri esclusi.

La quarta pausa del contatore è una sospensione `FrozenGameClock` **nel prestart, prima del giro cronometrato 1**. Le tre annotazioni del pilota corrispondono alle tre pause conservate nel giro 3. L'azione umana che ha prodotto la sospensione iniziale non è documentata: non viene inventata né attribuita a un quarto comando intenzionale.

## 1. Baseline, fonti e metodo

Baseline attesa e osservata: algoritmo **`rie-deterministic-7.3`**, build **`rie-07bcea3df586-0.2.0-a50540438087317f-release`**, schema 2, release senza `test_sources`. I tre binari ufficiali conservano gli SHA del gate; **129 input compilati invariati**. Nessuna nuova build.

Fonte principale: [sessione-1797075485106-23220-1.report.json](../exports/sessione-1797075485106-23220-1.report.json), Capture ID **`18f07e20513dcf40-5ab4`**, processo **23220**, Recorder **Manual**. Cattura `sessione-1797074928571-23220-0.f1rie`, quattro segmenti. Source AUTO, gateway attivo e assenza di Flashback intenzionali sono dichiarazioni dell'utente; i dati registrati mostrano effettivamente EA UDP e fusione Mixed, senza eventi Flashback osservati.

Annotazioni indipendenti fornite dal pilota: giro 1 valido **1:12.237**, giro 2 valido **1:12.184**, tre pause nel giro 3 senza tempo annotato, giro 4 valido **1:11.649**, giro 5 invalidato intenzionalmente in curva 3. Le durate umane delle pause sono approssimative. I tempi dei giri 3 e 5 riportati sotto provengono dalla telemetria, non da annotazioni indipendenti aggiunte.

Controlli effettuati esclusivamente in lettura sugli originali:

- CLI release esistente: `analyze`, `timeline`, `reparse-udp` e inventario read-only, con output nuovi sotto `.cache/rie-v7-3-v6a-udp-audit-20261212-23220/`.
- Confronto integrale dell'analisi normalizzata tra export, run e replay; confronto di ID, manifest, diagnostica e footer.
- Ispezione dei record originali, dei pacchetti EA Car Setup/History/Motion e dei frame alle transizioni. La validazione checksum/manifest è delegata anche alla CLI ufficiale.
- Ricostruzione osservativa del ledger pause con le regole lifecycle esistenti, verificata contro i tre eventi persistiti del giro 3 e i contatori **4/4** del replay ufficiale. Nessun input sintetico o file originale riscritto.
- Impronte prima dell'audit di **570 file originali**, inclusi archivio, sorgenti, registro Protected, configurazione, release e documenti precedenti; verifica finale dopo l'unico aggiornamento di stato autorizzato.

I timestamp `*_us` di questa analisi appartengono al clock RIE della cattura; il clock EA è riportato separatamente in secondi. Non vengono sottratti timestamp appartenenti a clock indipendenti del provider Live.

Evidenze complete: [audit-evidence.json](../.cache/rie-v7-3-v6a-udp-audit-20261212-23220/audit-evidence.json), [ispezione dettagliata](../.cache/rie-v7-3-v6a-udp-audit-20261212-23220/capture-inspection-detailed.json), [comandi e durate](../.cache/rie-v7-3-v6a-udp-audit-20261212-23220/commands.json).

## 2. Cronologia dei cinque giri e History ufficiale

| Giro | Pilota | Tempo analitico | History EA | Validità ufficiale / confirmation | `eligible` | `confirmed_reference_eligible` | Esclusione |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Valido, 1:12.237 | **1:12.237** | **1:12.237**, flags 0x0F | Valido / **Confirmed** | **true** | **true** | Nessuna |
| 2 | Valido, 1:12.184 | **1:12.184** | **1:12.184**, flags 0x0F | Valido / **Confirmed** | false | false | **`comparison_conditions_changed`**: brake bias 56→55 |
| 3 | Tre pause, tempo non annotato | **1:11.818** | **1:11.818**, flags 0x0F | Valido / **Confirmed** | false | false | **`comparison_conditions_changed`**: primo cambio 55→54, poi 53 e 51 |
| 4 | Valido, 1:11.649 | **1:11.649** | **1:11.649**, flags 0x0F | Valido / **Confirmed** | **true** | **true** | Nessuna |
| 5 | Invalidato intenzionalmente in curva 3 | **1:11.007** | **1:11.007**, flags 0x00 | Non valido / **Invalidated** | false | false | **`invalid_lap`** |

I tre tempi annotati indipendentemente coincidono con analisi e History **al millisecondo**. Per i cinque giri completi, il tempo analitico coincide esattamente con il record History locale del giocatore 0. I flags provengono dai pacchetti originali Session History, ID 11: il bit 0 è la validità ufficiale del giro. Il record finale contiene tutti e cinque i giri.

Non ci sono giri completi rimasti Provisional. Per i giri 2 e 3 **Confirmed rimane vero**: il rifiuto riguarda ammissibilità analitica/prestazionale, non annulla il tempo o la validità del gioco. `performance_reference_eligible` segue gli stessi esiti true/false della tabella; `descriptive_analysis_eligible=true` e `telemetry_integrity=Coherent` per tutti e cinque. L'analisi descrittiva non rende valido il giro 5.

Il primo `invalid_lap` del giro 5 è osservato a **612522303 us**, frame EA **25119**, distanza **747,736 m**, tempo corrente giro **14.249 ms**, con flag Lap Data invalid=true. History conferma poi non validità e tempo totale. La collocazione «curva 3» è l'annotazione del pilota; non viene ricavata artificialmente dalla sola distanza.

`history_confirmations=4` è coerente con i quattro giri validi. `history_invalidations=0` non nega l'invalidazione del quinto: il giro era già escluso dal flag live prima dell'History, quindi non si è verificata una revoca tardiva di un riferimento già ammesso. Analogamente, i cinque match inizialmente mancanti nei contatori History rappresentano tentativi precedenti all'arrivo del record; a fine analisi non restano record ufficiali senza abbinamento a un giro analitico trattenuto.

È inoltre osservato un **giro 6 incompleto**, fino a circa 109,215 m; non viene inventato un sesto tempo completo né incluso nella tabella dei cinque giri del pilota.

## 3. Diagnosi dei giri 2 e 3

### Campo responsabile e provenienza

**Il campo è `setup.brake_bias_pct`: ripartizione della frenata, espressa in percentuale.** Non è un cambio di compound, meteo, assistenze o identità della sessione.

| Giro | Valori | Osservazione precedente | Nuova osservazione | Rifiuto normalizzato | Età del nuovo setup |
| --- | --- | --- | --- | --- | --- |
| 2 | **56→55** | Udp, frame **11774**, ricevuto **321349761 us** | Udp, frame **11804**, ricevuto **321846762 us** | **321846769 us** | **7 us** |
| 3 | **55→54** | Udp, frame **15999**, ricevuto **391351715 us** | Udp, frame **16030**, ricevuto **391848506 us** | **391848511 us** | **5 us** |

La nuova osservazione coincide con un pacchetto **EA Car Setup, ID 5**, del giocatore 0 e dello stesso UID. Il decoder del repository legge `brake_bias_pct` al byte **27 del record vettura di 50 byte**, dopo l'header di 29 byte ([protocol.rs](../src/telemetry/protocol.rs), ramo packet 5). I byte originali confermano entrambi i valori prima/dopo e gli overall frame della tabella. Non è un confronto con None, uno zero inventato o una sostituzione derivante da età/staleness.

Nel giro 3 sono presenti ulteriori cambi reali, non sintetizzati:

| Ricezione raw `us` | Overall frame | Brake bias |
| ---: | ---: | ---: |
| 391848506 | 16030 | 54 |
| 392845449 | 16091 | 53 |
| 393842948 | 16151 | 51 |

Dall'inizio del giro cronometrato 1, i cambi nei pacchetti setup modificano **solo il byte 27**; gli altri byte del setup restano invariati a quelle transizioni. Nel prestart, a frame 870, era invece stato ricevuto un cambiamento più ampio di setup, prima del giro 1; il giro 1 resta correttamente ammesso sulla base del setup osservato alla partenza cronometrata.

Nel giro 2 il primo rifiuto arriva **9,854840 s dopo l'inizio del giro**. Nel giro 3 arriva **7,677822 s dopo l'inizio**, circa **3,701 s prima della prima pausa**. Le pause non causano dunque il rifiuto del giro 3. Le assenze temporanee di altri canali durante le soste non sono la transizione riportata nell'evento.

L'origine dell'azione che ha modificato il bias non è dimostrata: può essere verificata dal pilota sul proprio MFD/comandi. I dati provano il valore trasmesso dal gioco, non quale pulsante sia stato premuto né l'intenzionalità della modifica. Non si attribuisce il cambio all'applicazione o a un bug di mapping senza evidenza.

### Correttezza rispetto al contratto

[ComparisonConditions](../src/intelligence/analysis.rs) include setup, weather, TC, ABS e actual compound. Un cambiamento fra due valori osservati del setup durante il giro produce `comparison_conditions_changed`. Il confronto usa Option.zip: un campo mancante da solo non è trattato come un valore nuovo differente. [metadata.rs](../src/intelligence/analysis/metadata.rs) conserva il primo motivo con campo, valori e stamp; ulteriori cambi dello stesso giro non producono una cronologia illimitata di rifiuti duplicati.

La separazione dei riferimenti per setup/condizioni è documentata in [RIE_DESIGN](RIE_DESIGN.md) e nel [report di hardening](RIE_FOUNDATION_HARDENING_REPORT.md), sezione riferimenti. In questo contratto:

- **Validità ufficiale:** il gioco accetta il giro e il suo tempo; cambiare bias non implica un flag invalid_lap.
- **Conferma History:** il tempo è riconciliato con un record ufficiale, anche se il giro è escluso dai riferimenti.
- **Ammissibilità analitica/prestazionale:** il giro con setup modificato durante la percorrenza non costituisce un riferimento a condizioni costanti.
- **Riferimento confermato:** richiede anche ammissibilità, quindi Confirmed da solo non basta.

**Classificazione giri 2 e 3: EXPECTED BEHAVIOR. Nessun falso rifiuto dimostrato.** Sono giri ufficialmente validi e Confirmed, esclusi correttamente dai riferimenti secondo le regole attuali. Un eventuale requisito futuro per riferimenti con brake bias variabile richiederebbe una decisione esplicita sul contratto, non una hotfix per aumentare il numero di giri ammessi.

### Riferimenti effettivi

Il giro 1 ha bias **56** stabile durante il giro; il giro 4 ha bias **51** stabile. Entrambi sono ammessi e confermati, ma non appartengono allo stesso setup. `reference_sequence=4` e `confirmed_reference_sequence=4` identificano il riferimento principale finale; **`comparison=null` in tutti e cinque i risultati**. Il giro 4 non viene confrontato automaticamente con il giro 1 a condizioni differenti, coerentemente con il contratto.

Il riepilogo pace aggrega due giri ammessi; non prova un miglioramento causale o un confronto a setup costante. Questo è il motivo della copertura **PARTIAL** del controllo positivo di comparabilità: manca una coppia di giri ammessi e confermati con setup stabile e uguale. Non si pretende che i giri 2 o 3 debbano passare nonostante le variazioni reali.

## 4. Audit delle quattro pause

### Cronologia e clock

Le durate seguenti sono finestre osservate dal lifecycle: dal segnale/ultimo campione utile fino alla ripresa verificata. Non sono una misura del solo tempo durante cui il pilota ha tenuto aperto il menu.

| Episodio | Inizio RIE `us` | Fine RIE `us` | Durata | Evidenza | Clock EA Lap Data prima/dopo, s | Distanza prima/dopo, m |
| --- | ---: | ---: | ---: | --- | --- | --- |
| **Aggiuntiva nel prestart** | **220289624** | **221847910** | **1,558286 s** | FrozenGameClock | 63,353596 → 63,379436 | **−359,888 → −359,177** |
| Giro 3, prima annotazione dopo curva 2 | **395549468** | **399486882** | **3,937414 s** | FrozenGameClock | 237,079208 → 237,105148 | 550,078 → 552,201 |
| Giro 3, seconda annotazione dopo curva 7 | **418841323** | **481065806** | **62,224483 s** | GameSignal | 256,440857 → 256,475342 | 1659,021 → 1661,622 |
| Giro 3, breve sul rettilineo finale | **520819876** | **525189578** | **4,369702 s** | GameSignal | 296,063049 → 296,080017 | 4252,738 → 4255,374 |

Le tre finestre del giro 3 corrispondono per ordine e posizione alle annotazioni operative. La durata del lifecycle può includere attesa dei campioni e tempi di ingresso/uscita; non viene sostituita con le durate approssimative 2/60 s dichiarate dal pilota. La pausa finale resta **prima del traguardo**: il numero giro è 3 prima/dopo; il giro termina a 526624937 us, circa 1,435 s dopo la ripresa verificata.

Gli avanzamenti del clock EA alle riprese sono circa **25,841 / 25,940 / 34,485 / 16,968 ms**, con incrementi della distanza **0,711 / 2,123 / 2,601 / 2,636 m**. Rientrano nei limiti esistenti di continuità **250 ms e 50 m**. Non sono stati allargati limiti per spiegare le soste.

### Posizione, pacchetti e sorgenti

Nei frame esatti di ripresa la posizione normalizzata non è sempre disponibile. Per la verifica spaziale aggiuntiva sono state usate le reali osservazioni raw Motion immediatamente prima/dopo, **senza interpolazione**. Gli spostamenti orizzontali sono rispettivamente circa **1,423 / 3,188 / 3,893 / 3,951 m**, con lo stesso UID/player. I campioni Motion delimitano istanti leggermente diversi dai campioni Lap Data, quindi i due delta spaziali non devono essere identici.

| Episodio | Raw UDP ricevuti nella finestra | Massimo intervallo fra raw adiacenti attorno alla finestra |
| --- | ---: | ---: |
| Prestart | 23 | 0,518804 s |
| Giro 3, prima pausa | 23 | 3,464689 s |
| Giro 3, pausa lunga | 25 | **37,106516 s** |
| Giro 3, pausa finale | 14 | 4,004734 s |

Si osservano silenzi UDP e pacchetti sporadici; la pausa lunga non è un blackout continuo di 62 s di ogni tipo di pacchetto. Il game clock resta quasi fermo, con continuità fisica alla ripresa. Questi intervalli spiegano una sospensione verificata; non vengono convertiti in guida o attribuiti automaticamente a perdite della coda.

Le due pause `GameSignal` del giro 3 iniziano con un **segnale Live Swofty abbinato nel contesto Mixed**; il campo Session.paused UDP osservato in quegli istanti è false. La continuità viene comunque verificata sul **clock e sulla progressione EA**. Questo percorso è previsto dal lifecycle per il caso Mixed documentato. Non si presenta quel segnale come un gamePaused EA che non è stato osservato.

Alle riprese sono registrati brevi passaggi **Mixed → Udp con HUD Swofty → Mixed**; nel prestart Udp → Udp con HUD Swofty → Udp. Il fallback HUD non cambia il dominio analitico a un UID/clock Live indipendente. Durante i periodi senza frame EA non si inventa una timeline analitica Swofty continua.

Tutte le pause sono all'interno della **stessa cattura Manual** e fra Start e Stop; nessun riavvio del recorder. Il raw mostra oltre 37 s fra alcuni pacchetti durante la pausa lunga senza chiudere il file Manual. La rotazione fisica dei segmenti non crea un nuovo Capture ID o un contesto analitico diverso.

### Causa della quarta pausa

È la pausa **aggiuntiva rispetto alle tre annotazioni**, ma **prima nella cronologia**. Inizia 95,049692 s dopo l'inizio della finestra recorder e termina **17,889470 s prima del primo giro cronometrato**. Il progresso è ancora negativo e il timer giro vale 0 ms; si è nel prestart.

Il codice conserva il prestart senza creare un giro prestazionale. `end_suspension` incrementa `pauses` e `verified_pause_resumes` anche quando non esiste ancora `current`; aggiunge invece un PauseEvent al giro soltanto se il giro esiste ([lifecycle.rs](../src/intelligence/analysis/lifecycle.rs), `end_suspension`; [analysis.rs](../src/intelligence/analysis.rs), ramo prestart). Si ottengono quindi **4 sospensioni verificate globali, 3 eventi sul giro 3**. Non è una duplicazione delle tre pause intenzionali.

**Causa software dimostrata:** gap rispetto al campione Lap precedente, clock EA quasi congelato e continuità alla ripresa prima del primo giro. **Causa dell'azione umana non dimostrata:** i dati non distinguono un menu, focus, caricamento o altra sospensione del gioco. Classificazione **EXPECTED BEHAVIOR** del rilevamento/counter; nessun bug dedotto dal solo numero 4.

## 5. Integrità, replay e identità

| Controllo | Esito |
| --- | --- |
| Complete / integrity verified / perdite recorder | **true / true / 0** |
| Frame normalizzati / raw UDP | **178.879 / 198.212** |
| Segmenti e byte dei soli file segmento | **4 / 921.685.833 B** |
| Manifest, header, run, diagnostica, export, footer | ID e conteggi coerenti; nessun errore di registrazione/analisi |
| Replay normalizzato | **PASS: intera analysis identica a run ed export**, senza esclusioni o tolleranze |
| Reparse raw UDP | **PASS sulle invarianti**: stessi cinque tempi, validità, conferme, ammissioni, motivi e contatori pause 4/4 |
| Identità fisica EA | Unico UID **10916673142027627519** in tutti i 198.212 raw; track **6**, lunghezza **4371 m**, formato **2026**, game year **25**, TT **18**, player **0** |
| Contesto normalizzato | Una sessione, epoca **0**, generation **3**, timeline **0**; nessuna contaminazione con un UID Live |
| Discontinuità / source context mancante / perdita registrata | **0 / 0 / 0** |
| Flashback osservati | **0**; nessun evento raw FLBK, coerente con la dichiarazione del pilota |
| Protezione della cattura | **protected=true**, protection_locked=false, blocco **Protected dataset** |

Il parser è anche ricostruito dal solo flusso raw: quell'esecuzione riparte da generation locale **1**, mentre il contesto dell'acquisizione originale conserva **3**. La generation del parser non è un nuovo UID di sessione nel file. Il replay normalizzato conserva il contesto analitico originale. Rimane il limite già noto dei metadati CLI `CaptureIdentity.source_epoch_start/end=null`: run e frame conservano invece epoca 0. Non si dichiara uguaglianza integrale di quei metadati esterni ad `analysis`.

Il reparse raw **non è un secondo report identico in ogni campo**: sono conservate **397 differenze** di provenienza, disponibilità/qualità, contatori, generation locale e tempi di osservazione. In particolare, senza il segnale Live abbinato, le pause raw vengono classificate FrozenGameClock; l'inizio dell'ultima pausa si sposta al precedente campione EA, circa 158 ms prima. Durate ed etichette dipendono dall'evidenza disponibile; i quattro resume restano verificati e tempi/validità/ammissione dei cinque giri coincidono. Tutte le differenze sono disponibili in [raw-analysis-differences.json](../.cache/rie-v7-3-v6a-udp-audit-20261212-23220/raw-analysis-differences.json), senza nasconderle con una tolleranza.

Nel file sono presenti **136.284 frame Mixed e 42.595 Udp**, nessun frame analitico Swofty-only. I 27 frame con HUD Swofty mantengono timing EA. Il contatore `context_changes=1` corrisponde al contesto iniziale, non a una segmentazione a ogni pausa. Nessun sample_gap, progress_reversed o pause_resume_unverified è rimasto nei cinque giri.

La finestra acquisizione dichiara **178.879 pacchetti accepted, 46 duplicati, 0 malformed/unsupported/reset/nuove sessioni** su 198.212 ricevuti. Sono contatori con scope campionato, distinti dal conteggio fisico dei raw. Le fusioni rifiutate non sono perdite recorder: nel delta 55.716, composte da MissingLapProgress 40.504, LapDistanceMismatch 15.145 e LapNumberMismatch 67; i guardrail mantengono il dominio EA. L'audit non allenta le soglie per aumentare le fusioni.

Start Manual da Hotkey, Stop da UI; tutte le fasi fino a Saved verificato, **4,592524 s** per drain/finalizzazione/verifica di quattro segmenti. Journal senza eventi omessi. Non risulta un problema di Stop.

## 6. Diagnosi, gravità e regressioni

| Caso | Diagnosi / evidenza | Gravità e intervento minimo | Regressione pertinente |
| --- | --- | --- | --- |
| Giri 2/3 esclusi dopo conferma | Cambi raw reali di brake bias, freschi e anteriori alle pause; **EXPECTED BEHAVIOR** | Nessun nuovo bug/P0–P3 assegnato. Nessun hotfix; tenere costante il setup nel prossimo controllo positivo | Conservare il caso Confirmed ma non eligible dopo cambio BB e il caso assente/ripristinato uguale senza falso cambio |
| Quattro pause contro tre annotate | Una FrozenGameClock nel prestart, tre nel giro 3; **EXPECTED BEHAVIOR** | Nessun bug dimostrato. Distinguere counter globale, eventi di giro e intenzioni del pilota | Prestart con sospensione verificata, poi tre pause sul giro: globale 4, giro 3, nessuna invalidazione indebita del primo giro |
| Pause lunghe e gap UDP | Clock/spazio coerenti, resume verificati, Manual rimane aperto | Nessun difetto di integrità; preservare dati/clock e canali mancanti | Pause brevi/lunghe, vicine al traguardo, metadata reacquisition e UID invariato |
| Report raw diverso nei dettagli | Input/provenienza diversi, invarianti dei giri identiche | Differenza documentata, non regressione dimostrata. Nessuna riscrittura dell'originale | Separare uguaglianza normalizzata integrale dalle invarianti del reparse raw |
| Intenzionalità dei cambi BB | Non annotata, impossibile attribuire un pulsante dai soli dati analizzati | Ipotesi da chiarire sul controllo/MFD; nessuna causa software inventata | Prova reale controllata con BB costante e annotazione indipendente |

I test esistenti includono `missing_comparison_field_then_same_value_is_not_a_condition_change`, `preparation_conditions_before_the_timing_line_do_not_invalidate_the_timed_lap`, pause brevi/lunghe/frozen, pausa prima del traguardo e segnale Swofty documentato in Mixed. Non sono stati ricompilati o rieseguiti in questo audit. Per un eventuale intervento futuro si potranno aggiungere regressioni mirate sui casi elencati, senza alterare questi originali. **Nessun intervento al codice è giustificato ora.**

## 7. Requisiti chiusi, aperti e Validation Gate

**Nuove evidenze positive concluse nel caso osservato:** identità EA/pista e clock reali; cinque History coerenti; tre tempi indipendenti corrispondenti; invalidazione intenzionale correttamente latched e confermata; tre pause del giro 3 con resume coerenti, inclusa lunga e prima del traguardo; quarta sospensione spiegata; salvataggio Manual reale con quattro segmenti, replay integrale e zero perdite recorder.

**Ancora aperto nel controllo V6-A:** una coppia positiva di giri Confirmed, ammessi e confrontabili con identico setup costante, incluso un giro con pause. In questo file i soli ammessi hanno BB 56 e 51. I rifiuti corretti non sostituiscono quella prova positiva e non si rimuove il vincolo per ottenerla.

**Restano aperti i criteri reali più ampi:** Flashback/rollback e loro confini, interruzione controllata, modalità/piste modificate secondo protocollo, online/traffico/privacy, endurance e prestazioni misurate, sufficienza complessiva delle condizioni e annotazioni per il coach. La revoca tardiva tramite History di un riferimento già ammesso non è provata dall'invalidazione live del giro 5. La rotazione reale su quattro segmenti è ora documentata, ma circa nove minuti di cattura non certificano l'endurance richiesta. I limiti storage/ambiente e gli altri test non eseguiti del precedente audit rimangono tali.

Riferimenti di valutazione: [Validation Progress](RIE_V7_3_VALIDATION_PROGRESS.md), [piano reale v7.3](RIE_V7_3_REAL_WORLD_TEST_PLAN.md), [gate di stabilizzazione](RIE_STABILIZATION_GATE.json), criteri 7–8, e [DATASET_GUIDE](DATASET_GUIDE.md). Non vengono riscritti gli snapshot storici del gate.

**Validation Gate: CLOSED. Fase 2: CLOSED, non autorizzata.** La conferma di due riferimenti e dei tempi ufficiali è un avanzamento reale; non soddisfa da sola tutti i prerequisiti del gate né autorizza il coach.

## 8. Un solo prossimo test prioritario

**V6-A controllato con brake bias costante: due giri puliti/confermati, secondo con pause, su UDP/Mixed Canada e Recorder Manual.**

1. Usare la stessa release validata e il percorso UDP/gateway esistente. Prima della prima linea cronometrata impostare **brake bias 51%**, lasciando invariati gli altri setup/assistenze/condizioni durante i due giri. Annotare o filmare MFD e tempi ufficiali; non modificare porte, mapping o codice.
2. Avviare la cattura prima della linea cronometrata del primo giro del controllo e registrare un primo giro pulito completo senza pause. Eseguire il secondo giro pulito con pausa breve circa **2 s** e lunga circa **60 s**, mantenendo il bias fermo. Nessun Flashback intenzionale o Reset acquisition nella cattura.
3. Proseguire nel giro successivo per consentire la conferma History; annotare i due tempi e la validità prima di leggere RIE. Stop & Save, attendere Saved verificato, esportare e proteggere il nuovo ID. Conservare tutti i file e le note.

La valutazione cercherà due History Confirmed, setup effettivamente costante e un confronto con riferimento compatibile, oltre alla continuità delle pause. Se il bias cambia ancora senza azione intenzionale, conservarne la traccia MFD/comandi: non si attribuirà automaticamente il fenomeno a RIE. Questa è una prova positiva mirata, non un'autorizzazione ad aprire Fase 2 dopo un solo esito verde.

## 9. Conservazione e limiti dell'audit

Nessuna modifica Rust, refactoring, build, UI, impostazione, registro Protected o registrazione. Nessuna cancellazione, migrazione, avvio/arresto di F1/Swofty, commit/push o sviluppo v7.4/Fase 2. Le sole modifiche documentali sono questo file nuovo e la sezione corrente di `docs/PROJECT_STATUS.md`; i precedenti audit, Validation Progress e gate storici restano immutati.

L'ispezione Python è una lettura aggiuntiva, non un'altra acquisizione indipendente. Il ledger iniziale è controllato contro osservazioni clock/spazio, codice, replay ufficiale e tre pause persistite; non è una stima delle intenzioni del pilota. Le prove indipendenti di guida restano quelle fornite nel task. Verifica delle impronte prima/dopo: [preservation-after.json](../.cache/rie-v7-3-v6a-udp-audit-20261212-23220/preservation-after.json).
