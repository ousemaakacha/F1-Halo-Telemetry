# Overlay curve

Quarta finestra indipendente nella stessa app, disponibile con tutti i modelli
Halo. Mostra due righe bianche centrate: **TURN N** e il nome riconosciuto della
curva, come **TURN 8 / Woodcote**. Il fondo predefinito è trasparente. Quando manca
un nome verificato compare soltanto il numero, senza una seconda riga sostitutiva.

L'indicatore compare all'ingresso stimato della curva, si aggiorna nelle sequenze
ravvicinate e mantiene la curva corrente fino all'ingresso della successiva quando
il raccordo fra uscita e ingresso è lungo al massimo **300 m**. Non lampeggia nei
brevi tratti fra curve consecutive. Sui rettilinei più lunghi si svuota all'uscita
della curva precedente. La stessa regola vale passando sul traguardo: la fine del
giro non interrompe una sequenza di curve vicine.

Nella pagina **Corners**, **Show corner names** applica e salva subito la visibilità.
Il menu rapido ha **Show / hide corner names**. Posizione, scala e Background %
si regolano con **Apply and save**, oppure trascinando e usando la rotella in Edit
Mode. Le preferenze sono nel campo `turns` del file impostazioni e si aggiungono
automaticamente alle configurazioni precedenti, conservando gli altri HUD.
Il toggle generale e il comando del controller includono anche questa finestra.

La lettura funziona in gara, prove, qualifiche e Time Trial, anche quando
il totale giri o il riferimento cronometro non sono disponibili. In Demo la
distanza simulata percorre Monza in 90 secondi e l'indicatore scompare sui rettilinei lunghi.
Edit Mode mostra un esempio **TURN 8 / Woodcote** con **EDIT PREVIEW** quando non
c'è una curva attiva, così la finestra resta posizionabile. Non richiede configurazione,
rete durante il gioco o nuove dipendenze.

![Rendering nativo TURN 8 / Woodcote su fondo dimostrativo](../artifacts/corner-overlay-preview.png)

[PNG con trasparenza](../artifacts/corner-overlay-woodcote.png).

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
consecutive. Per l'indicatore numerico diagnostico `current_turn`, si ricava un ingresso a 60 m prima
del riferimento; per curve ravvicinate l'anticipo è limitato a metà della
distanza dal riferimento precedente. I marcatori con lettera, come 1A e 12A
in Ungheria, non incrementano la numerazione. Le distanze sono arrotondate al
metro e rapportate alla lunghezza giro ricevuta dal gioco.

L'overlay usa invece intervalli di ingresso e uscita separati (`CORNER_SPANS`),
calcolati sulla stessa geometria. Si ricampiona il percorso ogni 2 m, si misura
la variazione di direzione su corde di 15 m e si applica una media su 11 campioni.
Per ciascun riferimento numerato si cerca il massimo di curvatura entro 45 m;
la soglia è il maggiore fra 0,0007 rad/m e il 16% del massimo locale.
Un tratto sotto soglia per 20 m conclude la curva, con margine di 10 m. Le mezze
distanze fra riferimenti adiacenti limitano le zone; intervalli separati da meno
di 25 m condividono il punto di cambio per evitare lampeggi fra curve ravvicinate.
Ogni intervallo include il proprio riferimento; la logica è verificata su tutte
le **401 curve** dei 24 circuiti. `current_corner` restituisce numero e nome anche
nei raccordi fino a 300 m, mantenendo la curva precedente e cambiando numero
esattamente all'ingresso della successiva. La distanza del raccordo è rapportata
alla lunghezza giro trasmessa dal gioco. Raccordi più lunghi non mostrano un dato;
il tratto che attraversa il traguardo viene misurato come un unico raccordo.

Si tratta di una **stima**, non di ingressi e uscite calibrati nel gioco.
Differenze tra le geometrie possono anticipare o ritardare il cambio numero.
Una lunghezza incompatibile con il riferimento di oltre il 5% viene rifiutata.
Una calibrazione in guida reale resta necessaria per una precisione maggiore.

