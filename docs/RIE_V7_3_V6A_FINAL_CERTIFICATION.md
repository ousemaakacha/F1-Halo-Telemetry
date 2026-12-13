# RIE v7.3 — Certificazione finale del controllo positivo V6-A

Data: **12 dicembre 2026**, Europe/Rome. Verifica di codice, release e registrazioni in sola lettura.

## 1. Decisione e perimetro

**V6-A controllato: PASS. Validation Gate globale: CLOSED. Fase 2: CLOSED, non autorizzata.**

La cattura dimostra due giri ufficialmente validi, confermati dalla History e ammissibili, con setup compatibile e costante durante la percorrenza. Il secondo giro conserva due pause verificate e genera un confronto effettivo di **+400 ms** rispetto al primo. Brake bias reale: **56%**, non 51%.

Il PASS riguarda questo controllo positivo e chiude la specifica lacuna della coppia confrontabile dell'[audit V6-A precedente](RIE_V7_3_V6A_UDP_AUDIT.md). Non certifica tutte le combinazioni di pausa/Flashback, tutti i modi di gioco o il gate complessivo. I criteri non sono stati modificati.

| Identificativo | Valore verificato |
| --- | --- |
| Algoritmo | `rie-deterministic-7.3` |
| Build recorder, analisi ed export | `rie-07bcea3df586-0.2.0-a50540438087317f-release` |
| Capture ID | **`18f093f59fe32a24-39ac`** |
| Processo originale / modalità | **14764 / Manual** |
| Report | [sessione-1797099282018-14764-2.report.json](../exports/sessione-1797099282018-14764-2.report.json) |
| Radice registrazione | [sessione-1797098934467-14764-0.f1rie](../exports/sessione-1797098934467-14764-0.f1rie) |
| Pista / modo EA | Canada, track **6**, **4371 m**, Time Trial **18** |
| Formato / game year / formula / team / player | **2026 / 25 / 13 / 488 / 0** |
| UID EA canonico | **9261987868203334670** |
| Epoca / generation originale / timeline | **0 / 2 / 0** |

Source AUTO e assenza di Flashback intenzionale sono la baseline dichiarata dall'operatore. I file dimostrano l'uso effettivo di UDP e Mixed con Swofty SDK 10; non costituiscono una nuova osservazione della selezione nella UI. Nessun evento raw `FLBK` è presente e i contatori Flashback sono zero.

## 2. Metodo e fonti

Sono stati confrontati report, `.run.json`, `.diagnostics.json`, manifest, entrambi i segmenti, journal incorporati, log applicativi PID 14764 e registro Protected. I pacchetti EA originali Car Setup, Session History, Lap Data e Motion sono stati letti senza riscriverli.

È stata usata esclusivamente la CLI release già validata:
`.cache/rie-v7-3-20261210-6a1e/target/release/race-intelligence.exe`.
SHA-256: `153ca90478435f9b85a669bc0d107641c7cd673a11639653ca275aa15a5c5a10`.

I comandi `analyze`, `timeline`, `reparse-udp` e due `storage-inventory` da processi CLI distinti hanno restituito exit code 0. Comandi esatti e durate sono in [commands.json](../.cache/rie-v7-3-v6a-final-20261212-14764/commands.json). Gli output nuovi sono esclusivamente in `.cache/rie-v7-3-v6a-final-20261212-14764/`.

L'ispezione aggiuntiva ricostruisce osservazioni e finestre lifecycle; il replay ufficiale verifica il formato e l'integrità della cattura. Non sono nuove misurazioni indipendenti di guida. I risultati preliminari forniti nella richiesta sono stati ricavati nuovamente dai file, senza assumerli corretti. Evidenze e **36 controlli diagnostici superati**: [certification-evidence.json](../.cache/rie-v7-3-v6a-final-20261212-14764/certification-evidence.json); dettaglio raw: [capture-inspection-final.json](../.cache/rie-v7-3-v6a-final-20261212-14764/capture-inspection-final.json).

