# Audit post implementazione RIE — 6 dicembre 2026

## Stato reale e perimetro

Il repository contiene un'applicazione Rust/Win32 con quattro overlay Direct2D,
un'integrazione UDP/Swofty e un **primo nucleo deterministico RIE**. Non contiene
ancora il Virtual Race Engineer completo descritto nella richiesta. Compilazione,
test sintetici e ripetibilità del replay verificano proprietà diverse
dall'accuratezza delle diagnosi sul pilota.

Audit del parser, lifecycle, fusione, adapter, worker, recorder, replay,
matematica, tracker TT precedente, diagnostica, rendering e audio. Esaminati i
test, le fixture ABI, gli script di build/misura e la documentazione persistente.
Le modifiche Swofty/HUD già presenti restano preservate. Nessun servizio cloud,
modello ML/LLM, accesso alla memoria del gioco, injection o comando al gioco.

Scala di maturità: **M0** assente; **M1** implementazione sperimentale verificata
in condizioni controllate; **M2** implementazione con prime evidenze reali
limitate; **M3** validazione indipendente rappresentativa. Nessun modulo RIE
raggiunge M3 in questo audit. “Completo nel perimetro” non significa validato
per ogni circuito, modalità, condizione o sorgente.

| Modulo richiesto | Implementazione effettiva | Maturità e validazione mancante |
|---|---|---|
| Multi-Source Telemetry Engine | Parser 2025/2026, reader mapping read-only, seqlock, maschere, lifecycle e fusione conservativa | M2 per UDP osservato; M1 per Swofty/misto. Mancano catture reali rappresentative di tutte le build/gruppi |
| Telemetry Recorder | Manuale, raw UDP e frame normalizzati, checksum, footer, limite 256 MiB, esclusione sovrascrittura | M2; due catture reali complete verificate. Rotazione/compressione e resistenza a guasti di disco reali incomplete |
| Replay Engine | Clock registrato, step/seek API, replay CLI, stesso `Engine::ingest` del live | M2; verifica i raw ma non li riparsa. Nessuna UI di replay o prova generale del parser nuovo su raw storici |
| Track Intelligence | Mediana spaziale multi-giro, dispersione, curvatura XZ, curve provvisorie; overlay curve con tabella separata | M1, sperimentale. Mancano tre giri reali ammessi nello stesso contesto e verità geometrica indipendente |
| Reference Lap Engine | Miglior giro ammesso nello stesso contesto, interpolazione spaziale, tracce, microsettori | M2 limitato al TT osservato. RIE senza riconciliazione delle invalidazioni tardive History; compatibilità fisica incompleta |
| Driving Coach | Differenze di velocità, pedali e traiettoria; nessun classificatore causale | M0 come coach. Non esistono rilevatori validati di frenata errata, bloccaggio, wheelspin, sottosterzo o sovrasterzo |
| Battle Assistant | Radar, prossimità, vicini e andamento dei distacchi negli HUD | M1 come ausilio locale; M0 come assistente tattico RIE. Non predice sorpassi o esiti di attacco/difesa |
| Predictive Engine | Nessun modello di tempi futuri, degrado o probabilità di sorpasso | M0; `fuel_remaining_laps` è un valore ricevuto dal gioco, non una previsione sviluppata qui |
| Strategy Engine | Indicatori fuel/ERS e bandiere ricevuti | M0 come motore strategico. Nessuna ottimizzazione pit stop, undercut, meteo o gomme |
| Adaptive Learning | Nessun aggiornamento automatico delle soglie o modello del pilota | M0. La ricostruzione della traiettoria è un aggregato deterministico, non apprendimento adattivo validato |
| Virtual Race Engineer | Nessun orchestratore di consigli, conversazione o voce ingegnere | M0, mancante; non un placeholder funzionante |
| Radio Message Manager | Un chime radar WinMM e priorità dei banner visivi | M0 come radio manager; M1 per il chime. Nessuna coda semantica, TTS, interruzione per priorità o deduplicazione dei consigli |
| Performance Analytics | Media, mediana, MAD, deviazione campionaria, report giri/delta/geometria | M2 per tempi osservati; M1 per interpretazioni estese. Nessuno skill score o confidence score certificato |
| Infrastruttura di validazione | CLI annotazioni, valutazione, profili offline e confronto; batch JSON/CSV aggiunti nell'audit | M1, verificata con fixture sintetiche e catture reali **non annotate**. Nessuna accuratezza reale ancora misurabile |

Non sono stati trovati stub `todo!()`/`unimplemented!()` per questi moduli: le
macro-funzionalità assenti non sono state sostituite da implementazioni fittizie.