Session deve essere recente entro 2 secondi; distanza, stato vettura e
telemetria entro 500 ms. Box, pausa, spettatore, garage, dati mancanti o
non finiti svuotano l'overlay. Distanze negative prima del primo passaggio
sul traguardo sono riportate alla parte finale del circuito. Cambio circuito,
sessione, sorgente e flashback invalidano la posizione precedente.
La scadenza della distanza segnala un nuovo frame anche se gli altri pacchetti
restano recenti. Il renderer cancella la superficie a ogni frame: nessuna scritta
residua sui rettilinei lunghi o alla perdita del segnale.

## Nomi

La tabella include **172 curve con nome**; le altre mostrano soltanto **TURN N**.
Un nome può riferirsi a più curve della stessa variante, per esempio Ascari o
Piscine. Si mantengono denominazioni riconosciute, comprese alcune tradizionali;
non si generano nomi da coordinate, sponsor presunti o numeri. I nomi sono
incorporati nell'app e non richiedono una richiesta web durante la guida.

Fonti consultate il 5 dicembre 2026:

- [Formula 1: Silverstone](https://www.formula1.com/en/latest/article/whats-in-a-name-the-history-behind-silverstones-iconic-corners.4Q3miKVCXBkz5rKtyYnL5z),
  [Monaco](https://www.formula1.com/en/latest/article/explained-how-every-monaco-corner-got-its-name.5ClYqWmfpeUpsRJA6mDNaX.5ClYqWmfpeUpsRJA6mDNaX),
  [Spa](https://www.formula1.com/en/latest/article/explained-how-every-corner-at-the-circuit-de-spa-francorchamps-got-its-name.1o6cyXf5F6q9VFFcgMqTqs.1o6cyXf5F6q9VFFcgMqTqs),
  [Monza](https://www.formula1.com/en/latest/article/explained-how-every-corner-at-monza-got-its-name.53lIthEwI2Ko9BC8YRnuZK),
  [Bahrain](https://www.formula1.com/en/latest/article/need-to-know-the-most-important-facts-stats-and-trivia-ahead-of-the-2025-bahrain-grand-prix.2UBRH78pLhBrYbZoChAvHZ)
  e [Montreal](https://www.formula1.com/en/information/canada-circuit-de-gilles-villeneuve-montreal.3ootdKogPeMEGqcNpleNrN).
- [Circuit Zandvoort](https://www.circuitzandvoort.nl/en/corners/),
  [Suzuka](https://www.suzukacircuit.jp/eng/course_s/),
  [Hungaroring](https://hungaroring.hu/site/en/media/news/the-hungarorings-corners-have-officially-been-named),
  [Red Bull Ring](https://www.redbullring.com/en/),
  [Interlagos, guida Mercedes](https://www.mercedesamgf1.com/news/how-the-interlagos-corners-got-their-names).
- [COTA: Big Red](https://circuitoftheamericas.com/blog/2020/12/18/big-red/) e
  [The Andretti](https://circuitoftheamericas.com/blog/2024/2/16/what-your-favorite-cota-turn-says-about-you/),
  [Mexico GP: Nigel Mansell](https://www.mexicogp.mx/noticia/algunas-historias-de-las-curvas-del-autodromo-hermanos-rodriguez/?IDM=LANG_EN),
  [Abu Dhabi: Marsa](https://www.etihad.com/en-us/abu-dhabi/formula-1).
- [Melbourne, Speedsport](https://www.speedsport-magazine.com/circuits/australia/melbourne-albert-park),
  [Catalunya](https://circuitomotor.com/espana/circuito-de-barcelona-catalunya/),
  [Singapore](https://en.wikipedia.org/wiki/Marina_Bay_Street_Circuit),
  [Imola](https://en.wikipedia.org/wiki/Imola_Circuit).

La numerazione segue i layout F1 a 14 curve di Melbourne e Catalunya, a 19 curve
di Singapore e Imola e a 16 curve di Abu Dhabi. Denominazioni incompatibili o dubbie
sono omesse; non si applicano automaticamente nomi di layout precedenti.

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

**Madrid (42)**, le varianti inverse **Silverstone (39), Austria (40),
Zandvoort (41)** e i circuiti personalizzati Swofty non mostrano l'overlay,
finché non sono disponibili riferimenti per quei layout. Lo stesso vale per
ID sconosciuti o futuri. La copertura richiesta comprende i 24 tracciati standard.