## 3. Due giri: validità, conferma e ammissione

| Proprietà | Giro 1 | Giro 2 |
| --- | --- | --- |
| Sequenza / numero analitico / numero History | **1 / 1 / 1** | **2 / 2 / 2** |
| Tempo analitico e History EA | **71896 ms — 1:11.896** | **72296 ms — 1:12.296** |
| Flags raw di validità History | **15 / 0x0F**, lap valido | **15 / 0x0F**, lap valido |
| `official_game_validity` / `confirmation` | **Confirmed / Confirmed** | **Confirmed / Confirmed** |
| `telemetry_integrity` | **Coherent** | **Coherent** |
| `eligible` / `performance_reference_eligible` | **true / true** | **true / true** |
| `confirmed_reference_eligible` | **true** | **true** |
| `descriptive_analysis_eligible` | **true** | **true** |
| Motivi/eventi di rifiuto | Nessuno | Nessuno |
| Pause trattenute / resume verificati | **0 / 0** | **2 / 2** |
| Campioni spaziali / input allineati / posizioni allineate | **782 / 782 / 782** | **791 / 791 / 791** |
| Inizio / completamento, clock acquisizione us | **498668512 / 570570665** | **570570665 / 730176129** |
| Prima corrispondenza History, us | **571333632** | **730592471** |

L'ultimo aggiornamento raw Session History che introduce il giro 2 arriva a **730592471 us**, clock EA **174,950378 s**, frame **10517**, player 0 e UID canonico. Contiene entrambi i tempi e tutti i bit di validità sopra indicati. La conferma arriva dopo la chiusura analitica: non viene dedotta dalla sola disponibilità di un tempo.

La validità ufficiale, la corrispondenza History e l'ammissibilità sono quindi verifiche distinte, tutte positive. `reference_sequence=1` e `confirmed_reference_sequence=1`; il giro 2 è anch'esso ammissibile come riferimento confermato, ma non sostituisce il primo, più veloce.

Non risultano altri giri completi invalidati o rifiutati. È presente un **giro 3 incompleto**, con 416 campioni e ultimo progresso circa 2289,497 m: non è promosso a giro completato o confermato.

## 4. Setup e condizioni effettive

Sono stati esaminati **432 pacchetti EA Car Setup**, player 0. Per il formato 2026 il record auto occupa 50 byte dopo l'header da 29 byte; il brake bias si legge al byte `29 + 50 * player + 27`.

Il primo setup catturato, a **468526571 us**, ha BB **57%**. A **480034429 us**, frame EA **690**, clock EA **11,705418 s**, il setup cambia e il BB diventa **56%**. Questa variazione avviene **18,634083 s prima dell'inizio del giro cronometrato 1**. Dopo quel punto non cambia alcuno dei 50 byte del record Car Setup osservato. Il valore finale catturato è 56%.

Durante entrambi i giri il setup tipizzato completo è identico:

| Campo | Valore comune |
| --- | --- |
| Ali / differenziale on-off / engine braking | **33–30 / 80–35% / 50%** |
| Camber anteriore-posteriore / toe | **−3,5°–−2,0° / 0,0°–0,1°** |
| Sospensioni / barre / altezze | **38–10 / 6–8 / 22–46** |
| Pressione freno / brake bias | **100% / 56%** |
| Pressioni pneumatici, ordine vettore registrato | **21,5 / 21,5 / 24,3 / 24,3 psi** |
| Ballast / fuel load setup | **6 / 10 kg** |
| Compound effettivo / meteo / traction control / ABS osservati | **16 / 0 / 0 / true** |
| Temperature pista / aria osservate | **32°C / 22°C** |
| Carburante effettivo osservato | **10 kg** in entrambi |

Il contratto [ComparisonConditions](../src/intelligence/analysis.rs) confronta setup completo, meteo, TC, ABS e compound. I valori disponibili restano costanti in entrambi i giri. Il codice ammette il confronto soltanto fra giri eligible con condizioni uguali; non è stata allentata questa regola.

