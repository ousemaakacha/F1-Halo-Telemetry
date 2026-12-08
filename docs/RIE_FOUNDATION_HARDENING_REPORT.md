# Race Intelligence Engine — Foundation Hardening & Driving Coach Readiness

**7 dicembre 2026 — Europe/Rome.** Applicazione nativa Rust/Win32 `0.2.0`;
algoritmo `rie-deterministic-4`; Frame/header schema 2, lettura schemi 1–2.
Base effettiva: `8be676863417bc4441b86130c4bf4f655ec84c77`, branch
`feature/swofty-telemetry`, più questo working tree. Il precedente report usava
un riferimento Git diverso: il repository è stato verificato nuovamente.

## 1. Risultato e portata

Il consolidamento tecnico comprende correzione della selezione input nel misto,
associazione temporale limitata, diagnostica per stamp sorgente, contratto
opzionale esteso, riconciliazione History, recorder segmentato/manifest, replay
compatibile, reprocessing UDP, bundle e procedura di acquisizione. **291 test,
sei benchmark, build Release e prove native sintetiche sono passati.**

Le quattro catture storiche conservano sette giri ammessi e i rispettivi tempi.
I raw consentono di recuperare gli input EA effettivamente registrati nelle
due catture miste: la scarsità precedente non era soltanto assenza alla sorgente.
Questo è un risultato offline, **non una nuova sessione live validata**.

Non sono stati introdotti Driving Coach live, Battle Assistant tattico, VRE,
Adaptive Learning, LLM, servizi cloud, reti neurali o sistemi conversazionali.
La prima osservazione di frenata è specificata in
[DRIVING_COACH_V1.md](DRIVING_COACH_V1.md), senza detector o consigli promossi.

Le modifiche documentali iniziali e il precedente
`RACE_INTELLIGENCE_STATUS_REPORT.md` sono stati preservati. La loro impronta è
stata controllata prima dell'aggiunta di questo registro. Nessuna cattura in
`exports` è stata riscritta; report e prove sono in `.cache/rie-hardening`.

## 2. Cause individuate e correzioni

### Input UDP sostituiti per la visualizzazione

`merge_local` conservava già l'intero `CarTelemetry` UDP in `udp_temperatures`
prima di preferire Live per l'HUD. L'adapter RIE leggeva invece `telemetry`,
quindi prevalentemente pedali Live, mentre Lap Data rimaneva EA. La verifica
di sorgente/frame li escludeva correttamente, ma ignorava la copia EA disponibile.

Ora l'adapter preferisce quella copia UDP fresca per il clock EA, mantenendo
frame, età e sorgente originali. Se manca, Live rimane dichiarato Live e non
diventa un input EA per somiglianza del numero frame. Anche Status UDP mantiene
una copia separata per i nuovi canali fisici; la priorità degli HUD è conservata.

### Ordine di arrivo e ripubblicazioni

Lap Data, Motion e Telemetry vengono pubblicati in momenti diversi. Uno Snapshot
intermedio può non contenere ancora gli input dello stesso frame. È stato
aggiunto un buffer limitato a 64 stamp/campioni recenti, per completare campioni
con **stessa sorgente, frame e identità/timeline**, ricezione coerente e limiti
esistenti: 50 ms di scarto, 250 ms di età massima per l'associazione.
Nessuna interpolazione temporale fra Live ed EA e nessun aumento delle tolleranze.
Coordinate/input non associabili restano indisponibili.

La deduplicazione distingue anche ripubblicazioni alternate UDP/Live. Conta
stamp `sorgente + frame + ricezione` nello stesso contesto, non righe di Snapshot
come misure fisiche indipendenti. La capacità di deduplicazione è esplicita: 64
stamp per canale. Il buffer non certifica indipendenza statistica dei campi SDK.

### Condizioni durante la preparazione

Il reprocessing integrale della seconda TT ha esercitato un falso scarto del
nuovo controllo condizioni: TC passava 2→0 a `166682425 µs`, con distanza ancora
`−956,565 m`; ABS cambiava prima della partenza cronometrata. Queste variazioni
di preparazione non appartengono al giro utile. Ora le condizioni iniziali
vengono fissate al passaggio alla parte cronometrata. I cambi noti durante il
giro restano esclusi. La regressione dedicata falliva prima della correzione;
il raw replay torna ad ammettere il giro da **97.013 ms**.

