# Matrice delle capacità RIE

## Limite confermato v7.1 — 10 dicembre 2026

Compatibilità Live estesa al layout pubblico verificato SDK 9, senza aggiungere
capacità fisiche al bridge. Key stabile pista, clock confrontabile EA, History
completa e target FLBK Swofty non diventano disponibili per effetto della nuova
versione ammessa. HAVE e provenienza restano necessari. Una connessione
validata non certifica fusione, giro completo o coaching. Le nuove catture v7
con Live Invalid non provano Mixed reale; il preflight e due giri mirati restano
necessari sulla nuova Release. [Gate v7.1](RIE_V7_1_VALIDATION_GATE.json).

## Contratto v7 — 10 dicembre 2026

Ogni `SessionReport.field_capabilities` espone 36 righe: supporto dei due adapter,
dichiarazione disponibile o sconosciuta, osservazione effettiva, disponibilità
attuale, età, ultimo stamp sorgente/frame/timeline, conteggi per sorgente e
allineamenti diretti dove richiesti. Gli ordini dei cinque contatori coincidono
con `quality.source_observation_order`. Sono osservazioni, incluse copie cached;
per associazioni tardive usare anche `quality` e i campioni conservati nel giro.
Lo stamp del gruppo non viene fabbricato per campi di contesto privi di stamp
indipendente. Un valore zero osservato resta disponibile; `None` resta assente.

Nel percorso **Live v1 attuale**, input, sterzo, posizione, velocità world,
progressione/tempi giro, compound, età/usura gomme, ERS, pausa/visibilità e
contesto di sessione dipendono dalle relative maschere. Un gruppo Resources
presente non dimostra fuel, capacità fuel o TC/ABS: il bridge corrente non li
normalizza. Lo stesso vale per weather e temperature ambiente/pista. Restano
assenti clock di sessione confrontabile, key pista stabile, History completa,
target FLBK, setup, dinamica ruote, temperature/pressioni gomme e orientamento.
Il supporto della tabella riguarda questo adapter, non tutte le possibilità
future dell'SDK. Dichiarazioni mancanti nei frame storici restano unknown.

Mixed non rende intercambiabili i frame: il cronometro EA usa input EA con
provenienza e allineamento verificati. La presenza HUD Live non certifica un
contributo Live all'analisi. Un completamento Swofty coerente può essere
Provisional, ma identità e conferma mancanti non diventano disponibili.
Evidenze e maschere: [fonti](SOURCES.md), [report v7](RIE_V7_STABILIZATION_REPORT.md).

## Stato v6 — 9 dicembre 2026

| Prerequisito | UDP / Mixed nel dominio EA | Swofty-only nel bridge v1 |
|---|---|---|
| Cronometro giro e invalidità | Lap Data | LAP_TIMES/PROGRESS/pit, soltanto se dichiarati |
| Clock confrontabile di sessione | Header EA osservato | Non esposto; countdown e lap timer non equivalgono |
| Identità pista stabile | ID EA / Track 200, se ricevuti | Nome/lunghezza non bastano; key assente |
| History / target FLBK | Pacchetti documentati, se osservati | Non esportati dal percorso usato |
| Ripresa pausa verificata | Continuità clock/progressione/spazio e metadati | Prerequisito temporale mancante; resta esclusa |
| Restrizioni dati privati | Session + Participants freschi per 24 slot | Non inferite da valori predefiniti |

Il cambio HUD a Swofty non cambia da solo il dominio analitico EA già acquisito.
Al mero silenzio EA non segue un'unione con UID Live: il fallback analitico
richiede un confine osservato o reset. `source_readiness` registra disponibilità,
non certificazione. Stato reale di modalità e prove ancora necessarie:
[RIE_STABILIZATION_REPORT](RIE_STABILIZATION_REPORT.md).

## Stato v2 — 7 dicembre 2026

`rie-deterministic-4`: disponibilità effettiva, non accuratezza validata.
Maschere Live, provenienza e scadenze restano obbligatorie. I campi opzionali
interni a un gruppo non vengono completati con zeri.
Gruppi mescola/risorse privi di campi disponibili restano assenti. Il canale
condizioni Swofty richiede le maschere fresche HUD/WATCHED per pausa/spettatore.