Nel giro 2 ci sono **4 frame senza setup** e **16 senza resources/tyre_state**, attorno alle riacquisizioni. Restano assenze esplicite: non diventano cambi di BB/assistenze/compound. Il valore riacquisito coincide con quello precedente; non risultano variazioni osservate durante i giri. Il giro 1 ha setup disponibile su tutti i 27194 frame della sua finestra, il giro 2 su 27357 di 27361.

L'età pneumatici osservata passa da 0 al giro 1 a 0–1 nel giro 2. Questo campo non appartiene a ComparisonConditions; non dimostra uno stato fisico identico delle gomme né autorizza conclusioni causali da coach. La certificazione riguarda la compatibilità prevista dal contratto RIE e le condizioni realmente disponibili, senza riempire i silenzi di telemetria.

## 5. Confronto prestazionale

**Confronto generato e corretto:** `reference_sequence=1`, `total_delta_ms=400`, ossia **72296 − 71896 = +400 ms**.

Il confronto contiene **872 punti di trace** e **42 microsettori**. La trace va da **5 a 4365 m**, con delta cumulativo fra **−58,551730 e +407,596350 ms**. Non compaiono incrementi di 8 o 79 secondi attribuibili alle pause. L'ultimo punto vale **386,464092 ms**; non è il traguardo a 4371 m. Il punto della griglia a **2745 m** non è pubblicato.

I microsettori coprono **100–4300 m**; la loro somma è **351,642125 ms**. Questi valori parziali non devono uguagliare il delta totale ufficiale. [compare](../src/intelligence/analysis.rs) pubblica trace/microsettori solo dove entrambi i giri offrono i campioni richiesti; il totale usa i tempi completi. Nessun estremo mancante è stato extrapolato e il punto assente non viene attribuito automaticamente a una pausa.

Anche il reparse raw riproduce **l'intero oggetto comparison identico**, inclusi trace e microsettori. Questo non implica identità integrale delle due analisi, come precisato nella sezione 7.

## 6. Pause: osservazioni e continuità

Sono presenti **esattamente due sospensioni**, entrambe nel giro 2, entrambe con `continuity_verified=true`. I timestamp sotto sono microsecondi del clock di acquisizione, non secondi di gioco.

| Finestra | Inizio us | Fine us | Durata osservata | Evidenza |
| --- | ---: | ---: | ---: | --- |
| Prima | **630939112** | **639069913** | **8,130801 s** | **GameSignal** |
| Seconda | **647275656** | **726338441** | **79,062785 s** | **FrozenGameClock** |

| Continuità alle riprese | Prima | Seconda |
| --- | --- | --- |
| Clock EA Lap prima/dopo, s | **162,444397 / 162,462036** | **170,668259 / 170,693893** |
| Incremento clock EA | **17,639160 ms** | **25,634766 ms** |
| Distanza giro prima/dopo, m | **3530,530762 / 3531,969727** | **4087,704590 / 4089,748535** |
| Incremento distanza | **1,438965 m** | **2,043945 m** |
| Timer giro prima/dopo | **60226 / 60243 ms** | **68444 / 68460 ms** |
| Spostamento orizzontale raw Motion che delimita la ripresa | **2,877761 m** | **3,061548 m** |
| Raw UDP ricevuti nella finestra | **14** | **21** |
| Massimo gap fra raw adiacenti attorno alla finestra | **7,796900 s** | **78,598085 s** |

Clock e progressione rispettano i limiti esistenti di **250 ms e 50 m**. Numero giro 2, UID EA, epoca e timeline restano invariati. Nessuna pausa attraversa il traguardo. Il limite di prossimità al confine rimane 25 m.

