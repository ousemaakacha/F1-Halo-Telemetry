# Race Intelligence Engine e Virtual Race Engineer - report tecnico conclusivo

- **Data:** 7 dicembre 2026, Europe/Rome.
- **Applicazione:** F1 Halo Telemetry, crate Rust `0.2.0`, Windows/Win32/Direct2D.
- **Versione RIE:** `rie-deterministic-3`; schema osservazioni e catture: v1.
- **Riferimento Git:** `c12f107e733d100ded4a5ac4674ec9531cabe7ef`, branch `feature/swofty-telemetry`, più le modifiche locali gateway e isolamento dei test presenti alla verifica finale.

## 1. Valutazione conclusiva

Il repository contiene un **nucleo RIE deterministico utilizzabile per raccolta e analisi sperimentale**: normalizzazione, lifecycle, registrazione, replay, ammissione dei giri, riferimento nello stesso contesto, confronto spaziale, microsettori, statistiche e ricostruzione della traiettoria. Esistono strumenti offline per annotare, valutare e confrontare revisioni.

Il **Virtual Race Engineer completo non è implementato**. Mancano orchestratore dei consigli, coach diagnostico, predizione, strategia, profilo adattivo e radio semantica. Radar, andamento dei distacchi, bandiere, barre ERS e chime sono funzionalità effettive degli HUD, ma non realizzano questi moduli.

La verifica finale ripetuta durante questa analisi ha dato **266 test passati, zero falliti e zero ignorati**, con sorgenti di test isolate; formattazione, check, Clippy, Release e cinque benchmark passati. Questi risultati verificano il software nei casi esercitati, non l'accuratezza di consigli al pilota.

Le quattro catture reali rianalizzate contengono complessivamente **sette giri ammessi dal motore**. Due catture sono complete e due incomplete. Una cattura di gara produce anche una prima traiettoria reale ricostruita. Non esiste ancora una valutazione con etichette reali indipendenti: **precision, recall, F1, MAE rispetto a un cronometro indipendente e accuratezza del coaching restano indisponibili**. Nessuna soglia è promossa a empiricamente validata.

## 2. Metodo, perimetro e significato degli stati

L'analisi comprende la ricognizione dell'intero albero sorgente e dei punti di integrazione: moduli RIE, parser e stato UDP, Swofty/bridge C, ricevitore, TT legacy, radar/gap/alert/audio, app/pannello, HUD, grafica, input, configurazione, file di gioco, binari CLI, gateway, test, fixture, benchmark e script. Sono stati confrontati codice, documentazione storica, log e artefatti locali. L'ispezione funzionale dettagliata riguarda gli algoritmi e i percorsi che alimentano o consumano la race intelligence.

Fonti principali: [ARCHITECTURE](ARCHITECTURE.md), [RIE_DESIGN](RIE_DESIGN.md), [PROJECT_STATUS](PROJECT_STATUS.md), [RIE_AUDIT](RIE_AUDIT.md), [RIE_CYCLE_REPORT](RIE_CYCLE_REPORT.md), [RIE_VALIDATION](RIE_VALIDATION.md), [DATA_CAPABILITIES](DATA_CAPABILITIES.md), [DATA_REQUIREMENTS](DATA_REQUIREMENTS.md), [SWOFTY](SWOFTY.md), [ROADMAP](ROADMAP.md) e codice collegato nelle sezioni seguenti. In caso di discordanza, questo report distingue il dato osservato dal testo storico.

Durante l'analisi il working tree è stato aggiornato esternamente con gateway e `test-sources`. Nessuna di queste modifiche al codice è stata effettuata per questo report. Per conservare una base riproducibile sono stati compilati e misurati anche i sorgenti immutati di `c12f107`, esportati in cache. La verifica conclusiva del working tree usa directory di build separate; gli hash dei sorgenti prima e dopo l'ultima suite non mostrano variazioni. Non sono stati installati o sostituiti eseguibili da questa analisi.

Gli stati di implementazione sono:

- **Completa nel perimetro attuale:** il percorso descritto esiste e funziona; non implica completezza della milestone estesa o validazione universale.
- **Parziale/sperimentale:** esiste un sottoinsieme utile, con requisiti estesi o verifiche ancora aperti.
- **Mancante:** non esiste l'algoritmo o servizio richiesto; documentazione, indicatori ricevuti e osservazioni manuali non ne costituiscono un'implementazione.

Scala qualitativa coerente con l'audit: **M0** assente; **M1** implementazione esercitata in condizioni controllate/sintetiche; **M2** prime evidenze reali limitate; **M3** validazione indipendente rappresentativa. M2 non certifica accuratezza. Nessun modulo RIE/VRE dispone delle evidenze necessarie per M3.

## 3. Architettura e disponibilità effettiva dei dati

Il percorso principale è:

~~~text
UDP EA 2025/2026 + estensione pista 200    Swofty Live / shared memory
                  \                         /
                parser, stato e fusione sul receiver
                              |
                         Snapshot temporizzato
                         /                  \
          HUD Win32/Direct2D             try_send, coda 64
          copia con try_read                    |
                                      worker RIE dedicato
                                      adapter -> Frame
                                      analisi + recorder
                                                |
                                      cattura / report JSON
                                                |
                                      replay -> stesso Engine
~~~

Il gateway locale, quando scelto dall'utente, precede i consumer UDP e inoltra datagrammi opachi. Non normalizza, non corregge e non interpreta la telemetria.

Il motore matematico dipende da `Frame`, non dal parser o dal renderer. `adapter` è il confine con `Snapshot`. Normalizzazione, analisi e I/O del recorder avvengono sul worker RIE; anche creazione, header e flush iniziale sono sul worker, con handshake all'avvio per restituire errori. Il receiver usa invio non bloccante e conta le perdite. La copia dei raw in un `Vec` resta un costo del produttore quando la registrazione è attiva.

Il contratto conserva sorgente, epoca, UID, generazione, timeline, vettura, formato, game year, pista/lunghezza, eventuale chiave mod, session type, formula, team e mescola osservata. Ogni canale disponibile conserva sorgente, frame ed età; i timestamp della cattura sono in microsecondi monotoni. Le assenze sono esplicite.

| Canale | Disponibilità RIE attuale | Limite |
|---|---|---|
| Cronometro, distanza, numero giro, invalidità e box | `LapProgress`, principalmente da Lap Data EA | Il bridge Swofty non alimenta il `lap_clock` RIE |
| Velocità, throttle, brake, gear, RPM | Canale opzionale `Inputs` | Velocità passata dallo Snapshot in km/h interi, poi convertita; niente precisione float Live aggiuntiva |
| Posizione XYZ | Motion EA, opzionale | WORLD Live non viene trasformato automaticamente in Motion/traccia RIE |
| Cautela | SC/sessione e flag FIA disponibili | È un valore derivato; provenienza/età non indipendenti per ogni campo sottostante |
| Fuel, ERS, temperature/usura, penalità | Funzioni dello Snapshot/HUD e, per UDP, raw registrabili | Non costituiscono una serie fisica completa nel contratto comparativo RIE |
| Sterzo, accelerazioni, ruote/slip, setup, assistenze, meteo completo, fuel kg, età gomme | Non normalizzati in modo sufficiente per il coach | Non è possibile attribuire causalmente un delta a questi fattori |

La fusione usa disponibilità per gruppo e compatibilità conservativa. Le identità Live ed EA e i rispettivi frame non sono equiparati. `Udp` e `Mixed` possono condividere il dominio del cronometro EA soltanto con formato noto uguale e identica identità EA; questo non rende allineati gli input Live. Il descrittore conserva metadati già osservati, mentre il frame continua a dichiararne l'eventuale assenza corrente.

Esistono ancora I/O legacy distinti dal recorder: persistenza TT sul receiver e log diagnostico sincrono nell'app. Lo spostamento del catalogo ERS in un job dedicato evita la scansione/decompressione nel percorso di ricezione; risultati di epoca/sessione/riavvio precedenti vengono scartati.