## 3. Copertura reale prima/dopo

Confronto fra baseline v3 e `recover-udp-inputs` v4. Quest'ultimo conserva tutti
i frame storici e sostituisce soltanto input con raw EA associabile per UID,
vettura, formato, frame esatto e ricezione. Il replay normalizzato originale v4,
senza recupero raw, conserva i conteggi diretti precedenti: non inventa il canale
che il vecchio adapter non aveva salvato.

| Cattura del 6 dicembre | Osservazioni giro | Input diretti prima | Dopo recupero raw | Copertura osservazioni prima → dopo |
|---|---:|---:|---:|---:|
| TT `183001-859` | 82.599 | 51.257 | 51.257 | 62,055% → 62,055% |
| TT `194452-698` | 61.060 | 37.892 | 37.892 | 62,057% → 62,057% |
| Race `223928-550` | 143.129 | 1.734 | 102.649 | 1,211% → 71,718% |
| FP1 `230605-591` | 86.631 | 1.399 | 62.543 | 1,615% → 72,195% |

Queste percentuali includono ripubblicazioni. Il nuovo indicatore per stamp
Lap Data unici durante la guida, con associazioni dirette o tardive, distingue
quel denominatore:

| Cattura | Stamp lap unici | Associati su originali v4 | Associati dopo recupero | Copertura stamp dopo |
|---|---:|---:|---:|---:|
| TT `183001` | 15.676 | 15.676 | 15.676 | 100% |
| TT `194452` | 12.567 | 12.567 | 12.567 | 100% |
| Race `223928` | 20.234 | 387 | 20.233 | 99,995% |
| FP1 `230605` | 12.040 | 275 | 12.039 | 99,992% |

Un campione per ciascuna cattura mista rimane non associato: non è stato riempito.
Sono recuperate **100.915 osservazioni input** in gara e **61.155** in FP1,
anche fuori dal sottoinsieme positivo usato nella prima tabella. Non sono
altrettante nuove misure indipendenti. In gara i due confronti producono ora
**1.863 punti con delta input** contro zero; la singola FP1 ammessa non offre
un secondo giro ammesso da confrontare. Nessuna di queste quantità è accuracy.

Diagnostica globale/per sessione: disponibilità, stamp unici, duplicati,
associazioni, sorgenti, mancanza lap clock, differenza sorgente/frame, scadenza,
scarto ricezione, età, intervalli e scarti dei clock di gioco quando disponibili.
I gruppi lenti dichiarano un proprio budget e non sono trattati come pedali
disallineati. Gli stamp per pacchetto assenti nei vecchi Frame restano assenti.

## 4. Contratto dati e Swofty-only

Frame v2 aggiunge steering, dinamica/orientamento/velocità mondo, MotionEx,
temperature/pressioni/usura, mescola effettiva/visuale/età, fuel/ERS, setup,
TC/ABS, meteo/temperature/stato sessione e History, tramite gruppi opzionali.
Unità, limiti, sorgente e freschezza sono conservati. Il dettaglio effettivo
e gli algoritmi futuri sono nella [Capability Matrix](DATA_CAPABILITIES.md)
e nei [requisiti](DATA_REQUIREMENTS.md).