Alla prima sospensione il segnale `pause=true` proviene da **Swofty abbinato nel contesto Mixed**; `Session.paused` UDP osservato è false. La continuità della ripresa è provata dal clock/progresso EA. Alla seconda il segnale esplicito osservato non è true: il lifecycle verifica **FrozenGameClock**, senza inventare un segnale EA di menu.

Le posizioni normalizzate agli esatti frame di ripresa sono assenti. La verifica spaziale aggiuntiva usa le osservazioni raw Motion reali più vicine prima/dopo, con lo stesso UID/player e senza interpolazione. I loro intervalli differiscono leggermente da quelli Lap Data: i due delta spaziali non devono coincidere.

Si osservano silenzi UDP con pacchetti sporadici. Alle riprese il percorso è Mixed, poi **Udp con HUD Swofty e contesto EA trattenuto**, poi Mixed. Il fallback HUD non trasferisce il timing a un UID Live indipendente. I gap non sono convertiti in guida né in perdite recorder prive di marker.

Le durate sono finestre osservate dal lifecycle, **non tempi esatti di permanenza umana nel menu**. Il tempo History resta 72,296 s; non viene sostituito con una sottrazione fra clock di parete e pause. Il recorder Manual rimane nella stessa cattura durante entrambe le sospensioni, inclusa quella oltre 30 s; nessuna chiusura o ripartenza intermedia.

## 7. Integrità, journal, replay e domini

| Controllo | Esito |
| --- | --- |
| Frame normalizzati / raw UDP | **81728 / 90199** |
| Complete / integrity verified / dropped inputs | **true / true / 0** |
| Segmenti | **2**, completi, header e footer coerenti |
| Byte segmento 0 / segmento 1 / totale | **268429755 / 150452085 / 418881840 B** |
| Gruppo completo, inclusi sidecar/report | **6 file / 420006816 B** nell'inventario |
| Segmenti mancanti/incompleti, coda troncata, manifest mancante | **Nessuno** |
| Errori analisi / registrazione | **null / null** |
| Export | **Finalizzato**, Capture ID corretto |
| Replay normalizzato ufficiale | **Intera `analysis` identica a run ed export**, senza esclusioni o tolleranze |

La cattura non richiede recupero. Manifest, parti, run, diagnostica e report devono restare insieme.

### Journal Stop e permanenza Manual

Nel report sono presenti **22 eventi, 0 omessi**: un Start **Hotkey**, uno Stop **Ui** e due richieste Export **Ui**, sempre per questa cattura una volta aperta. La diagnostica contiene i primi 13 eventi identici, fino a Verifying; il report successivo contiene anche Saved ed Export. Non è un disallineamento di stato.

| Passo Stop, Command ID 2 | Timestamp us |
| --- | ---: |
| Richiesto | **773482054** |
| Enqueued / StopRequested | **773482057** |
| Worker received / accepted | **773507010 / 773507019** |
| Draining | **773507023** |
| Finalizing | **773507028** |
| Verifying | **773534258** |
| Completed, Saved · verified | **775297168** |

Latenza ingresso worker: **24956 us**; richiesta Stop fino a Saved verificato: **1,815114 s**. Non risultano Start/Stop intermedi durante le pause. Le due richieste Export hanno Command ID 3 e 4; si certifica il report finale indicato, senza assumere la presenza di un ulteriore export storico. Sono presenti soltanto i sei file correlati del processo/cattura descritti sopra.

### Separazione EA/Swofty

L'analysis normalizzata contiene **quattro contesti**, che non vanno nascosti:

1. Contesto UDP iniziale incompleto, UID 0, generation 1: **nessun giro o riferimento**. Nessun raw EA ha UID 0.
2. Contesto Swofty UID **84644461352663**, generation **9223372036854775810**, compound 8: **nessun giro o riferimento**.
3. Stesso dominio Live, compound 16: **nessun giro o riferimento**.
4. Contesto canonico EA UID **9261987868203334670**, generation 2: **entrambi i giri e il confronto**.