Riferimenti: [model.rs](../src/intelligence/model.rs), [adapter.rs](../src/intelligence/adapter.rs), [worker](../src/intelligence/mod.rs), [receiver](../src/udp/mod.rs), [sources](../src/telemetry/sources/mod.rs).

## 4. Funzionalità implementate e maturità dei moduli

| Modulo | Stato di implementazione | Evidenza e maturità | Estensione ancora necessaria |
|---|---|---|---|
| Parser e lifecycle UDP | Completi per i pacchetti/campi effettivamente supportati, nei formati 2025/2026 | Test binari e prime catture EA 2026: M2 limitato | Copertura reale rappresentativa delle altre modalità/build; non tutto il protocollo è normalizzato |
| Lettura Swofty e fusione | Reader read-only, ABI/seqlock, maschere, lifecycle e fallback implementati | Fixture e prime catture miste: M2 limitato; Swofty-only RIE incompleto | Cronometro/invalidità, posizione e provenienza più completa; verifica build/gruppi reali |
| Contratto normalizzato e adapter | Completi nel perimetro iniziale | Round trip e replay reali: M2 | Canali fisici e contesto necessari a diagnosi e strategie |
| Worker, coda e diagnostica | Completi nel perimetro attuale | Test di perdite/interruzioni/errori e uso nelle catture: M2 limitato | Stress live lungo, budget complessivi e diagnostica più estesa |
| Telemetry Recorder | Manuale via launcher/CLI, raw UDP e frame, checksum/footer, limite, no overwrite, recupero | Due catture reali complete e due prefissi incompleti: M2 | Rotazione, compressione, archivio indicizzato, guasti disco reali e sessioni lunghe |
| Replay Engine | CLI temporizzata, lettura offline, API step/rewind/seek, stesso motore | Fixture e quattro file reali rianalizzati: M2 | GUI e indice di seek; nuovo decoding dei raw storici |
| Ammissione giri | Copertura, crossing, conferma tempo, motivi latched, interruzioni e contesti | Regressioni note e sette giri reali ammessi: M2 | Ground truth indipendente e validità tardiva History |
| Reference Lap Engine | Miglior giro ammesso e conservato nel contesto corrente | Sintetico e primi confronti reali: M2 | Riferimenti RIE tra sessioni, import esterni, giro teorico e compatibilità fisica completa |
| Confronto spaziale/microsettori | Implementato, con assenze e limiti di interpolazione | Risposte analitiche e output su telemetria reale: M2 come esecuzione | Accuratezza reale rispetto a misure indipendenti e sensibilità alle soglie |
| Track Intelligence | Mediana multi-giro, dispersione, curvatura XZ e segmenti provvisori | M1 come qualità geometrica; prima esecuzione reale M2 limitata | Confronto metrologico, chiusura periodica, bordi/mezzeria, database e correzione manuale |
| Performance Analytics | Media, mediana, MAD, stddev, report e tracce | M2 per tempi osservati; interpretazione avanzata M1 | Dashboard, debrief evoluto, storico persistente e analisi per condizioni |
| Validazione/calibrazione offline | Annotazioni esterne, impronta/ancore, metriche, profili, confronto e batch | M1 per metriche con risposte note; esercitata su reali non annotati | Dataset indipendente, incertezza, criteri di promozione dei profili |
| TT HUD legacy | Tracker e riferimenti persistenti separati; riconciliazione History specifica | Test dedicati e contesto applicativo esistente: M2 limitato | Non trasferisce automaticamente le sue garanzie al motore RIE |
| Radar, vicini, trend gap e alert | Ausili locali implementati negli HUD | M1 per efficacia come assistente; test sintetici e prove native | Video/audio e casi reali annotati di traffico, doppiaggi, attacco/difesa |
| Chime radar | Worker WinMM, volume, coda limitata, isteresi/cooldown | M1; PCM e gating testati | Latenza/utilità/distrazione con audio reale |
| Pannello e quattro overlay | Integrazione nativa funzionante; riepilogo RIE in diagnostica | Test Win32 e matrici native sintetiche | Profiling lungo con gioco; nessuna dashboard analitica RIE dedicata |
| Gateway UDP locale | Fan-out, CLI/config, socket separati, contatori e test implementati | M1: sette test e benchmark sintetico | Validazione con sessione reale e più programmi; invio OS non è conferma di consegna |

### 4.1 Funzioni complete nel perimetro iniziale

Sono effettivamente presenti: identificazione e separazione dei contesti; assenze esplicite; esclusione dei giri non confrontabili; scelta del riferimento; interpolazione per metri; delta totale/cumulativo/di segmento; differenze di input e separazione delle linee quando disponibili; statistiche sui giri ammessi; recorder/replay deterministici per gli stessi frame; esportazione JSON/CSV; errori e copertura nella diagnostica; strumenti di revisione offline.

La CLI offre `demo`, `record`, `analyze`, `replay`, `prepare`, `timeline`, `evaluate`, `compare` e `calibration-template`. La registrazione è esplicita, anche tramite `Avvia-registrazione.cmd`; un normale avvio senza opzioni non avvia il recorder. I report vengono esportati su richiesta/uscita, non come coaching live negli HUD.

### 4.2 Funzioni parziali

Recorder, replay, pista, riferimenti, analytics e validazione hanno un percorso verticale funzionante ma restano parziali rispetto alla piattaforma estesa. In particolare: stop al limite file senza rotazione; raw UDP conservati ma non riparsati dal replay; seek senza indice; geometria sperimentale; riferimenti limitati ai contesti/giri in memoria; annotazioni esterne senza editor integrato; profili di soglie soltanto offline; diagnostica senza dashboard analitica dedicata.

Le milestone 1-3 hanno quindi un nucleo utilizzabile; la milestone 8 ha statistiche/report iniziali. Le milestone di coach, battle tattico, engineer, strategia e adattamento restano aperte. La qualità ha test e misure, ma non una validazione rappresentativa continuativa in pista.

## 5. Funzionalità mancanti

| Funzionalità richiesta | Stato e motivazione |
|---|---|
| Driving Coach | M0 come detector di errori: nessuna classificazione di frenata anticipata/tardiva, trail braking, rilascio, accelerazione, marce o responsabilità del tempo perso |
| Diagnosi fisica | M0 per bloccaggio, wheelspin, sottosterzo/sovrasterzo, aderenza, bilanciamento e consigli setup fondati sui relativi canali |
| Battle Assistant tattico | M0: nessuna previsione di sorpasso, scelta di attacco/difesa, probabilità o piano basato sul traffico |
| Predictive Engine | M0: nessun modello di tempi futuri, degrado, consumo o esiti probabilistici |
| Strategy Engine | M0: nessuna ottimizzazione gomme/pit window/undercut/overcut, meteo, fuel o deploy ERS |
| Adaptive Learning | M0: nessun modello persistente del pilota né aggiornamento automatico delle soglie |
| Virtual Race Engineer | M0: manca l'orchestratore che combina evidenze, priorità, contesto e consigli |
| Radio Message Manager | M0 come sistema semantico: mancano coda dei consigli, priorità/interruzione vocale, deduplica semantica, TTS e misure di utilità |
| Voce e conversazione | M0: niente STT, microfono, richieste vocali, dialogo ingegnere o modelli vocali integrati |
| AI/ML generativo | M0, intenzionalmente non aggiunto; nessun servizio cloud o modello addestrato |
| Analytics estesi | Mancano skill/confidence score validati, giro teorico, debrief avanzato, archivio storico e confronti RIE tra sessioni |

`fuel_remaining_laps` è un valore ricevuto dal gioco. Le percentuali ERS e gli avvisi di usura/temperatura sono rappresentazioni di dati e soglie locali. Non costituiscono un motore predittivo o strategico. Le osservazioni manuali di guida nelle annotazioni non vengono valutate come output di un coach inesistente.

## 6. Algoritmi matematici e statistici effettivi