Sono state rilette le strutture ufficiali
[EA 2025](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/5/F1%2025%20Telemetry%20Output%20Structures.txt),
[EA 2026](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/8/2026%20Season%20Pack%20Telemetry%20Output%20Structures%20%281%29.txt)
e [API Live Swofty](https://launcher.swofty.net/reference/std/live.html).
Le G 2026 quantizzate restano Int16 nativi perché la scala non è provata;
wheel speed resta nativo perché l'unità non è specificata nelle strutture
consultate. Non sono promossi automaticamente a grandezze fisiche per diagnosi.

Il bridge trasportava già `car_detail`: ora il reader usa LAP_TIMES, PROGRESS,
validità e stato pit solo con maschere/vehicle ID coerenti. WORLD alimenta
coordinate e velocità, senza inventare orientamento radar; SPEED conserva il
float in m/s e STEER è opzionale. L'ABI resta invariata, con nuovi assert C
compilati e fixture rigenerate identiche. Le build senza gruppi verificati
mantengono assenze esplicite; nessun FORCE o accesso al processo aggiunto.
Gruppi mescola/risorse interamente vuoti restano assenti. Pausa/spettatore nel
canale condizioni richiedono entrambe le maschere HUD/WATCHED fresche; un test
verifica separatamente la mancanza di ciascuna maschera.

**Swofty-only resta parziale**: il solo nome pista non è identità stabile;
flag, condizioni e altri prerequisiti possono mancare. Non vengono abilitati
riferimenti o coaching dipendenti da dati insufficienti. UDP resta sorgente
ufficiale/fallback. G parziali Live, assistenze complete e altri dettagli
fisici non sono dichiarati interamente normalizzati.

## 5. Session History e riferimenti

Il parser conserva tutti i record completati, con tempi e validità, mantenendo
il riassunto legacy per il TT HUD. Il RIE ha una riconciliazione propria:
indice giro noto fuori TT; in TT con contatore fisso soltanto tempo esatto,
univoco e ricevuto dopo la conclusione. Nessun abbinamento arbitrario fra tempi
uguali. Record con tempo zero rimangono non confermanti.

Stati: **Provisional**, **Confirmed**, **Invalidated**. Conferma History non
significa automaticamente ammissione: box, lacune e altre esclusioni restano.
Le invalidazioni associate sono latched; un aggiornamento valido successivo
non resuscita il giro. Un tempo finale supportato può confermare un finish
precedentemente non disponibile. Identità e timeline separano restart/flashback.

Revocare un giro rivaluta reference, pace, microsettori, confronti e geometria
nel report. Le regressioni verificano parità live/replay e rimozione del best lap.
Le quattro catture raw producono 11 conferme complessive, incluse conferme di
giri esclusi; non è stata osservata una nuova revoca tardiva di un giro ammesso.
La validazione indipendente reale di quel caso resta H02.

Riferimenti per sessione/modalità/timeline, con setup/meteo/mescola effettiva e
TC/ABS osservati compatibili. Il singolo confronto dichiara il proprio
`reference_sequence`; il riferimento principale della sessione può appartenere
a un altro gruppo di condizioni. Non si applica un TT a una gara. Fuel, età gomme,
temperature, altre assistenze e assenze non dimostrano equivalenza fisica.
Persistenza/import automatici fra sessioni rinviati: la cattura versionata
permette invece la ricostruzione ripetibile con provenienza.

## 6. Recorder V2

`SessionRecorder` sul worker RIE riusa il framing esistente, con segmenti e
manifest sostituito atomicamente. Default: **256 MiB/segmento, 4 GiB/sessione,
64 MiB di riserva libera**. Configurazione in `Settings.recording`, opzione app
`--recording-options` o JSON della CLI `record`. Budget fino al limite validato,
massimo 4.096 segmenti; nessuna eliminazione automatica delle catture.

Manifest: ID registrazione, indice/ordine parti, tempi/byte, conteggi, checksum,
versione/impronta eseguibile, Config RIE e configurazione acquisizione disponibile.
Checksum record FNV32 e impronta incrementale FNV64 dei segmenti rilevano
corruzioni accidentali, senza autenticare l'origine. Hash, apertura, flush,
sync, controlli spazio e rotazione restano fuori dai thread UDP/UI.

Un errore è latched: ignorarlo e chiamare `finish(None)` non rende completa la
sessione. Superamento budget, spazio insufficiente o errori I/O conservano
quanto scritto e segnalano incompletezza. Footer e manifest vengono chiusi
ordinatamente; l'interruzione permette il recupero del prefisso verificabile.
Il budget telemetrico copre i segmenti; manifest/report/CSV e copie bundle
richiedono spazio aggiuntivo. Non si promette tolleranza a qualsiasi guasto disco.

Scelta attuale: raw UDP + normalizzati, per poter riparare l'adapter e rieseguire
il parser; `raw_udp=false` riduce spazio ma rinuncia a quella possibilità.
Compressione valutata e rinviata: la dipendenza Zstd installata è solo decoder;
non è stato aggiunto un encoder senza prima misurare il carico reale. Retention
conservativa, con stop esplicito al budget e nessuna cancellazione silenziosa.

## 7. Replay V2 e compatibilità storica

`Replay::open` accetta file iniziale o manifest; verifica identità, ordine,
dimensioni, impronte, conteggi e footer e attraversa le parti continuamente.
Parti assenti/troncate restano esplicite e introducono discontinuità. Un file
identificato come segmento **senza manifest non è una sessione completa**,
anche se il suo footer locale è completo. Questo caso ha una regressione dedicata.

Seek usa gli inizi dei segmenti, evitando di scorrere tutte le parti precedenti.
Posiziona il cursore: per lo stato analitico cumulativo serve il prefisso.
La scansione dopo seek non viene certificata come verifica integrale della cattura.
Il motore usa il clock registrato; pacing della CLI separato dalla matematica.
Magic/framing rimangono compatibili, header/Frame 1–2 accettati, estensioni v1
assenti migrate a unavailable. Versioni future sconosciute vengono respinte.

Tre percorsi distinti verificati su tutte e quattro le catture:

| Percorso | Significato | Giri ammessi TT1 / TT2 / Race / FP1 |
|---|---|---|
| `analyze` | Replay dei Frame originariamente normalizzati | 2 / 1 / 3 / 1 |
| `recover-udp-inputs` | Stessi Frame, input EA recuperati solo dai raw associabili | 2 / 1 / 3 / 1 |
| `reparse-udp` | Parser/stato/adapter correnti sul clock di ricezione raw | 2 / 1 / 3 / 1 |

397.675 osservazioni normalizzate e 445.176 raw attraversati; zero errori di
parsing nei pacchetti riconosciuti dei quattro file. Il raw replay produce
98.832 / 99.170 / 127.798 / 76.040 Frame, perché non riproduce le pubblicazioni
Swofty/periodiche originali. Non è equivalenza dell'intera acquisizione mista:
mancano raw binari Live, peer, eventi OS e cadenza originale. Il solo replay
normalizzato non valida le correzioni del parser.

Tempi ammessi conservati: TT1 **77.134, 76.861 ms**; TT2 **97.013 ms**; Race
**75.409, 76.164, 75.882 ms**; FP1 **67.708 ms**. TT1/TT2 restano completi;
Race resta incompleto per il vecchio limite file, FP1 per il precedente errore
di normalizzazione. Nessun dato successivo alla fine è recuperato o inventato.
Replay temporizzato FP1 a 100×: 87.962 Frame, un giro ammesso, incompleto.

È presente anche `20261207-104549-890`: 93.420 Frame, nessun footer e zero giri
ammessi nell'analisi. Origine/procedura non documentate indipendentemente;
non è stata aggiunta alle quattro catture di validazione del report precedente.

## 8. Track Intelligence

Curvatura e segmentazione possono ora usare vicini periodici quando il raccordo
è supportato; frammenti dello stesso segno possono unirsi attraverso il traguardo.
Lacune locali interrompono curvatura/segmenti. Le curve dichiarano
`wraps_finish` e `apex_kind=geometric_curvature_peak`; nessun numero ufficiale.
Cerchio analitico e buchi controllati hanno regressioni dedicate.

La gara reale conserva 3 contributori, 931 punti, 14 segmenti e copertura griglia
0,9978563773. **Gap di chiusura 14 m, `periodic=false`**: il raccordo non è stato
forzato per migliorare il risultato. Non è accuratezza geometrica, mezzeria
ufficiale, racing line ottima o apice di guida. La tabella curve HUD ha criteri
di compatibilità più deboli di una validazione geometrica indipendente e non
viene applicata automaticamente ai segmenti RIE.

## 9. Validazione, annotazioni e bundle

Riutilizzati preparazione/valutazione/split/calibrazione/batch esistenti, con
nuovi motivi e annotazioni History dopo fine giro entro la stessa sessione.
Le impronte delle catture segmentate includono manifest, tutte le parti e
marker delle parti assenti; rimuovere/modificare una parte cambia il legame
con le etichette. Le impronte dei file storici singoli restano compatibili.

Timeline CSV v2: 41 colonne, con prefisso delle precedenti 20 e input, sorgenti,
clock/età e condizioni disponibili. Il bundle locale contiene registrazioni,
manifest/metadati/configurazione, analisi, report live quando disponibile,
CSV qualità/giri/timeline, annotazioni ed eventuale valutazione, REPORT.md e
`bundle.json`. Video/audio si aggiungono esplicitamente; non sono inventati.

`Esporta-sessione.cmd` e `scripts/Export-RieSession.ps1` sono stati eseguiti su
una nuova cattura sintetica segmentata: 2.884 Frame esportati, completezza vera,
zero giri revisionati. Le annotazioni rimangono vuote e l'origine sintetica
è marcata nel bundle di prova. Dati di prova esclusi dal dataset reale.

Le due valutazioni TT reali ripetute hanno **reviewed_laps=0**:
precision/recall/F1/FPR/FNR/MAE sono `null`. Zero etichette non significa zero
errori. Le altre due catture non forniscono ground truth indipendente sufficiente.

## 10. Verifiche effettive

Windows, Rust **1.99.1 GNU**, LLVM locali, Ryzen 5 7600 / 12 processori logici.
Flag di link: `-C linker=rust-lld -C linker-flavor=ld.lld`.
Target isolato `.cache/rie-hardening/target`; sorgenti invariati fra inizio e
fine dell'ultima suite (confronto SHA256 vuoto). Dipendenze/Cargo.lock invariati.

### Formattazione

`cargo +stable-x86_64-pc-windows-gnu fmt -- --check`: passato.

### Cargo check

`cargo +stable-x86_64-pc-windows-gnu check --locked --all-targets`: passato.

### Clippy

`cargo +stable-x86_64-pc-windows-gnu clippy --locked --all-targets --all-features -- -D warnings`: passato.

### Test automatici

`cargo +stable-x86_64-pc-windows-gnu test --locked --features test-sources -- --test-threads=1`:
**291 passati, zero falliti/ignorati**. Conservati i 266 precedenti; 25 nuovi
test foundation. Inclusi sincronizzazione/deduplicazione, History/ambiguità/
tempi/annotazioni tardive, condizioni prima/durante il giro, formati estesi,
compatibilità v1, recorder/budget/errori/interruzione/segmenti mancanti/corrotti,
manifest assente, seek, raw replay, bundle e geometria. Restano 29 intelligence,
55 protocol, 28 TT e 11 validation, più i gruppi Win32/HUD/sorgenti/gateway.

Le verifiche intermedie sono conservate: test della preparazione fallito prima
del fix e passato dopo; adeguamento del test CSV da 20 a 41 colonne con nuovi
assert sulle assenze, senza indebolire i controlli precedenti; formattazione
corretta prima dell'ultima suite. Non sono presentate come esito finale.

### Build Release e installazione

`cargo ... build --locked --release --bins --examples`: passato per app, CLI e
gateway. Installati tutti e tre in **`target/release`**, hash identici alla build
verificata. Precedenti in `.cache/rie-hardening/previous-*.exe`. Nessun processo
utente fermato; app/gioco risultavano chiusi. Archivi dist/downloads non rigenerati.

SHA256:

- Halo: `A7A5D8098941216C80DD70F9BAB7FC26A0608AF1541F9EB059A67C2B95C85E3A`.
- CLI: `D20BECA49D4BE7540A636DB5538040ADA4F9F36D332CC8EF7E1DAA68ADAF7A80`.
- Gateway: `DD144174370C57C480738304204F02C3BA5C12C80FF6CB921DEFD6F4A4EE7BF4`.

### Replay, CLI/batch e controlli ausiliari

Dodici analisi dei quattro file (tre percorsi), replay FP1 100×, valutazioni TT
e `Test-RieValidation.ps1`: passati. Self-check del batch interamente sintetico,
con risposte note e rifiuto di overwrite/leakage; non accuracy reale.
Script PowerShell sottoposti a parsing, profilo pilota JSON valido,
`git diff --check` passato. Assert ABI C compilati con `-Wall -Wextra -Werror`;
fixture rigenerate in cache identiche alle originali. Nessun cambio ABI/addon
necessario per leggere i campi già trasportati.

### Regressioni native degli HUD

Due prove di 8 s, configurazioni separate, audio muto, ricreazione device a 3 s:

| Caso sintetico | Frame / raw | Segmenti da 128 KiB | Perdite coda | Errori Present | Device ricreato |
|---|---:|---:|---:|---:|---:|
| Demo Shift | 482 / 0 | 9 | 0 | 0 | 1 |
| UDP gara, quattro HUD Modern | 2.884 / 2.883 | 80 | 0 | 0 | 1 |

Entrambe complete e con analisi live/replay identiche. In Demo TT Tyres resta
intenzionalmente nascosto; il caso gara esercita anche quel renderer. Nel secondo
caso il generatore UDP è sintetico e il tipo sessione viene impostato a Race
dal relay di prova, senza controllare il gioco. Un trasporto UDP non ne rende
reale l'origine. Prove brevi, desktop non isolato: nessuna conclusione FPS/audio.

## 11. Benchmark sintetici e costi

Passati `intelligence`, `intelligence_allocations`, `sources`, `parser`,
`gateway` e il nuovo `recording`. Baseline compilata da HEAD immutato in una
cartella separata. Esecuzioni seriali dopo la compilazione, senza F1 attivo;
desktop non completamente isolato. Non sono misure di impatto sugli FPS.

| CPU RIE, fixture 801 Frame | Baseline v3 | V4 |
|---|---:|---:|
| Ingest medio ns/Frame | 116,7 | 719,2 |
| p95 medie batch ns/Frame | 206,6 | 1.040,7 |
| p99 medie batch ns/Frame | 330,3 | 1.379,4 |
| Report con geometria, singola misura µs | 115 | 167 |
| Normalizzazione Snapshot media ns | 115,8 | 338,4 |
| Serializzazione media ns | 1.075,3 | 1.219,3 |

Il lavoro diagnostico/contrattuale aumenta il costo; **nessun miglioramento CPU
generale è dichiarato**. I percentili ingest sono medie di 50 batch, non latenze
di singoli Frame. La pipeline completa raw+normalizzati+analisi su 801 Frame,
5 esecuzioni, passa da 7,688 ms medi / 9,198 max a 12,672 / 13,988 ms;
replay medio da 11,106 a 11,972 ms. Include apertura/chiusura/sync, cache OS calda.

| Heap Rust richiesto nella fixture | Prima | Dopo |
|---|---:|---:|
| Ingest: alloc/realloc | 32 | 32 |
| Ingest: picco vivo B | 91.507 | 127.059 |
| Report: alloc/realloc | 50 | 53 |
| Report: picco vivo B | 77.484 | 84.279 |
| Serializzazione Frame: alloc/realloc | 4 | 5 |

Residuo nello scope zero in tutti i casi; non è RAM di processo, heap COM/GPU
o prova generale di assenza di leak. Il file normalizzato della fixture cresce
da 662.469 a 893.198 B per il contratto esteso.

Recorder V2, tre esecuzioni per caso; tempi includono sync/manifest e lettura
di integrità, tutti i file completi e sequenze conservate:

| Caso | Frame / segmenti | Byte inclusi manifest | Scrittura media / max ms | Replay media / max ms |
|---|---:|---:|---:|---:|
| Un segmento | 801 / 1 | 894.402 | 17,123 / 17,456 | 6,377 / 6,879 |
| Rotazione forzata 64 KiB | 801 / 15 | 902.747 | 75,972 / 79,463 | 15,218 / 16,347 |
| Sessione simulata, segmenti 1 MiB | 16.020 / 18 | 17.934.515 | 324,499 / 331,779 | 93,936 / 94,856 |

Il clock simulato lungo non è una prova di endurance in tempo reale. Le
rotazioni frequenti hanno un costo misurato: i profili piccoli servono a testarle,
non sono un'ottimizzazione del disco.

Parser Telemetry: 2 milioni di parse, 40,83 → 62,89 ns/pacchetto. Sorgenti correnti,
20.000 operazioni/caso: UDP-only 180,9 ns, Swofty-only 393,1 ns, Mixed 485,3 ns
medi. Gateway, due consumer/5.000 datagrammi per dimensione: medie
17,587 / 17,151 / 18,235 µs per 64 / 1.448 / 4.096 B; zero errori. I log
conservano anche p95/p99 e tutte le misure della baseline.

## 12. Materiale per il giocatore e prossimo incremento

Procedura ordinaria: **Avvia-registrazione → guida → Exit → Esporta-sessione**.
Per scegliere una cattura trascinarla sul comando di esportazione. Verificare
`bundle.json`, REPORT.md, parti presenti, assenze/errori e zero perdite; aggiungere
video e annotazioni indipendenti. Il pannello mostra stamp input unici,
duplicati, associazioni e avanzamento segmenti/budget. Start/stop dinamico nel
pannello è stato valutato e rinviato: launcher/Exit mantengono il lifecycle
verificato e nessun I/O operativo nuovo sul thread UI.

Il [DATASET_GUIDE](DATASET_GUIDE.md) parte da **H01 FP Monza misto** con 3 puliti,
un invalidato e rotazioni forzate, e **H02 TT Monza** con puliti/invalidità/pausa
e restart o flashback consentiti. H03 lungo/gara e H04 mod/Swofty-only sono
ampliamenti successivi. Non servono decine di sessioni per verificare i primi fix.

La prossima milestone consigliata è: completare H01/H02, revisionare video/note,
poi implementare l'osservatore di frenata **offline/shadow** su C01/C02 distinti
per calibrazione e valutazione. Minimi, copertura, filtro/onset, zona curva,
delta spaziale/temporale, incertezza, traffico, esclusioni e accettazione sono
definiti in [DRIVING_COACH_V1](DRIVING_COACH_V1.md). Anticipo/ritardo sono differenze
rispetto al riferimento; non diventano automaticamente errori di guida.

## 13. Limiti residui e distinzione dal gioco reale

- Manca una nuova cattura live dopo questi fix e un dataset indipendentemente
  revisionato sufficiente. Accuracy del coach e FPR/FNR reali restano indisponibili.
- Le evidenze storiche sono EA 2026; UDP 2025, bagnato/qualifica, mod identificati
  e Swofty-only rappresentativi richiedono ulteriori prove mirate.
- Fuel/temperatura/età/assistenze complete e traffico non certificano ancora
  confronti fisicamente equivalenti. G 2026 e wheel speed di unità non provata
  non abilitano detector fisici.
- History TT ambiguo rimane provisional; il giro corrente incompleto resta
  escluso. `history_unmatched_laps` conta tentativi non associati agli aggiornamenti,
  non un numero di errori indipendenti.
- Rimangono retention 32 giri/8 contesti di default e report limitati ai giri
  conservati, con omissioni esplicite. Configurazioni estreme possono produrre
  report grandi; non è stato introdotto un archivio globale dei riferimenti.
- Compressione, cancellazione automatica, editor GUI/replay GUI e raw binari
  Swofty non sono implementati. Retention conserva i file; spazio per export
  e report è aggiuntivo al budget telemetrico.
- Non sono stati provocati esaurimento fisico del disco o guasti di alimentazione.
  Budget, collisioni, record eccessivi, corruzioni e interruzioni controllate sono testati.
- Le prove native/benchmark non misurano FPS o utilità del coaching in F1.
  Metodologia A/B con warm-up, ripetizioni, frametime gioco indipendente e carichi
  comparabili nel DATASET_GUIDE. HUD nascosti mantengono il RIE attivo.

La fase è **tecnicamente consolidata nel perimetro descritto**: cause input
affrontate, copertura misurabile, assenze esplicite, History tardiva, rotazione,
replay/compatibilità, regressioni e raccolta concreta. La validazione effettiva
durante la guida e la promozione del coach restano fasi separate.

## 14. Evidenze locali

`.cache/rie-hardening/` contiene:

- `final-results.json`, `final-{fmt,check,clippy,tests,release}.log`;
- `final-source-before.json`, `final-source-after.json`, `final-source-changes.json`;
- `final-binaries.json`, `install.json`, backup eseguibili e patch iniziale;
- `final-{normalized,recovered,raw}-*.json`, `final-real-summary.json`, `final-replays.json`;
- `final-evaluation-*.json`, `final-real-replay-100x.log`, `cli-self-check.log`;
- `availability-cli-self-check.log` sul binario finale installato;
- `benchmark-results.json`, `baseline-bench-*.log`, `current-bench-*.log`;
- `availability-{normalized,recovered,raw}-*.json`, `availability-replays.json`,
  con analisi identiche al precedente passaggio finale;
- `native-final/summary.json`, catture/manifest/report, `native-final-smoke.log`;
- `exported-native-final-bundle`, `availability-export-helper.log`, `abi-results.json`;
- `final-doc-verification.json` e `initial-preservation.json`;
- regressioni prima/dopo della preparazione e log intermedi distinti dagli esiti finali.

Sono artefatti locali ignorati da Git, non allegati automaticamente al solo
Markdown. Gli originali reali restano in `exports`. Nessuna nuova dipendenza,
invio cloud, accesso non documentato alla memoria o controllo del gioco.