I 305 frame iniziali sono 140 del contesto UDP incompleto e 165 Live. Gli altri **81423 frame** mantengono l'identità EA; durante i due giri cronometrati non cambia il contesto. Tutti i **90199 raw UDP** hanno lo stesso UID EA canonico. I frame complessivi per sorgente sono **69979 Mixed, 11584 Udp e 165 Swofty**. I 187 frame con HUD Swofty includono fallback EA: HUD e dominio analitico sono campi distinti.

`context_changes=4` conta i contesti iniziali, non quattro frammentazioni dei due giri. Discontinuità, source context mancante, invalid frames, progress reversal, gap observations e interruption episodes sono zero. Le due prime mancate corrispondenze History vengono confermate successivamente; non rimangono record ufficiali senza giro analitico trattenuto.

### Reparse raw: invarianti e differenze conservate

Il reparse raw usa solo i pacchetti EA, produce **81423 frame e un contesto** con generation locale 1. Conferma gli stessi tempi, flags/validità, ammissioni, due resume e comparison integrale. Non riproduce i 305 frame iniziali né il segnale Live abbinato.

Di conseguenza la prima pausa raw è FrozenGameClock, **630781309–639069883 us**, durata **8,288574 s**; la seconda termina a **726338419 us**, 22 us prima del frame normalizzato corrispondente. Esistono **129 differenze** fra i due contesti EA completi, in generation, provenienza/capability, qualità, disponibilità e timestamp. Sono conservate in [raw-final-context-differences.json](../.cache/rie-v7-3-v6a-final-20261212-14764/raw-final-context-differences.json). Non si dichiara uguaglianza integrale raw/normalizzato.

Resta il limite diagnostico noto: `CaptureIdentity.source_epoch_start/end` della CLI sono null, mentre run, report e frame originali conservano epoca 0. È distinto dall'uguaglianza integrale di `analysis` richiesta e verificata.

## 8. Protezione persistente

**PASS:** entrambe le scansioni indipendenti leggono `protected=true`, `protection_locked=false`, `complete=true`, `verified=true`, nessuna dipendenza irrisolta e `deletion_block="Protected dataset"`.

Il registro `exports/.f1rie-protection.json` esiste, è JSON valido schema 1, contiene l'ID esatto e non presenta duplicati. SHA-256: `9ad3b0db6f597b2142633124a2f02b11a6bfe2acc4c945a13b16aa574c161d3c`.

La protezione modificabile persistente è indipendente da `protection_locked`, riservato ai blocchi immutabili. Non serve locked=true per superare questo criterio. La protezione è stata riletta dal disco senza modificarla; nessun tentativo di cleanup o nuova riapertura dell'app è stato eseguito dall'audit.

## 9. Requisiti chiusi, limiti e gate globale

**Chiusi da questa cattura:** controllo positivo prima mancante con due giri Confirmed, eligible e compatibili; confronto effettivo +400 ms; setup/BB costanti durante i due giri; pausa breve e lunga nel secondo giro con continuità EA verificata; permanenza del recorder Manual, Saved verificato, export associato, replay integrale e protezione persistente del nuovo ID.

La precedente esclusione dei giri con BB variabile resta corretta e documentata nell'audit storico. Questa prova aggiunge il caso positivo senza riscriverlo. Restano valide nel proprio perimetro le prove già concluse Manual/Hotkey, Automatic/Hotkey, Cold Start e protezioni documentate in [Validation Progress](RIE_V7_3_VALIDATION_PROGRESS.md) e [Post Audit Update](RIE_V7_3_POST_AUDIT_UPDATE.md).

**Ancora aperti:** Flashback/rollback reali con target, singolo/doppio/oltre traguardo; interruzioni controllate e riconnessione durante sospensione Automatic; estensione alle modalità/piste modificate; online/traffico/privacy; endurance reale dello stint previsto, non una cattura di circa 5 minuti; FPS/frametime del gioco e latenza ottica indipendenti; sufficienza complessiva delle condizioni/annotazioni per coach. La revoca tardiva tramite History di un riferimento già ammesso non è dimostrata da questo test o dalla precedente invalidazione live.