Riferimenti: [analysis.rs](../src/intelligence/analysis.rs), [track.rs](../src/intelligence/track.rs), [validation.rs](../src/intelligence/validation.rs).

### 6.1 Tempo, contesto e ammissione dei giri

Il motore verifica ordine dei timestamp di cattura e del clock di gioco, progressione di distanza/cronometro, identità e continuità dei campioni. Il passaggio sul traguardo richiede prossimità spaziale a fine/inizio, cronometro coerente, numero giro invariato o incrementato di uno e clock di ricezione non decrescente entro il limite temporale. Il tempo finale deve essere confermato dal `previous_ms` successivo e compatibile con l'ultimo cronometro osservato.

Sono gestiti contatore TT invariato, partenza lanciata con clock zero e aggiornamenti su tick adiacenti. Campioni oltre il tempo finale confermato vengono rimossi prima del controllo di copertura. Una distanza quantizzata ripetuta conserva il primo tempo, senza spostare artificialmente il delta all'ultima pubblicazione. Pubblicazioni identiche possono completare input/coordinate mancanti dello stesso campione.

L'ammissione richiede almeno tre campioni, inizio/fine osservati nelle tolleranze, tempo finale positivo e nessun motivo di esclusione. Il giro corrente non concluso resta fuori dal report. Il riferimento è il minimo tempo dei giri ammessi ancora conservati; non un tempo estrapolato o una previsione.

### 6.2 Ricampionamento, interpolazione e delta

I campioni sono decimati per avanzamento spaziale. `partition_point` cerca i due punti adiacenti; per `d0 <= d <= d1` si usa:

~~~text
f = (d - d0) / (d1 - d0)
y(d) = y0 + (y1 - y0) * f
delta_cumulativo(d) = t_giro(d) - t_riferimento(d)
delta_segmento = [t_giro(d1)-t_giro(d0)] - [t_rif(d1)-t_rif(d0)]
delta_totale = tempo_finale_giro - tempo_finale_riferimento
~~~

Tempo, velocità, pedali e coordinate interpolano linearmente quando entrambi gli estremi sono disponibili e la lacuna è ammessa. Gear/RPM scelgono il campione più vicino (`f < 0,5` per quello precedente). Non si estrapola a zero/traguardo né si riempiono assenze con zero. La velocità viene convertita con `m/s = km/h / 3,6`.

Delta positivo significa giro più lento. Il delta di microsettore è il tempo perso nel segmento, non il delta cumulativo al suo termine. La somma dei microsettori disponibili può essere parziale e non viene forzata a uguagliare il delta totale ufficiale. La separazione fra linee è `sqrt(dx² + dz²)`: planare, senza lato o attribuzione di errore.

### 6.3 Statistiche del passo

Sui soli giri ammessi e conservati si calcolano media aritmetica, mediana, `MAD = mediana(|x-mediana(x)|)` e deviazione campionaria `sqrt(sum((x-media)²)/(n-1))`, in millisecondi. La MAD è **non scalata** e non viene usata per eliminare automaticamente outlier: l'ammissione dipende dalle regole del giro. Con un solo giro la deviazione standard è assente; una MAD zero su un campione minuscolo non dimostra consistenza del pilota. Campioni vuoti/non finiti non producono statistiche valide.

### 6.4 Traiettoria, dispersione, curvatura e segmentazione

Per ogni distanza della griglia si interpolano le coordinate dei giri ammessi. Servono almeno `min_track_laps` contributi a quel punto. Il punto ricostruito è la mediana separata degli assi XYZ; la dispersione è la mediana delle distanze euclidee 3D da quel punto. Il supporto globale conta l'unione dei giri che hanno effettivamente contribuito.

La curvatura firmata di Menger nel piano XZ è:

~~~text
k = 2 * cross(AB, BC) / (|AB| * |BC| * |AC|)     [m^-1]
~~~

Con denominatore troppo piccolo è indisponibile. I segmenti raggruppano punti contigui di curvatura sopra soglia e dello stesso segno; la lunghezza minima filtra sequenze corte. L'apice è il massimo di `|k|` nel segmento. Non è automaticamente l'apice di guida, il minimo di velocità o un numero curva ufficiale. La griglia non chiude periodicamente il traguardo: estremi senza curvatura e possibili frammentazioni restano limiti.

### 6.5 Metriche del validatore

Il positivo della classificazione è il **rifiuto del giro**, non un errore di guida. Su giri conservati e revisionati: precision `TP/(TP+FP)`, recall `TP/(TP+FN)`, F1 `2TP/(2TP+FP+FN)`, FPR `FP/(FP+TN)`, FNR `FN/(TP+FN)`. Denominatori nulli danno `null`.

Ogni motivo è un'opportunità binaria per giro, valutata solo se dichiarata esaustivamente revisionata. L'offset è `(prima_rilevazione_us - onset_annotato_us)/1000`, anche negativo. I tempi finali hanno errore medio firmato, MAE e massimo assoluto sulle sole coppie disponibili; le predizioni di tempo mancanti sono contate a parte. Non sono presenti intervalli di confidenza, stima di incertezza per sessione o promozione statistica automatica dei profili.

### 6.6 Algoritmi degli ausili HUD, separati dal coach RIE

Il radar proietta le differenze di posizione sulle direzioni locali XZ, ortogonalizzando gli assi, e usa distanza euclidea e heading relativo. Il chime applica livelli, isteresi e cooldown. Il trend dei gap confronta intervalli della stessa auto su finestre coerenti nei due clock, senza modello predittivo.

Gli alert visuali selezionano per priorità e tempo di ricezione; gli eventi sono deduplicati e gli stati invariati non estendono continuamente la visibilità. Le curve nominate dell'HUD usano tabelle offline e normalizzazione della distanza, separate dalle curve ricostruite dal RIE. Il TT legacy interpola la propria traccia e applica History con una logica indipendente dal RIE.

## 7. Soglie, euristiche e limiti

### 7.1 Configurazione matematica RIE

Tutti i default seguenti sono ingegneristici/sperimentali, non il risultato di una calibrazione reale validata.

| Parametro | Default | Uso |
|---|---:|---|
| `sample_step_m` | 5 m | Decimazione e griglia dei confronti/geometria |
| `microsector_m` | 100 m | Segmenti temporali, indipendenti dalle curve ufficiali |
| `max_gap_m` | 50 m | Lacuna spaziale massima |
| `max_gap_us` | 250.000 µs | Età del lap clock, discontinuità e limiti temporali di interpolazione/conferma |
| `boundary_m` | 25 m | Copertura e riconoscimento del traguardo |
| `max_alignment_us` | 50.000 µs | Differenza di età fra canali con stessa sorgente e stesso frame |
| `min_track_laps` | 3 | Contributi minimi per ricostruire un punto |
| `curve_radius_m` | 300 m | Segmentazione se `abs(k) >= 1/300 m^-1` |
| `min_curve_length_m` | 20 m | Estensione minima di un segmento curvo |
| `max_laps` | 32 | Ultimi giri conservati per contesto |
| `max_samples` | 16.384 | Campioni massimi per giro |
| `max_sessions` | 8 | Contesti conservati, con conteggi omessi |

L'allineamento richiede anche uguaglianza di sorgente e frame: 50 ms da soli non autorizzano la fusione temporale. Il clock di gioco può arretrare al massimo della tolleranza di 1 ms prima di generare interruzione. Per la curvatura, il denominatore deve superare `1e-9`; i vicini devono stare entro `2,01 * step`, e la contiguità dei segmenti entro `1,01 * step`.

`Config::validate` controlla valori finiti/positivi e relazioni fra limiti: step almeno 1 m; gap temporale 1.000-2.000.000 µs; supporto pista 2-32; retention 2-64 giri e 1-16 contesti; campioni 3-65.536; allineamento non oltre il gap. La configurabilità non equivale a tuning automatico.

### 7.2 Esclusioni e validità

