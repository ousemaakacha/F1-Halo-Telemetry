# Driving Coach V1 — prerequisiti e protocollo

Stato del 7 dicembre 2026: specifica del primo osservatore deterministico offline;
algoritmo di coaching e consigli live **non abilitati**. La fondazione è descritta
in [RIE_FOUNDATION_HARDENING_REPORT.md](RIE_FOUNDATION_HARDENING_REPORT.md).
Questo documento non attribuisce accuratezza a un detector ancora assente.

## Domanda iniziale

Confrontare **dove inizia la frenata** con un giro di riferimento compatibile.
Le sole classi iniziali sono `anticipata_rispetto_al_riferimento`,
`ritardata_rispetto_al_riferimento`, `coerente_con_il_riferimento` e
`dati_insufficienti`. Anticipata e ritardata descrivono una differenza osservata:
non dimostrano un errore, la sua causa o la soluzione ottimale.

## Contratto minimo

Servono distanza e cronometro del giro, numero/identità, invalidità, frenata
normalizzata 0–1, velocità m/s, stato di guida e campioni con sorgente/frame,
clock di ricezione e anzianità. Entrambi i giri devono avere traguardo osservato,
tempo finale supportato e conferma History associata senza ambiguità. Un giro
provisional non è un riferimento per promuovere coaching live.

Il confronto resta nella stessa sessione, timeline, circuito/key, vettura,
formato e modalità. Servono condizioni indipendentemente documentate:
mescola effettiva/età, fuel, setup, assistenze, meteo e temperatura pista.
Le assenze non dimostrano equivalenza. Per i primi esperimenti usare TT asciutto,
stesso setup e assistenze; annotare gli elementi non esportati. Un riferimento
TT non valuta automaticamente una gara. Sterzo, Motion e marcia aiutano
l'interpretazione, ma non sono un sostituto della frenata misurata.

Copertura di ingresso proposta, **ingegneristica e non calibrata**:

- almeno 98% dei campioni Lap Data unici durante la guida associati a input;
- tutti i campioni nella finestra di inizio frenata disponibili, con lacune
  temporali non superiori a 50 ms; finestra e lacune riportate nell'osservazione;
- medesimo dominio sorgente/frame e associazione entro i limiti già verificati;
  nessuna promozione di Live a EA tramite vicinanza del numero frame;
- nessuna interruzione, perdita di coda, clock invertito, box, invalidità,
  cautela o cambiamento noto delle condizioni nel giro utile.

La soglia 98% non rende accettabile un buco proprio nella frenata. I parametri
vanno congelati prima di valutare nuove sessioni e conservati in un profilo
versionato. Non aumentarli per ottenere una percentuale desiderata.

## Identificazione dell'inizio

1. Consumare campioni sorgente unici ordinati nel loro dominio temporale.
   Ripubblicazioni dello Snapshot non valgono come nuovi voti del filtro.
2. Proposta iniziale: stato rilasciato sotto 0,02 per almeno 200 ms; candidato
   al superamento di 0,05; conferma con almeno tre campioni unici sopra soglia
   e persistenza di almeno 50 ms. Sono soglie sperimentali, da valutare.
3. Conservare il primo intervallo misurato che contiene l'attraversamento;
   registrare i valori grezzi, i tempi e le distanze dei due estremi. Un eventuale
   filtro mediano su tre campioni non può spostare silenziosamente l'onset:
   ritardo e intervallo di incertezza restano espliciti.
4. Interpolazione lineare solo fra estremi disponibili, coerenti e adiacenti;
   conservare anche l'intervallo spaziale originale. Non estrapolare attraverso
   buchi, cambi sorgente o giro. La velocità moltiplicata per un gap fornisce
   soltanto un limite di risoluzione, non una misura del punto di frenata.
5. Accoppiare eventi nella stessa zona di frenata definita e revisionata.
   Usare inizialmente una sola zona annotata manualmente, Monza T1. Un segmento
   geometrico RIE mantiene ID provvisorio e `apex_kind=geometric_curvature_peak`.
   La tabella curve HUD non certifica l'associazione o la numerazione.

Frenate multiple nella stessa zona, brake dragging, ripartenze del filtro,
controsterzo/evitamento o abbinamento non univoco producono dati insufficienti.
La prima versione non diagnostica trail braking, bloccaggi, sottosterzo o grip.

## Differenze e affidabilità

`delta_s = onset_giro_m - onset_riferimento_m`, con coordinate circolari nella
stessa zona: negativo anticipato, positivo ritardato. Riportare separatamente
la differenza fra i tempi relativi dei due onset e il delta dei giri alla stessa
distanza di riferimento. Sono quantità differenti; non attribuire loro una
perdita causale di tempo.

Proposta di banda spaziale iniziale: ±5 m **più** l'incertezza combinata degli
intervalli osservati. Coerenza soltanto quando il confronto è risolvibile;
intervalli troppo larghi o sovrapposti alla soglia non diventano una diagnosi
certa. Mostrare evidenza sufficiente/insufficiente e motivi, senza percentuali
di confidenza non calibrate.

Per il primo dataset TT il traffico va confermato assente nelle note/video.
In FP/gara servono annotazioni indipendenti di traffico e manovre di evitamento;
il Frame corrente non ha ancora un contratto di traffico sufficiente a escludere
automaticamente questi casi. Flag ignoti o traffico non verificabile escludono
il coaching. Un radar visibile non dimostra pista libera per l'intera frenata.

## Dataset minimo e accettazione

Prima completare H01/H02 del [DATASET_GUIDE](DATASET_GUIDE.md). Per il coach
aggiungere due sessioni TT distinte a Monza, stesso setup/assistenze/asciutto:
una di calibrazione e una di valutazione, ciascuna con due giri puliti, una
frenata deliberatamente anticipata e una moderatamente ritardata in T1, più
passaggio finale di conferma. Non simulare manovre pericolose; restare offline.

Annotare intenzione, onset osservabile e incertezza **prima** di leggere il
risultato. Intenzione e classe misurata restano separate: tentare una frenata
anticipata non certifica il punto effettivo. Usare video/marker indipendenti e
un secondo revisore quando disponibile. Non copiare onset o riferimenti
dall'algoritmo nelle etichette; non dividere giri della stessa sessione fra split.

Accettazione tecnica del primo shadow mode:

- risposte note sintetiche per anticipo/ritardo/coerenza, rumore, buchi,
  traguardo, duplicati e ambiguità; stesso risultato live/replay;
- esclusione di ogni caso con identità, condizioni, riferimento o traffico
  insufficienti, con motivi e intervalli esportati in JSON/CSV;
- associazione alle opportunità annotate e confronto delle differenze con
  l'incertezza indipendente; pubblicare numeratori, denominatori e assenze;
- valutazione su sessione separata, confronto revisioni sugli stessi dati;
  nessuna metrica del coach finché non esistono etichette applicabili.

Queste poche sessioni verificano i primi difetti e la fattibilità. Non bastano
a certificare un tasso basso di falsi positivi o la generalizzazione. Soglie,
incertezze e criteri di promozione live vanno stabiliti sul dataset indipendente.
Il primo shadow mode dovrà scrivere soltanto osservazioni locali: niente HUD,
audio o consigli al giocatore durante la guida.