| Dato / unità | UDP 2025 | UDP 2026 | Swofty Live nel reader | Frame / uso futuro |
|---|---|---|---|---|
| Steering / −1..1 | Telemetry | Telemetry | STEER | `extra.steering`; frenata/controllo direzionale |
| Throttle, brake / 0..1 | Telemetry | Telemetry | PEDALS | `inputs`; primo confronto frenata |
| Gear, RPM | Telemetry | Telemetry | GEAR/RPM | `inputs`; cambiata successiva |
| Velocità / m/s | km/h interi convertiti | km/h interi convertiti | Float SPEED preservato | `inputs.speed_mps`; onset e risoluzione |
| Distanza / m, numero giro | Lap Data | Lap Data | PROGRESS | `lap`; abbinamento per distanza |
| Cronometro / ms, invalidità | Lap Data | Lap Data | `car_detail` LAP_TIMES, PROGRESS e stato pit disponibile | `lap`; maschera assente disabilita il canale |
| History completa | 100 record, escluso parziale | Stesso layout | Non esportata dal bridge | `extra.history`; conferme e invalidazioni tardive |
| Coordinate XYZ / m | Motion | Motion | WORLD | `position_m`; traiettoria percorsa |
| Velocità mondo XYZ / m/s | Motion | Motion | WORLD | `extra.dynamics`; successiva analisi fisica |
| G laterale/verticale/longitudinale | Float Motion, assi espliciti | Int16 nativi; scala non assunta | G lat/long pubblici, non normalizzati come vettore completo | `dynamics.acceleration_g` solo con unità provate |
| Yaw/pitch/roll / rad | Motion | Motion | Orientamento non disponibile | `extra.dynamics`; WORLD non inventa assi radar |
| Velocità angolare XYZ / rad/s | MotionEx | MotionEx | Non normalizzata | `extra.wheels`; futuro controllo sovrasterzo |
| Velocità ruote | MotionEx, unità non specificata nelle strutture consultate | Stesso campo | Non normalizzata | `speed_native`; uso fisico escluso finché l'unità non è verificata |
| Slip ratio, slip angle / rad | MotionEx | MotionEx | Non normalizzati | `extra.wheels`; futuri wheelspin/bloccaggio, detector assenti |
| Temperature gomme / °C e pressioni / PSI | Telemetry | Telemetry, offset pressione differente | Non inventate dai default HUD | `extra.tyres`; contesto termico |
| Usura gomme / % | Damage | Damage | TYRE_WEAR validato | `extra.tyre_wear_pct`; assente nel misto se la provenienza del gruppo non è certa |
| Mescola effettiva/visuale, età / giri | Status | Status | TYRE/TYRE_AGE | `extra.tyre_state`; gruppo distinto dalle temperature |
| Fuel massa/capacità / kg | Status | Status | Non presente nell'interfaccia usata | `extra.resources`; condizioni/futura strategia |
| ERS energia / J | Status | Status | ERS_STORE/ERS_LAP | `extra.resources`; watt distinti dai joule |
| Setup | ID 5, 50 B/vettura | Stesso stride | Non normalizzato | `extra.setup`; compatibilità osservata |
| TC / 0..2, ABS / bool | Status | Status | Non normalizzati | `extra.resources`; altre assistenze da annotare |
| Meteo / codice, pista/aria / °C | Session | Session | Non normalizzati | `extra.conditions`; riferimenti per condizioni |
| Stato guida, pausa, spettatore | Session/Lap/Status | Idem | Lifecycle/HUD e maschere | `driving`, `conditions`; esclusioni |
| Circuito moddato stabile | Track 200, se presente | Track 200, se presente | Il solo nome non è una key | `Context.mod_track`; gating riferimenti |
| Traffico per coach | Motion/Lap disponibili agli HUD | Idem | WORLD senza assi non ricostruisce il radar | Contratto RIE ancora insufficiente; annotazione/esclusione offline |
| Mezzeria ufficiale, apex di guida, aderenza, causa errore | Non misurati direttamente | Non misurati direttamente | Non garantiti | Nessuna diagnosi inventata |

Nel misto l'HUD può preferire Live; l'adapter RIE seleziona la copia UDP dei
pedali per il cronometro EA. Le priorità hanno scopi distinti. I frame Live
non sono equivalenti a quelli EA. Il buffer limitato associa solo sorgente,
frame, identità e ricezione coerenti, senza allargare le tolleranze.

Swofty-only normalizza ora cronometro/invalidità e WORLD nelle build che li
dichiarano disponibili. Senza identità pista stabile, metadati e continuità
sufficienti le funzioni dipendenti restano escluse. L'EA App può non esportare
LAP_TIMES; non usare FORCE.

Fonti ricontrollate: [EA 2025](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/5/F1%2025%20Telemetry%20Output%20Structures.txt),
[EA 2026](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/8/2026%20Season%20Pack%20Telemetry%20Output%20Structures%20%281%29.txt),
[API Live pubblica](https://launcher.swofty.net/reference/std/live.html).
Le ABI nuove lette hanno assert C contro l'SDK locale. Nessun accesso al processo
di gioco aggiunto. Prerequisiti algoritmici: [DRIVING_COACH_V1](DRIVING_COACH_V1.md).

## Matrice iniziale v1, conservata come riferimento storico

Stato iniziale verificato il 6 dicembre 2026. La matrice completa delle sorgenti è in [SWOFTY.md](SWOFTY.md).

| Dato | UDP 2025 | UDP 2026 | Swofty Live nel modello attuale | Uso iniziale |
|---|---|---|---|---|
| Velocità, pedali, marcia, RPM | Disponibili | Disponibili | Condizionati alle maschere | Tracce spaziali |
| Cronometro e invalidità giro | Disponibili | Disponibili | Non normalizzati dal bridge attuale | Ammissione dei giri |
| Distanza e giro | Disponibili | Disponibili | Condizionati alle maschere | Allineamento |
| Coordinate reali | Motion | Motion | Solo se effettivamente disponibili | Traiettoria percorsa |
| Sessione, pausa, spettatore | Disponibili | Disponibili | Condizionati ai gruppi verificati | Esclusioni |
| Circuito moddato stabile | Packet 200, se presente | Packet 200, se presente | Nome non equivale a identità stabile | Separazione contesti |
| ERS, fuel, gomme, danni | Modello HUD esistente | Modello HUD esistente | Copertura parziale | Conservati anche nei raw UDP |
| Sterzo, accelerazioni, setup, meteo completo | Nel protocollo, non tutti nel modello | Nel protocollo, non tutti nel modello | Copertura da verificare | Ampliamento successivo |
| Centro pista, aderenza, causa fisica degli errori | Non misurati direttamente | Non misurati direttamente | Non garantiti | Nessuna diagnosi inventata |

Il percorso Swofty senza cronometro/invalidità viene acquisito ma non produce riferimenti affidabili. La fusione non rende uguali i frame delle due sorgenti: i canali mantengono provenienza e controlli di allineamento.