I 24 motivi esposti dal validatore sono: `partial_start`, `insufficient_samples`, `missing_start_coverage`, `missing_end_coverage`, `unconfirmed_finish`, `invalid_frame`, `capture_clock_reversed`, `queue_loss`, `missing_source_context`, `game_clock_reversed`, `not_driving`, `missing_lap_clock`, `missing_track_length`, `invalid_lap`, `pit_lap`, `caution`, `unknown_flags`, `unknown_track_identity`, `unknown_session_type`, `missing_comparison_metadata`, `sample_gap`, `progress_reversed`, `lap_counter_jump`, `sample_limit`.

Cautela vera esclude il giro. Flag sconosciuti lo escludono fuori dal TT (`session_type=18`); il TT ha questa eccezione esplicita. Se team/mescola già noti diventano indisponibili durante la guida, il giro viene escluso. Metadati mai disponibili non diventano dati verificati: la compatibilità fisica resta incompleta.

Il frame normalizzato limita, fra l'altro, vettura a 0-31, pista a 1-100.000 m, distanza a -10.000-100.000 m, velocità a 0-200 m/s, pedali a 0-1, marce a -1..8 e coordinate a ±1.000.000 m. Distanza oltre la lunghezza nominale è ammessa soltanto con scarto **inferiore a 1 m**, conservando il float originale; scarto >=1 m resta errore. Età impossibili e valori non finiti sono respinti.

### 7.3 Disponibilità delle sorgenti e storage

| Politica | Valore/regola | Significato |
|---|---|---|
| Snapshot rapido | 500 ms | Scadenza dei canali rapidi HUD; il RIE applica anche i propri limiti più stretti |
| Sessione/danni | 2 s | Scadenza del gruppo, non validità universale dei singoli campi |
| History / partecipanti | 5 s / 10 s | Politiche dei consumatori esistenti |
| Fusione UDP/Live | UDP locale, nome univoco concordante, session type e giro uguali, differenza lunghezza <=1 m, distanza <=25 m | Compatibilità conservativa; nessuna equivalenza fra vehicle ID e participant index |
| Reader mapping | Fino a 4 tentativi seqlock; polling minimo 8 ms; riapertura dopo 1 s | Coerenza, scadenza e recupero; non garanzia di latenza end-to-end |
| Pubblicazioni Live periodiche | Circa 16 ms quando attive, oltre agli aggiornamenti | Non tutte sono misure fisiche indipendenti |
| Coda RIE | 64 elementi | `try_send`, perdite diagnosticate e interruzione sul campione successivo pertinente |
| Cattura | 256 MiB per file; minimo accettato 8.192 B | Stop con errore/incompletezza al limite, senza rotazione |
| Record / raw UDP | 1 MiB / 65.535 B massimi | Limiti di importazione/scrittura |
| Flush / footer | Intervallo osservato di 1 s; riserva 4.096 B; `sync_all` finale | Non un sync persistente dopo ogni campione |
| Replay / JSON validazione | Import cattura <=1 GiB; JSON <=4 MiB | Limiti di sicurezza, non budget globale del report |

La cattura usa record con checksum FNV-1a 32 bit. Le annotazioni sono associate tramite dimensione/impronta FNV-1a 64 bit e ancore dei giri. Sono controlli di corruzione/associazione accidentale, non autenticazione crittografica. Un footer completo con zero frame resta una cattura vuota.

### 7.4 Euristiche HUD e audio

| Funzione | Soglie/regole effettive |
|---|---|
| Radar | Raggio configurato default 10 m; prossimità `min(raggio,8 m)`, livello più vicino a metà soglia; isteresi 1 m sul livello interno e 2 m su quello esterno; differenza quota massima 5 m; cooldown chime 2 s |
| Chime | 100 ms, 660 Hz, PCM mono 22.050 Hz; coda di una richiesta; volume default 15%; gating per visibilità/guida/assenza dati |
| Gap trend | Finestra >=1 s sia nel clock gioco sia in ricezione; variazione <=-50 ms / >=50 ms; reset su dato assente, clock fermo, identità diversa o gap temporale >500 ms |
| Banner | Durata massima 5 s; priorità: rossa 100, SC/VSC 90, gialla 80, penalità 70, warning 60, blu 50, scacchi 40, verde 30; aumenti contatori richiedono precedente recente |
| Curve nominate HUD | Tabella offline; differenza lunghezza ammessa <=5% dal riferimento; mantenimento curva precedente nei raccordi <=300 m; nessuna numerazione automatica delle piste moddate |
| Indicatori gomme | Temperature default 85-105 °C; usura warning 35%, critica 65%, configurabili; colori, non un modello di degrado |
| Shift | Soglia visiva fissa 12.500 RPM nelle marce 1-8; alternanza 100 ms; indicatore locale, non consiglio adattivo di cambiata |

Queste euristiche sono testate nei casi sintetici pertinenti. Mancano misure rappresentative di falsi avvisi, utilità e distrazione reali. Il volume nullo delle prove native storiche non valida l'audio ascoltato in gara.

## 8. Stato dell'Adaptive Learning

**Non implementato (M0).** Non esistono modello persistente del pilota, aggiornamento online dei parametri, apprendimento del degrado/consumo, adattamento per stile o condizioni, riaddestramento, valutazione su holdout o rollback automatico di un modello.

`track::learn` è un aggregato deterministico delle traiettorie ammesse. La scelta del best lap è una selezione del minimo. Media/MAD e profili JSON non costituiscono Adaptive Learning. Anche `FpsLimit::Adaptive` riguarda il refresh del monitor, senza relazione con l'apprendimento del pilota.

La base disponibile è un sistema di **calibrazione manuale offline**: profilo versionato con ID/revisione, motivazione, `Config`, scope e gruppi/UID usati per calibrare. Scope: formato, game year, pista/key mod, session type, formula, team e mescola osservata. Campi richiesti ma assenti fanno rifiutare l'applicazione del profilo.

Il baseline in [calibration-baseline-v1.json](../validation/calibration-baseline-v1.json) dichiara default sperimentali, con gruppi/UID di calibrazione vuoti. Il [manifest di esempio](../validation/dataset.example.json) è vuoto. Il valutatore/batch impedisce sovrapposizioni dichiarate per gruppo, impronta e UID; non può correggere gruppi assegnati erroneamente da un umano. Nessun profilo è promosso automaticamente al live e il default live resta esplicito nel codice.

## 9. Verifiche automatiche effettivamente eseguite

Ambiente: Windows, Rust/Cargo 1.99.1, GNU `stable-x86_64-pc-windows-gnu`, LLVM già presente in `.cache/build-tools`, Ryzen 5 7600, 12 processori logici. Flag come in `Build.ps1`: `-C linker=rust-lld -C linker-flavor=ld.lld`. Nessun nuovo pacchetto aggiunto per l'analisi.

I log di questa analisi sono in `.cache/status-report-20261207`. La suite finale usa `final-target`; Release/benchmark del working tree usano `current-target`, distinti dalla copia immutata del commit iniziale. Il controllo hash finale dei sorgenti/script/manifest riporta **zero variazioni** fra inizio e fine dell'ultima suite.

### 9.1 Formattazione

`cargo +stable-x86_64-pc-windows-gnu fmt -- --check`: **passato**. Log `final-fmt.log`. Il comando verifica e non riscrive il codice.

### 9.2 Cargo check

`cargo +stable-x86_64-pc-windows-gnu check --locked --all-targets`: **passato**. Log `final-check.log`.

### 9.3 Clippy

`cargo +stable-x86_64-pc-windows-gnu clippy --locked --all-targets --all-features -- -D warnings`: **passato**. Log `final-clippy.log`, inclusa la configurazione riservata ai test.

### 9.4 Test automatici

`cargo +stable-x86_64-pc-windows-gnu test --locked --features test-sources -- --test-threads=1`: **266 passati, zero falliti/ignorati**. Log `final-tests.log`.