## Evidenze reali disponibili

| Cattura locale | Frame normalizzati | Raw UDP | Giri ammessi | Stato file |
|---|---:|---:|---|---|
| `exports/sessione-20261206-183001-859.f1rie` | 82.635 | 109.614 | 77.134 e 76.861 ms | Footer completo, zero perdite dichiarate |
| `exports/sessione-20261206-194452-698.f1rie` | 82.894 | 109.938 | 97.013 ms | Footer completo, zero perdite dichiarate |

La prima conserva anche tre giri esclusi; la seconda uno. I file da 198 byte
sono catture vuote, non sessioni valide per valutare algoritmi. Queste evidenze
dimostrano lettura, integrità e ammissione di giri osservati. Non costituiscono
un dataset annotato di errori o una validazione di coaching, strategie e radio.
Le catture e i dati derivati restano locali ed esclusi dal controllo versione.

## Problemi individuati e interventi

| ID / priorità | Riscontro | Intervento o limite residuo |
|---|---|---|
| A01 alta | `normalize(None)` interrompeva il live senza lasciare un evento nel file; il replay poteva perdere la causa di esclusione | Marker opzionale `missing_source_context` sul successivo frame osservabile, consumato dallo stesso motore; regressione live/replay |
| A02 alta | Un errore di `Engine::ingest` era ignorato dal worker: frame non registrato e possibile footer completo | Errore di analisi esplicito, arresto del recorder con cattura incompleta. Nessuna uguaglianza live/replay promessa per una cattura incompleta |
| A03 alta | Il numero di perdite era letto al dequeue: un elemento precedente alla perdita poteva riceverne il marker | Contatore fotografato dal produttore al momento dell'accodamento; la discontinuità segue l'ordine osservato. Test sulla posizione del marker |
| A04 media | Creazione/header/flush del recorder sul chiamante prima dello spawn | Apertura e scrittura spostate al worker RIE. Handshake solo all'avvio per restituire errori; nessun I/O recorder nel loop UI/UDP |
| A05 media | Il test di auto detection scriveva nel mapping bridge usato dalla produzione | Nome diverso sotto `cfg(test)`, senza cambiare il nome/ABI delle build normali |
| A06 media | Timestamp, motivi e opportunità per la validazione non erano esportati per giro | Intervalli di cattura e prima occorrenza di ogni motivo; annotazioni legate a impronta del file e ancore temporali |
| A07 media | Finestra di allineamento 50 ms incorporata nel codice e scarsa visibilità della copertura | Parametro `max_alignment_us`, stessi 50 ms di default, conteggi di osservazioni allineate e timing worker effettivi |
| A08 media | Nessun confronto ripetibile con etichette indipendenti | `prepare`, `evaluate`, `compare`, profili versionati offline e script batch; denominatori mancanti restano `null` |
| A09 media | Allineamento al traguardo usava sottrazione saturata per un clock canale arretrato | Crossing richiede esplicitamente clock di ricezione non decrescente |
| A16 media | Il supporto globale della pista contava anche giri ammessi senza coordinate utilizzate | Conteggio dell'unione dei giri che contribuiscono effettivamente ai punti ricostruiti, con regressione dedicata |
| A10 aperta | RIE non riconcilia invalidazioni tardive di History | Riferimenti RIE non certificati contro queste invalidazioni. Il tracker TT HUD precedente ha una logica separata e non è stato sostituito |
| A11 aperta | Fuel, setup, assistenze, meteo completo, età gomme non sono nel contratto comparativo | Contesto osservato non prova equivalenza fisica. Note manuali non diventano telemetria né abilitano automaticamente soglie |
| A12 aperta | Il bridge normalizzato RIE non conserva cronometro/invalidità Swofty; WORLD non diventa automaticamente una traccia RIE | Swofty-only resta acquisibile, senza riferimento o coaching. Identificatori di frame Swofty ed EA non equivalenti |
| A13 aperta | Snapshot e metadati misti hanno validità di gruppo, non provenienza/età indipendente di ogni campo | Fonte/età dei canali RIE disponibili conservate; non dichiarata la tracciabilità fisica completa di meteo/flag/mescola |
| A14 aperta | Persistenza dei riferimenti TT legacy sul receiver e log diagnostico sincrono nell'app | Nessun nuovo recorder I/O vi passa. Restano candidati di misura per jitter e futura migrazione mirata |
| A15 aperta | Finestra di 32 giri/8 contesti; report completo cresce con tracce e risoluzione | Conteggi omessi espliciti. Profili estremi possono generare report voluminosi: manca un budget globale del report. Valutatore rifiuta etichette senza corrispondenza; non calcola recall dei giri non conservati |
| A17 aperta | Curvatura e segmentazione non chiudono periodicamente la griglia al traguardo | Estremi senza curvatura; una curva che attraversa il traguardo può risultare frammentata. Numeri/apici restano sperimentali |
| A18 aperta | La sorgente UDP identifica il trasporto, non certifica che il produttore sia il gioco reale | Il flag `contains_synthetic` riconosce Demo/Synthetic espliciti; un falso non prova origine reale. Provenienza ed evidenza indipendente obbligatorie nella revisione |
| A19 da approfondire | Nel test nativo sintetico con tutti gli HUD il draw CPU p95 arriva a circa 13 ms, RX→submit con recorder a 26,53 ms | Misure brevi, senza gioco/audio e senza warm-up controllato. Priorità al profiling più lungo, nessuna promessa di impatto FPS nullo |

