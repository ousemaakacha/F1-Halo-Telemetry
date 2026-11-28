# Indicatore TURN

Nel modello **f1 tv**, TURN occupa la posizione speculare a LAP, a destra del
quadrante. Mostra **TURN 1**, **TURN 2**, ecc. e mantiene l'ultima curva sui
rettilinei fino all'ingresso della successiva. L'ultima curva resta visibile
anche sul rettilineo del traguardo, fino alla prima curva del nuovo giro.

La lettura funziona in gara, prove, qualifiche e Time Trial, anche quando
il totale giri o il riferimento cronometro non sono disponibili. In Demo la
distanza simulata percorre Monza in 90 secondi. Non richiede configurazione,
rete durante il gioco o nuove dipendenze.

![Anteprima nativa LAP 2 e TURN 2 con dati simulati](../artifacts/f1-tv-lap-current-preview.png)

## Dati e precisione

La [specifica ufficiale EA 2026](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/10/Data%20Output%20from%20F1%2025%202026%20Season%20Pack%20%28Season%208%29.pdf)
fornisce circuito, lunghezza e distanza dal traguardo, ma non un numero curva.
Le tabelle in `src/telemetry/turns.rs` derivano dalla geometria pubblica
[MultiViewer](https://api.multiviewer.app/api/v1/circuits), consultata il
27 novembre 2026. È la stessa API interrogata dal
[client ufficiale FastF1](https://github.com/theOehrly/Fast-F1/blob/master/fastf1/mvapi/api.py).
Gli anni nella tabella indicano la revisione restituita dalla fonte, anche
quando la richiesta specifica il 2026.

Le coordinate MultiViewer e le distanze `corners[].length` usano decimetri.
La lunghezza di riferimento è la somma dei segmenti fra le coordinate x/y
consecutive. Per ciascuna curva numerata si ricava un ingresso a 60 m prima
del riferimento; per curve ravvicinate l'anticipo è limitato a metà della
distanza dal riferimento precedente. I marcatori con lettera, come 1A e 12A
in Ungheria, non incrementano la numerazione. Le distanze sono arrotondate al
metro e rapportate alla lunghezza giro ricevuta dal gioco.

Si tratta di una **stima**, non di ingressi curva calibrati nel gioco.
Differenze tra le geometrie possono anticipare o ritardare il cambio numero.
Una lunghezza incompatibile con il riferimento di oltre il 5% viene rifiutata.
Una calibrazione in guida reale resta necessaria per una precisione maggiore.

Session deve essere recente entro 2 secondi; distanza, stato vettura e
telemetria entro 500 ms. Box, pausa, spettatore, garage, dati mancanti o
non finiti mostrano **TURN --**. Distanze negative prima del primo passaggio
sul traguardo sono riportate alla parte finale del circuito. Cambio circuito,
sessione, sorgente e flashback invalidano la posizione precedente.

## Copertura

| ID EA | Circuito | Curve | Revisione | Fonte MultiViewer |
| ---: | --- | ---: | ---: | --- |
| 0 | Melbourne | 14 | 2022 | [10](https://api.multiviewer.app/api/v1/circuits/10/2026) |
| 2 | Shanghai | 16 | 2019 | [49](https://api.multiviewer.app/api/v1/circuits/49/2026) |
| 3 | Sakhir | 15 | 2022 | [63](https://api.multiviewer.app/api/v1/circuits/63/2026) |
| 4 | Catalunya | 14 | 2023 | [15](https://api.multiviewer.app/api/v1/circuits/15/2026) |
| 5 | Monaco | 19 | 2022 | [22](https://api.multiviewer.app/api/v1/circuits/22/2026) |
| 6 | Montreal | 14 | 2022 | [23](https://api.multiviewer.app/api/v1/circuits/23/2026) |
| 7 | Silverstone | 18 | 2022 | [2](https://api.multiviewer.app/api/v1/circuits/2/2026) |
| 9 | Hungaroring | 14 | 2021 | [4](https://api.multiviewer.app/api/v1/circuits/4/2026) |
| 10 | Spa | 19 | 2021 | [7](https://api.multiviewer.app/api/v1/circuits/7/2026) |
| 11 | Monza | 11 | 2021 | [39](https://api.multiviewer.app/api/v1/circuits/39/2026) |
| 12 | Singapore | 19 | 2023 | [61](https://api.multiviewer.app/api/v1/circuits/61/2026) |
| 13 | Suzuka | 18 | 2025 | [46](https://api.multiviewer.app/api/v1/circuits/46/2026) |
| 14 | Abu Dhabi | 16 | 2021 | [70](https://api.multiviewer.app/api/v1/circuits/70/2026) |
| 15 | Austin | 20 | 2021 | [9](https://api.multiviewer.app/api/v1/circuits/9/2026) |
| 16 | Interlagos | 15 | 2023 | [14](https://api.multiviewer.app/api/v1/circuits/14/2026) |
| 17 | Austria | 10 | 2022 | [19](https://api.multiviewer.app/api/v1/circuits/19/2026) |
| 19 | Messico | 17 | 2021 | [65](https://api.multiviewer.app/api/v1/circuits/65/2026) |
| 20 | Baku | 20 | 2022 | [144](https://api.multiviewer.app/api/v1/circuits/144/2026) |
| 26 | Zandvoort | 14 | 2021 | [55](https://api.multiviewer.app/api/v1/circuits/55/2026) |
| 27 | Imola | 19 | 2022 | [6](https://api.multiviewer.app/api/v1/circuits/6/2026) |
| 29 | Jeddah | 27 | 2022 | [149](https://api.multiviewer.app/api/v1/circuits/149/2026) |
| 30 | Miami | 19 | 2022 | [151](https://api.multiviewer.app/api/v1/circuits/151/2026) |
| 31 | Las Vegas | 17 | 2023 | [152](https://api.multiviewer.app/api/v1/circuits/152/2026) |
| 32 | Losail | 16 | 2023 | [150](https://api.multiviewer.app/api/v1/circuits/150/2026) |

**Madrid (42)** e le varianti inverse **Silverstone (39), Austria (40),
Zandvoort (41)** mostrano **TURN --**, finché non sono disponibili riferimenti
calibrati per quei layout. Lo stesso vale per ID sconosciuti o futuri.