| Gruppo | Test passati |
|---|---:|
| Unit test libreria, inclusi worker, mapping, audio, input, grafica/pannello e gateway | 84 |
| CLI gateway | 1 |
| Alerts | 8 |
| Corners | 3 |
| Game data | 7 |
| Gateway integrazione | 4 |
| Intelligence | 29 |
| Penalties | 5 |
| Protocol | 55 |
| Radar | 8 |
| Swofty | 8 |
| Telemetry sources | 11 |
| Time Trial | 28 |
| UDP | 4 |
| Validation | 11 |
| **Totale** | **266** |

I due altri binari e i doc-test non definiscono ulteriori test. I sette test aggiunti dal gateway sono distribuiti fra libreria, CLI e integrazione.

Le 29 prove RIE coprono, fra l'altro: pubblicazioni sub-microsecondo, distanza quantizzata ripetuta, metadati temporaneamente assenti, continuità Mixed/UDP senza inventare input, dieci cambi di contesto da separare, partenza lanciata, trimming al tempo ufficiale, interpolazione spaziale, microsettori non lineari, statistiche/outlier, curvatura firmata, clock invertito, pause/box/cautela/perdite, retention, recovery/corruzione/versioni, limiti recorder, errore di creazione, scarto nominale <1 m e round trip UDP/live/replay. Il worker ha anche il test della posizione delle perdite nella coda.

Gli 11 test del validatore coprono etichette vuote, formule con risposte note, denominatori nulli, first latch, MAE/offset, impronta/ancore, scope/config, leakage, confronto profili, compatibilità dei vecchi frame, CSV e supporto geometrico. Un test di formula con precision 0,5 o MAE 0,5 ms è una fixture controllata, non un risultato sul pilota.

**Esiti intermedi da non nascondere:** il primo passaggio di questa analisi ha contato 261 test passati mentre il repository stava cambiando; non è una baseline atomica del commit iniziale. Il valore 259 appartiene alla verifica storica pre-gateway documentata il 6 dicembre. Una successiva suite senza feature ha registrato 250 passati e un fallimento TT, poi si è arrestata: `actual_udp_keeps_the_delta_scoped_to_the_current_session_across_source_and_demo_changes` ha letto il feed Swofty reale con F1_25 attivo. I gruppi successivi non erano stati eseguiti. La feature `test-sources`, aggiunta esternamente durante l'analisi e ora usata da `Build.ps1 -Test`, isola anche i mapping dei test di integrazione; la suite conclusiva sopra passa con gioco aperto. Non sono stati fermati processi del gioco né indebolite asserzioni.

La storia documentata passa da 231 a 238, 254, 256, 259 e infine 266 test: sono revisioni diverse, non conteggi da sommare. Il precedente problema GDI è descritto come helper di test con bitmap insufficiente, poi corretto mantenendo le asserzioni. L'esecuzione seriale resta la procedura del repository.

### 9.5 Build Release

`cargo +stable-x86_64-pc-windows-gnu build --locked --release --bins`: **passato**, senza feature di isolamento, per Halo, race-intelligence e gateway. Log `isolated-current-release.log`; hash in `final-binaries.json`.

È passata anche la build del commit iniziale esportato (`base-release.log`). Durante l'avanzamento esterno del gateway un primo tentativo era bloccato dal benchmark ancora assente; altri tentativi con cache condivisa fra due copie dei sorgenti hanno dato import irrisolto. Questi tentativi non sono usati come diagnosi di un difetto Release corrente: la build conclusiva in una directory distinta è passata. I log intermedi restano conservati.

### 9.6 Benchmark sintetici

Passati `intelligence`, `intelligence_allocations`, `sources`, `parser` e `gateway`, tutti con `cargo ... bench --locked --bench <nome>`. Log `isolated-current-bench-*.log`. Risultati e limiti nella sezione 10.

### 9.7 Self-check CLI e replay reali

`scripts/Test-RieValidation.ps1` ripetuto con il binario Release della base immutata: **passato** (`cli-self-check.log`). Verifica 801 osservazioni, quattro tempi noti, template senza accuracy, batch ripetuto senza differenze, MAE sintetico zero e rifiuto di overwrite/leakage per gruppo/impronta/UID. Il MAE zero di questa fixture non è una misura reale.

Quattro file reali rianalizzati con `rie-deterministic-3`; due valutazioni TT con le annotazioni disponibili restano a **zero giri revisionati** e metriche `null`. Replay temporizzato reale a 100x: 87.962 frame, un giro ammesso, file correttamente incompleto (`real-replay-100x.log`). Non si tratta di nuove sessioni live.

## 10. Risultati dei benchmark e ottimizzazioni

### 10.1 CPU RIE: misure del 7 dicembre

| Misura | Working tree corrente | Base immutata c12f107 |
|---|---:|---:|
| Ingest, media ns/frame | 112,8 | 65,0 |
| Ingest, p95 delle medie batch ns/frame | 200,7 | 73,5 |
| Ingest, p99 delle medie batch ns/frame | 292,3 | 85,0 |
| Report con geometria, singola misura µs | 124 | 82 |
| Normalizzazione Snapshot, media ns | 155,4 | 106,1 |
| Serializzazione osservazione, media ns | 1.388,0 | 1.097,5 |

L'ingest usa 50 batch da 801 frame sintetici. Normalizzazione/serializzazione hanno 100 warm-up e 10.000 misure. I percentili dell'ingest sono **percentili delle medie dei batch**, non latenze dei singoli frame; i timer hanno risoluzione visibile negli altri percentili. Il tempo del report è una singola osservazione.

Il carico non è isolato: durante la sequenza successiva F1_25 è attivo e sono state eseguite altre compilazioni/verifiche. Le differenze fra queste due colonne non misurano il costo causale del gateway, né una regressione/miglioria degli algoritmi RIE.

Storico conservato: primo incremento 63,1 ns/frame; correzione TT 86,6; audit finale 93,4; correzione Mixed/FP 104,0. L'audit include anche ripetizioni 133,4-139,3 e un passaggio 175,3 ns/frame. Versioni, diagnostica e carico differiscono: **nessun miglioramento CPU generale o impatto FPS nullo è dimostrato**.

### 10.2 Allocazioni Rust

| Caso sintetico | Alloc/realloc | Byte richiesti totali | Picco vivo richiesto | Residuo nello scope |
|---|---:|---:|---:|---:|
| Engine, 801 frame | 32 | 180.211 | 91.507 B | 0 |
| Report con pista, stato attuale | 50 | 139.120 | 77.484 B | 0 |
| Serializzazione di un frame | 4 | 1.920 | 1.024 B | 0 |

L'audit aveva misurato il report prima del riuso dei buffer geometrici: **1.053 chiamate**, 203.404 B richiesti e picco 81.004 B. Il risultato finale di 50 chiamate è una riduzione del **95,3% delle chiamate nella fixture**, confermata oggi; non una riduzione equivalente della RAM del processo. Il conteggio intermedio 49 precedeva il conteggio esatto dei giri di supporto. L'allocator del benchmark esclude heap Windows/COM/GPU e gioco; zero residuo nello scope non è una prova generale di assenza di leak nell'app.

### 10.3 Pipeline e disco, working tree corrente

Cinque esecuzioni per stage, 801 frame. Pipeline include creazione, chiusura e sync finale; raw sintetici e replay con cache OS calda.

| Stage | Pipeline media / max ms | Replay media / max ms | File B |
|---|---:|---:|---:|
| Pass-through offline | <0,001 / 0,001 | n/a | 0 |
| Analisi e report | 0,182 / 0,327 | n/a | 0 |
| Solo recorder raw | 5,629 / 6,076 | 8,370 / 9,035 | 1.191.287 |
| Solo recorder normalizzato | 5,341 / 6,891 | 10,749 / 11,944 | 662.469 |
| Analisi + raw + normalizzato + report | 10,098 / 18,605 | 11,519 / 12,374 | 1.853.558 |