I risultati di allocazioni, ottimizzazione geometrica, controlli e benchmark
effettivamente eseguiti sono registrati in [PROJECT_STATUS.md](PROJECT_STATUS.md).

## Audit matematico

| Calcolo | Formula, unità e proprietà verificate | Limite di interpretazione |
|---|---|---|
| Velocità | `speed_mps = speed_kmh / 3.6`; input pedali in [0,1] | Gli interi km/h dello Snapshot non acquistano precisione perché convertiti in f64 |
| Allineamento | Stessa sorgente e frame, differenza età entro `max_alignment_us` | Nessuna associazione automatica UDP/Live per numero frame uguale |
| Interpolazione | `f=(d-d0)/(d1-d0)`, `y=y0+(y1-y0)f`; solo campioni adiacenti entro limiti | Nessuna estrapolazione a 0/traguardo. In tratti molto lenti 5 m possono superare 250 ms e lasciare buchi conservativi nelle tracce |
| Delta cumulativo | `t_giro(d)-t_riferimento(d)` in ms; positivo = giro più lento | Differenza osservata, senza causalità fisica |
| Microsettore | `(t1-t0)_giro - (t1-t0)_riferimento` in ms | Non il delta cumulativo finale del segmento. Somma parziale se estremi non coperti |
| Delta totale | Sottrazione i64 dei due tempi finali ufficiali osservati | Non una previsione del tempo sul giro e non la somma forzata dei microsettori |
| Statistica | Media aritmetica; mediana; `MAD=median(abs(x-median(x)))`; deviazione `sqrt(sum((x-mean)^2)/(n-1))` | MAD non scalata, unità ms; n=1 produce stddev assente. Solo giri ammessi e conservati |
| Traiettoria | Mediana per asse XYZ; dispersione mediana delle distanze 3D | Linea percorsa aggregata; nessun bordo/centro pista o racing line ottima certificata |
| Curvatura | `2 cross(AB,BC)/(|AB| |BC| |AC|)` nel piano XZ, unità m⁻¹ | Segno nel sistema XZ; non attribuisce da solo “destra/sinistra”. Quote/banking non modellati come curvatura 3D |
| Separazione linee | `sqrt(dx²+dz²)` in m | Distanza planare, senza lato o responsabilità dell'errore |
| Precision/recall/F1 | `TP/(TP+FP)`, `TP/(TP+FN)`, `2TP/(2TP+FP+FN)` | Unità = giro completato conservato o primo motivo per giro, non ogni frame |
| FPR/FNR | `FP/(FP+TN)`, `FN/(TP+FN)` | TN esiste solo per motivi dichiarati esaminati esaustivamente |
| MAE | Media `abs(tempo_osservato-tempo_annotato)` in ms | Solo coppie disponibili; assenze contate separatamente |
| Offset evento | `detected_us-onset_us`, convertito in ms, anche negativo | Tempo del primo latch osservato; non latenza audio, ottica o previsione |

Dati non finiti, età impossibili, indici fuori limite, timestamp di cattura
invertiti, progressi/giri discontinui, box, invalidità, pause e flag sconosciuti
sono gestiti con esclusione o assenza esplicita. Le distanze ripetute mantengono
il primo tempo osservato. Gear/RPM interpolati scelgono il campione più vicino;
non diventano valori frazionari.

### Soglie da calibrare, non evidenze di affidabilità