Restano inoltre i limiti storage/ambiente del vecchio audit: percorso GUI conferma/rifiuto cleanup su dati sacrificabili, symlink fisico bloccato dal privilegio Windows 1314, power loss/hot unplug e filesystem diversi non certificati. Non vengono riclassificati come PASS.

**Anomalie/limiti del campione:** tre contesti iniziali senza giri; BB iniziale 57% cambiato prima del primo giro; brevi assenze di canali; copertura parziale trace/microsettori; differenze raw documentate; epoche CLI null note. Nessun nuovo errore P0/P1 dimostrato nei percorsi esaminati. Nessun hotfix giustificato.

Il [gate di stabilizzazione](RIE_STABILIZATION_GATE.json), criteri 7–8, lo [snapshot v7.3](RIE_V7_3_VALIDATION_GATE.json), il [piano reale](RIE_V7_3_REAL_WORLD_TEST_PLAN.md) e il [DATASET_GUIDE](DATASET_GUIDE.md) mantengono requisiti residui obbligatori. **Validation Gate globale CLOSED; Fase 2 CLOSED.** Gli snapshot storici non sono stati modificati.

## 10. Un solo prossimo test reale prioritario

**Sottoprova V6-B: un Flashback singolo entro lo stesso giro, offline, UDP + Live/Mixed.** È il prossimo caso minimo di rollback non ancora validato; non ripetere V6-A.

1. L'utente usi la stessa release e il percorso UDP/Swofty esistente, in una sessione offline con Flashback consentito, per esempio prove libere GP. Mantenga auto, pista, setup e assistenze costanti; niente Reset acquisition durante la cattura. Non cambiare porte o mapping. Annotare la modalità reale e se il contesto è Mixed oppure solo UDP.
2. Avviare Recorder Manual prima del primo giro del controllo. Completare un giro pulito e attendere la relativa History. Nel giro successivo effettuare **un solo Flashback**, con destinazione alcuni secondi prima nello stesso giro, lontano da traguardo e box. Annotare/video il numero giro, posizione/clock prima dell'azione, target e ripresa, più la validità ufficiale.
3. Proseguire con un nuovo giro pulito e il passaggio necessario alla conferma History. Stop & Save, attendere Saved verificato, esportare e proteggere il nuovo ID. Conservare gruppo completo e note originali.

La successiva verifica cercherà evento/target EA reali, rollback sulla sola timeline corretta, un solo ramo trattenuto, esclusione dei dati interessati dal Flashback e nessun confronto concatenato al ramo scartato. Il risultato non certificherà automaticamente Flashback doppio, oltre traguardo o tutto V6-B.

## 11. Conservazione e verifiche finali

Sono stati congelati **577 file originali**, inclusi tutti i **286 file di exports**, sorgenti, impostazioni, protezioni, documenti preesistenti e tre eseguibili release. I **129 input della release** coincidono con le impronte già validate. Verifiche finali SHA-256, dimensioni, mtime e identità fisiche: [preservation-after.json](../.cache/rie-v7-3-v6a-final-20261212-14764/preservation-after.json).

Le sole modifiche documentali intenzionali sono questo file nuovo e la sezione corrente di `docs/PROJECT_STATUS.md`. Il testo storico da «Recorder e storage RIE v7.3» in poi resta identico byte per byte; gli altri originali restano invariati. Le modifiche preesistenti del working tree sono conservate.

Nessuna modifica Rust/UI, build, refactoring, impostazione, registro Protected, cattura o dataset storico. Nessuna cancellazione, migrazione, avvio/arresto di F1/Swofty, commit/push, v7.4 o Fase 2. I controlli fmt/check/Clippy/test/release/benchmark precedenti non sono stati rieseguiti: questo audit modifica soltanto documentazione e usa gli eseguibili già validati.