Il replay del solo raw verifica/attraversa i record ma non produce frame di analisi. Il pass-through non è l'app nativa con RIE disabilitato. La pipeline completa aveva 8,045 ms medi nell'audit, 9,943 nella correzione successiva e 11,793 nella base immutata ripetuta oggi: campioni brevi e variabili, non una certificazione del throughput disco live.

### 10.4 Parser e sorgenti

| Operazione sintetica | Media ns | p95 ns | p99 ns |
|---|---:|---:|---:|
| Parse official Swofty | 26,2 | 100 | 100 |
| Parse Live | 473,0 | 500 | 500 |
| Normalizzazione Live | 377,0 | 400 | 500 |
| Waiting | 146,2 | 200 | 200 |
| UDP-only | 140,2 | 200 | 200 |
| Swofty-only | 267,1 | 300 | 400 |
| Misto | 456,7 | 500 | 600 |

20.000 operazioni per caso, senza socket, mapping effettivo, rendering o audio. Parser Car Telemetry: 2.000.000 parse, **140,13 ns/pacchetto** nella misura corrente; 40,64 nella base immutata ripetuta e 49,76 nell'audit precedente. La forte variabilità impedisce un confronto causale di prestazioni.

### 10.5 Gateway locale

Benchmark sintetico con due consumer; include send, relay, receive e verifica dei byte.

| Payload | Datagrammi | Media µs | p95 µs | p99 µs | Errori uscite |
|---|---:|---:|---:|---:|---:|
| 64 B | 5.000 | 15,499 | 22,200 | 39,700 | 0 |
| 1.448 B | 5.000 | 16,656 | 24,500 | 45,700 | 0 |
| 4.096 B | 5.000 | 16,367 | 21,800 | 41,100 | 0 |

Dieci poll idle bloccanti: 1.084,6 ms; 15.000 datagrammi totali. Non misura fan-out in una sessione reale, consegna a software terzi, latenza ottica o FPS.

### 10.6 Prove native storiche con overlay

Evidenze dell'audit del 6 dicembre, rilette dai CSV locali: sette prove TT Demo e sette UDP gara **sintetiche**, 5 s/caso, una ripetizione, scala 0,65, Halo Modern, 60 Hz, audio a zero. Non ripetute come test live in questa analisi. In TT Tyres resta intenzionalmente nascosto; la matrice gara verifica anche quel renderer.

| UDP sintetico gara | CPU processo % | Working set MiB | Picco private campionato MiB | Draw p95 ms | GPU p95 ms | RX->submit p95 ms |
|---|---:|---:|---:|---:|---:|---:|
| HUD invisibili, RIE attivo | 0,68 | 58,71 | 74,42 | n/a | n/a | n/a |
| Halo | 1,93 | 71,82 | 82,10 | 3,23 | 5,91 | 9,92 |
| Tyres | 1,54 | 67,70 | 85,26 | 1,48 | 0,23 | 12,87 |
| Radar | 1,07 | 65,36 | 75,89 | 1,00 | 0,91 | 6,34 |
| Corners | 0,68 | 59,96 | 72,63 | 0,54 | 3,00 | 10,85 |
| Tutti | 5,55 | 73,96 | 91,62 | 13,05 | 9,56 | 18,22 |
| Tutti + recorder | 4,97 | 74,44 | 92,38 | 11,95 | 12,82 | 26,53 |

Zero errori di presentazione/perdite di coda/datagrammi malformati nei casi documentati. CPU normalizzata sui 12 processori logici; GPU è durata dei comandi, non utilizzo percentuale; RX->submit termina all'invio a Present, non al display. Il risultato più basso col recorder non dimostra un beneficio dell'I/O. Draw p95 vicino a 13 ms richiede misure lunghe rispetto al periodo di 16,67 ms a 60 Hz.

Recorder nativo Demo: 302 osservazioni, zero raw, completo. UDP gara sintetico: 2.346 osservazioni, 2.345 raw, 4.415.953 B, completo; analisi live/replay identiche per entrambi. Questi file non appartengono al dataset reale.

Una singola analisi offline reale storica aveva 713,985 ms wall, working set massimo campionato 7,20 MiB, private bytes 2,27 MiB, 21 campioni e ultimo campione CPU pre-exit 468,75 ms. È un profilo del processo CLI prima dell'ultima revisione geometrica: non RAM live dell'app, totale CPU finale o impatto sugli FPS.

### 10.7 Ottimizzazioni consegnate e loro portata

Riuso dei buffer di geometria con risultati sintetici conservati; supporto dei soli giri realmente contributori; catalogo ERS asincrono; Snapshot `Copy` e lettura UI con `try_read`; normalizzazione Live una volta per frame; rendering a eventi/scadenze con geometrie, brush, glifi e bitmap in cache. Le prime due hanno evidenze specifiche su allocazioni/correttezza; le altre hanno riscontri architetturali e test, ma non un beneficio FPS causale misurato in gioco. RIE resta attivo anche con HUD nascosti: manca un A/B nativo completo con motore disabilitato.

## 11. Validazione sintetica e telemetria reale

### 11.1 Proprietà verificate con dati sintetici

| Proprietà | Evidenza disponibile | Cosa non dimostra |
|---|---|---|
| Interpolazione e delta | Fixture 801 frame, quattro giri 20.000/21.000/19.500/20.500 ms; riferimento 19.500; delta totale 1.500 ms e 750 ms a 500 m nel caso noto | Accuratezza rispetto al gioco/video |
| Microsettori | Delta costante noto di 150 ms; caso non lineare con segmento 114 ms | Diagnosi della causa del tempo perso |
| Statistiche | Outlier, MAD, stddev e casi n=0/1/non finiti | Profilo di abilità o consistenza universale |
| Geometria | Cerchio analitico, segno/scala/traslazione, degenerazioni, supporto dei contributori | Centro pista, aderenza, apici ufficiali o racing line ottima |
| Lifecycle/ammissione | Invalidità, pit, pausa, caution, clock, perdite, sorgenti e contesti | FPR/FNR reali su condizioni rappresentative |
| Recorder/replay | Round trip, corruzione/troncamento, limiti, creazione esclusiva, errori, parità dello stesso flusso | Resistenza a tutti i guasti disco o recupero di dati mai registrati |
| Valutatore | Metriche con risposte note, split/leakage, null, profili e CLI/batch | Accuratezza reale del motore |
| Swofty/fusione/ERS | Fixture ABI, maschere, TTL, contesti, distinzione watt/joule e attraversamento traguardo | Correttezza della barra ERS aggiornata in pista su ogni build |
| Radar/banner/chime | Proiezioni, prossimità, priorità, gating, PCM e prove native mute | Tempestività percepita, utilità tattica o distrazione |
| Gateway | Byte identici, errori isolati, consumer assente/riaperto, payload e CLI | Consegna/compatibilità operativa dei programmi in una gara reale |

### 11.2 Catture reali rianalizzate durante questa analisi

Percorso comune `exports/`; suffisso `.f1rie`. I tempi sotto sono i tempi EA osservati nei frame, non misure indipendenti da video.

| Cattura | Tipo osservato | Frame / raw | Ammessi / scartati | Tempi ammessi ms | Integrità del file |
|---|---|---:|---:|---|---|
| `sessione-20261206-183001-859` | TT 18, track ID 19, 4.525 m | 82.635 / 109.614 | 2 / 3 | 77.134; 76.861 | Completo, zero perdite dichiarate |
| `sessione-20261206-194452-698` | TT 18, track ID 13, 5.809 m | 82.894 / 109.938 | 1 / 1 | 97.013 | Completo, zero perdite dichiarate |
| `sessione-20261206-223928-550` | Gara 15, track ID 4, 4.664 m | 144.184 / 141.482 | 3 / 1 | 75.409; 76.164; 75.882 | Incompleto: `capture size limit reached` |
| `sessione-20261206-230605-591` | FP1 1, track ID 17, 4.323 m | 87.962 / 84.142 | 1 / 2 | 67.708 | Incompleto: precedente `invalid normalized lap` |