| Default | Scopo | Evidenza attuale |
|---|---|---|
| 5 m | Decimazione e griglia spaziale | Fixture e primi TT; nessuna ottimizzazione universale dimostrata |
| 100 m | Microsettori | Scelta di risoluzione; non curve ufficiali |
| 50 m / 250.000 µs | Lacune spaziali/temporali | Guardie conservative; sensibilità a bassa frequenza o a tratti lenti da misurare |
| 25 m | Copertura di inizio/fine e crossing | Ammette estremi vicini al traguardo; non prova copertura esatta dell'intero giro |
| 50.000 µs | Differenza età tra canali con stesso frame | Euristica di allineamento, ora configurabile e versionabile |
| ≥3 giri, raggio 300 m, lunghezza 20 m | Ricostruzione/segmentazione della linea | Sperimentali. Nessun confidence score statistico derivato da queste soglie |
| 500 ms / 2 s / 10 s | Scadenze Snapshot rapido, sessione/danni, partecipanti | Politica di disponibilità; non soglie di accuratezza del coach |
| Radar 8 m max vicino; isteresi 1–2 m; cooldown 2 s | Ridurre oscillazioni e ripetizioni del chime | Regole testate sinteticamente, utilità/distrazione reali ancora da annotare |
| Distacco: finestra ≥1 s, soglia 50 ms | Andamento ahead/behind | Non predizione di sorpasso; controlla entrambi i clock e identità auto |

### Calibrazione

`Config` resta l'unica implementazione delle soglie matematiche. I profili JSON
aggiungono schema, ID, revisione, motivazione, scope e gruppi/UID usati per
calibrare. Sono applicati **esplicitamente offline**; scegliere una revisione
precedente ripristina il comportamento, senza modificare il file originale.
Default live invariati. Nessun auto tuning e nessuna promozione automatica di
un profilo a “validato”.

Scope disponibili: formato, game year, circuito/key mod, tipo sessione, formula,
team e mescola osservata. Un campo richiesto ma assente non viene indovinato.
La stagione DLC non equivale necessariamente al `game_year` e va annotata.
Meteo, carburante, vettura/setup dettagliati, stile e qualità del dataset vanno
registrati nelle note di studio; la loro calibrazione automatica richiede prima
canali affidabili e campioni sufficienti. Evitata una matrice di soglie per
contesti non misurabili.

Separare sessioni intere, comprese clip/riavvii dello stesso esperimento, fra
calibrazione e valutazione. Il valutatore blocca sovrapposizioni dichiarate per
gruppo e UID; il batch controlla inoltre gli split nel manifest. Il sistema non
può dimostrare da solo l'indipendenza di gruppi assegnati manualmente male.

## Metodologia di validazione per algoritmo

| Algoritmo | Ground truth indipendente e confronto | Misure / criterio |
|---|---|---|
| Parser e disponibilità sorgenti | Specifica/fixture ABI, raw conservati e schermata delle impostazioni gioco/build | Formati/troncamenti/assenze, perdite, età e fallback; nessuna percentuale globale di compatibilità |
| Recorder/replay | Conteggi, checksum, footer; report live e replay dello stesso flusso | Uguaglianza deterministica, recupero troncamento, clock, zero sovrascritture |
| Ammissione giro | Video/traguardi/cronometro e note di validità/box/pausa, annotati prima di leggere le decisioni | TP/FP/FN/TN del rifiuto, precision/recall/F1/FPR/FNR. Giri non conservati richiedono revisione separata |
| Motivi di esclusione | Prima occorrenza indipendente per motivo e giro, con curva/distanza quando osservabili | Metriche per motivo e offset del primo latch; latenza del worker misurata separatamente |
| Tempo finale | Cronometro ufficiale letto da video o evidenza indipendente | MAE, errore firmato, massimi e numero di tempi non disponibili |
| Interpolazione/delta | Fixture con soluzioni analitiche; poi tempi per distanza/settore con risoluzione dichiarata | Errori in ms/m/s, copertura e assenze. Non misurare “errori di guida” dal delta |
| Track/curve | Almeno tre giri con Motion nello stesso contesto; riferimenti geografici/curve controllati manualmente | Dispersione, copertura, errori di posizione/apice e corrispondenza curve, ancora da raccogliere |
| Statistiche passo | Tempi ammessi verificati; campione indipendente con outlier dichiarati | Formula e unità con fixture; numerosità e variabilità reali, nessuno score universale |
| Radar/gap/chime | Video dei contatti/auto in classifica, audio registrato, stato finestra/pausa | Presenze/assenze, ripetizioni, ritardo e avvisi inutili; runner RIE attuale non valuta automaticamente i messaggi HUD/audio |
| Coach, predizione, strategia, adaptive/VRE/radio | Moduli mancanti: conservare osservazioni manuali di frenata/uscita/battaglia | Nessun valore precision/recall, prediction error o utilità dichiarato finché non esiste il rilevatore |