Totale: **397.675 frame normalizzati, 445.176 raw, sette giri ammessi** nei prefissi disponibili. Il replay corrente riporta zero frame normalizzati invalidi nei quattro file letti; questo non prova che i produttori originali non abbiano mai emesso errori: il campione che interruppe il secondo file incompleto non è presente come frame registrato. Nessun dato successivo alla fine dei file è recuperato o inventato.

**Correzione di classificazione documentale:** `PROJECT_STATUS.md` raggruppava le ultime due catture sotto prove libere. `223928` ha invece `session_type=15`, cioè **Race**, mentre `230605` ha 1, Practice 1. La codifica è stata controllata nella specifica EA Season Pack locale, pagina PDF 29 (`.cache/ea-2026-season8.pdf`), già referenziata in [PROTOCOL](PROTOCOL.md). Il report conserva quindi una prima evidenza di gara parziale e una FP1 parziale. Tutti e quattro i contesti analizzati usano formato 2026, game year 25 e formula 13; nessuno espone una chiave `mod_track`. Non sono validazione di circuiti mod identificati dal packet 200.

### 11.3 Evidenze reali disponibili per funzione

La prima TT produce un confronto fra giri con **903 punti di delta temporale/input/separazione linea e 44 microsettori**. La seconda TT ha un solo giro ammesso e nessun confronto fra due giri ammessi. Le statistiche della prima TT hanno n=2; nella seconda la stddev resta assente.

La gara `223928` produce due confronti: **931 e 932 punti temporali**, 45 microsettori ciascuno, con separazione linea disponibile; **zero punti con delta velocità/throttle/brake disponibile** nei due confronti. Produce inoltre `driven_line_experimental`: **3 giri contributori, 931 punti, 14 segmenti curvi provvisori e copertura griglia 0,9978563773** (circa 99,786%). È copertura della griglia ricostruita, non accuratezza geometrica. Mancano confronto indipendente degli apici, posizioni, numero curve e dispersione accettabile.

L'affermazione dell'audit precedente secondo cui mancavano tre giri reali ammessi per la geometria è quindi superata per la sola possibilità di eseguirla su questo file. La qualità della ricostruzione resta sperimentale.

| Cattura | Osservazioni giro | Input allineati | Posizioni allineate |
|---|---:|---:|---:|
| TT 183001 | 82.599 | 51.257 | 66.928 |
| TT 194452 | 61.060 | 37.892 | 49.476 |
| Gara 223928 | 143.129 | 1.734 | 122.889 |
| FP1 230605 | 86.631 | 1.399 | 74.593 |

Questi conteggi includono ripubblicazioni dello Snapshot, non misure fisiche uniche. La scarsità di input allineati nelle catture miste e l'assenza di delta input nei confronti di gara sono limiti concreti per un futuro coach; non vanno risolti equiparando artificialmente i frame Live ed EA.

### 11.4 Portata della validazione reale

È dimostrata un'**evidenza funzionale limitata su telemetria reale** per integrità/lettura dei file, recupero dei prefissi, ammissione di giri, riferimenti, calcoli descrittivi e prima esecuzione geometrica. Le correzioni v3 recuperano tre giri nel file gara e uno nel file FP1, prima non ammessi, conservando i due TT. La tolleranza al metro nominale e la continuità Mixed/UDP hanno anche regressioni dedicate.

Non esiste un ground truth annotato indipendente sufficiente per certificare decisioni, tempi, geometria o input. Le due valutazioni TT ripetute hanno `reviewed_laps=0`, precision/recall/F1/FPR/FNR e MAE `null`; per gara/FP1 non è stato trovato un dataset revisionato equivalente. Zero etichette non significa zero errori.

Il replay usa i frame normalizzati salvati: non ripassa i raw nel parser aggiornato e non certifica l'intera acquisizione live dopo le ultime correzioni. Non è stata condotta una nuova sessione in pista per questo report. La presenza di un gioco/feed reale durante i test ha rivelato contaminazione ambientale, non costituisce una validazione del RIE.

`Source::Udp` identifica il trasporto. `contains_synthetic=false` esclude soltanto Demo/Synthetic espliciti, senza certificare l'origine: un generatore può inviare UDP. Le prove native sintetiche restano separate dai quattro file documentati come reali. I file da 198 B senza osservazioni non sono sessioni utilizzabili per la validazione.

## 12. Audit, correzioni completate e problemi residui

### 12.1 Interventi già implementati

| Area | Correzione/ottimizzazione effettiva | Evidenza e limite residuo |
|---|---|---|
| Interruzioni senza contesto | Marker `missing_source_context` nel successivo frame osservabile | Test live/replay; vecchie catture non recuperano assenze mai registrate |
| Perdite di coda | Contatore fotografato dal produttore, applicato nel corretto ordine | Regressione sulla posizione del marker; stress live lungo ancora necessario |
| Frame non registrabile | Errore di analisi e recorder incompleto espliciti | Test; nessuna promessa di equivalenza col live su dati non salvati |
| Recorder thread | Apertura/header/flush sul worker | Verifica del percorso e test errori di creazione |
| Precisione temporale/float | Offset assoluti quantizzati una volta e `float_roundtrip` | Regressioni; nessuna precisione fisica aggiuntiva inventata |
| Giri reali | Distanza quantizzata, metadati transitori, partenza lanciata, tick al traguardo e trimming | Test e recupero TT; generalizzazione da misurare |
| Parser History | Numeri best lap inutilizzati `199` non usati come indici/rifiuto del record | Test 2025/2026; non aggiunge riconciliazione History al RIE |
| Compatibilità v3 | Dominio EA condiviso UDP/Mixed e distanza <1 m oltre lunghezza intera | Test e replay gara/FP1; nuova cattura live post-fix ancora necessaria |
| ERS Swofty | Potenza in watt distinta dal limite energetico in joule; limite corretto conservato | Test potenza/energia e traguardo; confronto della barra con gioco ancora richiesto |
| Geometria | Buffer riusati e supporto limitato ai contributori effettivi | Risultati sintetici conservati, allocazioni ridotte; qualità reale aperta |
| Ricezione | Catalogo ERS su job separato | Test storico conserva 108/108 datagrammi sintetici |
| Test con gioco aperto | Mapping isolati tramite `test-sources`, anche nelle integrazioni | Suite finale 266 passata; comando senza feature resta sensibile al feed reale |

### 12.2 Problemi e limitazioni conosciuti

| Priorità | Problema/limite attuale | Conseguenza |
|---|---|---|
| Alta | RIE non riconcilia invalidazioni tardive con Session History | Un riferimento ammesso da Lap Data non è certificato rispetto a invalidazioni tardive; il TT legacy separato non risolve il RIE |
| Alta | Contesto fisico incompleto: setup, assistenze, fuel, gomme/condizioni dettagliate | Differenze osservate non dimostrano errori o cause; contesto uguale non prova equivalenza fisica |
| Alta | Input Live ed EA non allineati e copertura effettiva scarsa nei file misti | Confronti temporali possibili senza tracce input utilizzabili; coaching non abilitabile su tali assenze |
| Alta | Limite file senza rotazione, già raggiunto da una cattura reale | Registrazione interrotta; sessioni lunghe incomplete anche senza perdita di coda |
| Alta | Nessun dataset reale indipendentemente revisionato | Accuratezza/FPR/FNR/calibrazione reale non misurabili |
| Media | Swofty-only senza lap clock RIE e senza percorso WORLD->posizione RIE | Acquisibile/mostrabile per canali disponibili, ma non genera riferimenti RIE affidabili |
| Media | Freschezza/provenienza a livello di gruppi, non di ogni campo | Tracciabilità fisica completa non ancora disponibile |
| Media | Retention 32 giri/8 contesti e assenza di budget globale del report | Statistiche limitate alla finestra; profili estremi producono report voluminosi; recall dei giri non conservati non calcolata |
| Media | Interpolazione limitata a 250 ms e decimazione 5 m | Tratti lenti o campionamento rado possono lasciare buchi conservativi; la tolleranza 25 m non prova estremi esatti |
| Media | Geometria planare, estremi non periodici, segmentazione a soglie | Curve spezzate al traguardo, apici non ufficiali, quota/banking non modellati come curvatura 3D |
| Media | Replay dei normalizzati, senza re-decoding raw e senza raw Swofty binari nel recorder | Le correzioni del parser/bridge non sono retrovalidate integralmente dai replay esistenti |
| Media | I/O legacy TT/log e budget render non isolati con gioco | Jitter/contesa e impatto FPS ancora da misurare; nessun vincolo realtime dimostrato |
| Media | Radio/chime senza valutazione audio in pista | Possibili avvisi tardivi, ripetuti o distraenti non quantificati |
| Media | Test senza `test-sources` leggono mapping pubblici | Con gioco attivo la suite può essere contaminata; usare il comando documentato con feature |
| Media | Sorgenti reali 2025, mod track identificati, bagnato/qualifica e sessioni lunghe non rappresentativi | Le evidenze EA 2026 TT/gara/FP1 non si generalizzano automaticamente |

Gli eseguibili distribuiti e quelli già aperti possono appartenere a revisioni diverse: una build riuscita non dimostra che l'utente stia eseguendo quel binario. Questa analisi conserva hash e build isolate; non aggiorna launcher, pacchetti o istanze in esecuzione. Le dipendenze restano locali; non è stato aggiunto cloud, AI, accesso alla memoria del gioco, injection o controllo della vettura.

## 13. Validazioni in pista ancora necessarie

| Area | Prova da eseguire | Evidenza necessaria per concludere |
|---|---|---|
| Correzioni v3 | Nuova cattura dopo riavvio del binario corretto, con più crossing e transizioni UDP/Mixed | Recorder completo, tempi/contesti e assenze coerenti con video/note indipendenti |
| Ammissione/History | Giri puliti, invalidazione anche tardiva, pit, pause, flashback, restart, perdita feed | Opportunità annotate prima delle decisioni, FP/FN per motivo e conteggio giri mancanti |
| Tempo e delta | Cronometro ufficiale/video, riferimenti per distanza/settore con risoluzione dichiarata | Errori/campioni mancanti e copertura, senza ricavare le etichette dall'output RIE |
| Geometria | Almeno tre giri realmente contributori nello stesso contesto, con riferimenti geometrici controllati | Errore posizione/apici, copertura, dispersione e stabilità, anche attraverso il traguardo |
| Swofty e mod | Build verificata, sole sorgenti/miste, maschere parziali, circuito con key 200, riavvio addon | Identità, unità, età, fallback e contatori preservati; capacità mancanti restano assenti |
| ERS | Attraversamento traguardo e confronto della barra col gioco, diversi limiti energetici | Watt/joule e reset corretti sul feed reale aggiornato |
| Radar/gap/banner/audio | Traffico, doppiaggi, cambi di vicino, attacco/difesa, pausa e overlay nascosto, audio registrato | Falsi avvisi, ritardi, ripetizioni, utilità e distrazione annotati |
| Performance | A/B ripetuto con warm-up, risoluzione/layout effettivi, singoli HUD/tutti/recorder e gioco | CPU/RAM/disco/coda/render/GPU separati e FPS del gioco misurati indipendentemente |
| Storage/gateway | Sessione lunga, consumer chiuso/riaperto e programmi reali su porte distinte | Completezza/perdite, limiti operativi e consegna osservata dal consumer; contatore send non basta |

Il [DATASET_GUIDE](DATASET_GUIDE.md) offre già un piano di 16 prove. È necessario estenderlo con i nuovi riscontri: gara 15, geometria reale sperimentale, file al limite, copertura input mista e isolamento dei test. La prova in pista è svolta dal giocatore; il software non guida il gioco.

## 14. Prossimi passi consigliati, in ordine

1. **Consolidare provenienza e dataset.** Conservare commit/diff, SHA256 EXE, build gioco/Swofty, modalità e condizioni; correggere nei manifest la classificazione gara/FP1. Raccogliere almeno quattro giri puliti con conclusione osservata, più una cattura distinta dei casi di esclusione, verificando spazio e footer.
2. **Completare annotazioni indipendenti.** Usare `prepare`/`timeline`, video/note e, se possibile, secondo revisore; separare intere sessioni/clip per calibrazione e valutazione. Fissare prima opportunità, tolleranze e criteri di accettazione. Calcolare metriche solo con denominatori reali e includere i giri non riconosciuti/omessi in una revisione separata.
3. **Chiudere le lacune della fondazione.** Riconciliare History nel RIE; verificare live le correzioni v3; risolvere la copertura temporale degli input con un contratto documentato; estendere canali/provenienza fisica senza inventare sincronizzazione o condizioni. Gestire la durata delle catture e pianificare rotazione/budget dei report.
4. **Validare geometria e soglie.** Confrontare la prima linea reale con riferimenti indipendenti; trattare chiusura del traguardo e segmenti; misurare sensibilità di step/gap/boundary/allineamento su sessioni separate. Promuovere profili soltanto dopo evidenze ripetibili; il profilo attuale resta sperimentale.
5. **Misurare prestazioni e ausili in gioco.** Ripetizioni lunghe con audio, stessi layout e carico; distinguere costo di receiver, RIE, recorder e renderer. Validare il gateway con consumer reali. Conservare `test-sources` nei controlli locali e non confondere i suoi mapping con quelli di produzione.
6. **Implementare un coach circoscritto solo dopo i dati necessari.** Iniziare da una singola osservazione spiegabile di frenata/accelerazione, con evidenze, assenze esplicite e dataset annotato; misurare falsi positivi e stabilità prima di ampliare il perimetro.
7. **Costruire poi VRE, radio e strategia.** Introdurre orchestrazione deterministica, cancellazioni/priorità/deduplica e prove di utilità prima della voce. Predizione e strategia richiedono canali e modelli propri. Adaptive Learning, cloud e generazione AI restano successivi alla validazione della fondazione, secondo `AGENTS.md`.

## 15. Tracciabilità e artefatti di questa analisi

Gli artefatti seguenti sono locali e ignorati da Git; non si presume che accompagnino una copia del solo report:

- `.cache/status-report-20261207/final-results.json`, `final-{fmt,check,clippy,tests}.log`: verifiche finali, 266 test.
- `final-source-before.json`, `final-source-after.json`, `final-source-changes.json`: impronte dei sorgenti; confronto finale vuoto.
- `isolated-current-results.json`, `isolated-current-release.log`, `isolated-current-bench-*.log`, `final-binaries.json`: Release e cinque benchmark correnti.
- `rie-base-c12f107/`, `base-results.json`, `base-release.log`, `base-bench-*.log`: sorgenti immutati e misure della base iniziale.
- `sessione-*-analysis.json`, `real-summary.json`, `eval-real-*.json`, `real-replay-100x.log`, `analyzer-binary.json`: rianalisi dei quattro file, riassunto dei dati e provenienza del binario usato.
- `cli-self-check.log` e cartella indicata dal log: verifica CLI/batch sintetica e relativi artefatti.
- `ea-session-types.txt`: estratto della pagina 29 della specifica EA locale, usato per distinguere Race 15 e Practice 1.
- `results.json`, `tests.log`, `current-*.log`: passaggi intermedi, inclusi stato concorrente, fallimento ambientale TT e tentativi con cache condivisa; non sostituiscono i risultati conclusivi isolati.

Evidenze storiche rilette: `.cache/rie-audit/` (allocazioni, benchmark, valutazioni e matrici native), `.cache/fp-lap-fix/`, `.cache/ers-deploy-fix/` e i quattro file reali in `exports`. I riferimenti metodologici e la storia delle implementazioni restano nei documenti collegati all'inizio. È stato aggiornato anche il registro delle verifiche in `PROJECT_STATUS.md`, come richiesto dalle istruzioni del repository. Nessun codice applicativo è stato modificato da questa analisi.