Non fissare obiettivi numerici di accuratezza dopo aver visto il test. Prima di
ogni raccolta scegliere opportunità, tolleranze temporali/distanza, protocollo di
annotazione e rischio accettabile; stimare l'incertezza per sessione e per tipo
di evento. Una sola sessione con zero errori non giustifica “100% affidabile”.
L'infrastruttura corrente esporta conteggi e metriche puntuali, non intervalli
di confidenza o un sistema statistico di promozione dei profili.

## Dashboard diagnostica e radio

Estesa la pagina diagnostica nativa esistente: giri, motivi, perdite, errori di
analisi/registrazione, conteggi input/posizioni allineati e media di attesa coda,
analisi e recorder. I timing sono misurati sul worker e non includono il sync
finale o gli FPS del gioco. Le osservazioni includono ripubblicazioni dello
Snapshot: i rapporti non sono una percentuale di campioni fisici indipendenti.

Report offline: eventi scartati con motivi e prima occorrenza, annotazioni,
FP/FN per opportunità dichiarate e confronto revisioni. Nessun grafico di
accuratezza live o confidence score senza ground truth. Una dashboard nuova
dedicata è rinviata: la CLI/JSON/CSV e il pannello nativo bastano a raccogliere
le prime prove senza duplicare il renderer.

Il chime dura 100 ms, usa un canale limitato a uno, rispetta volume e visibilità,
ha isteresi e cooldown. I banner hanno priorità e scadenza, non vengono rinnovati
da stati invariati. Il chime non ha priorità semantica fra messaggi ingegnere;
una transizione di sessione/dati può riarmarlo. Vanno annotati avvisi inutili,
ritardati, ripetuti e distraenti in gara e qualifica, usando video/audio.
Non sono stati simulati messaggi di un ingegnere inesistente.

## Prestazioni e verifiche ripetibili

I benchmark separano ingest, normalizzazione, serializzazione, report/geometria,
allocazioni Rust e pipeline disco/replay. Sono carichi sintetici e non misurano
gli FPS del gioco. I risultati effettivi e i log sono in PROJECT_STATUS.md.

Per il confronto nativo A/B: stessa risoluzione/refresh, finestra, periferiche,
build e traffico; almeno tre ripetizioni dopo warm-up; prima raccolta senza
overlay, poi Halo, Tyres, Radar, Corners, tutti gli overlay e recorder. RIE è
attualmente sempre attivo: “HUD nascosti” non equivale a motore disabilitato.
Non attribuire differenze a coach/strategia/radio che non esistono. Separare
CPU del processo e per core, working set/private bytes, coda/perdite, bytes disco,
sync finale, tempo render/GPU e FPS del gioco misurati indipendentemente.

L'app inizialmente aperta non è stata interrotta: prime build isolate in
`.cache/rie-audit/target`. Quando risultava chiusa, i due EXE verificati sono
stati copiati anche in `target/release` con hash identici. Eseguite poi prove
native sintetiche con configurazioni separate e uscita temporizzata: sette
casi TT e sette UDP gara, 5 s/caso, zero errori di presentazione/perdite.
Verificati Tyres nascosto in TT e tutti e quattro gli overlay visibili in gara;
recorder live/replay identici. Dettagli e limiti in PROJECT_STATUS.md.
Audio muto e gioco assente: questi test brevi non misurano FPS o utilità radio.

## Dati mancanti e prossime attività

1. Completare le etichette indipendenti dei TT esistenti, con video/note originali
   se disponibili; non ricavare etichette “corrette” dall'output RIE.
2. Eseguire [il piano di sessioni](DATASET_GUIDE.md), iniziando da quattro giri
   puliti e una cattura distinta con esclusioni/lifecycle.
3. Raccogliere tre o più giri reali ammessi nello stesso contesto per la geometria
   e misurarne copertura/dispersione senza equipararla alla mezzeria ufficiale.
4. Riconciliare la validità tardiva History e preservare i canali fisici necessari
   prima di sviluppare un classificatore di errori o calibrazione per condizioni.
5. Misurare sorgenti e radio nelle condizioni offline moddate documentate; poi
   valutare altre funzionalità sulla base di FP/FN e costi effettivi.

Raccolta, schema annotazioni e comandi di confronto:
[RIE_VALIDATION.md](RIE_VALIDATION.md). Nessuna dichiarazione di maturità più
alta è giustificata dall'esito della sola build.
