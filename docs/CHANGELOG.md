# Modifiche RIE

## 6 dicembre 2026 — prove libere con Swofty

- Conservata la frazione di metro oltre la lunghezza nominale EA intera:
  4323,068359375 m contro 4323 m non arrestano più il recorder. Restano invalidi
  valori oltre il margine di risoluzione, non finiti o fuori dai limiti assoluti.
- Le pubblicazioni Mixed/UDP nello stesso contesto EA non spezzano più il giro
  al traguardo. Provenienza originale e verifiche di allineamento restano attive;
  Swofty-only, formato assente e cambi di identità restano separati.
- Versione algoritmo `rie-deterministic-3`; tre nuove regressioni per errore
  recorder, continuità del giro e separazione dei cambi reali.

## 6 dicembre 2026 — audit, evidenze e validazione

- Corrette parità live/replay per contesto assente, posizione temporale delle
  perdite e catture erroneamente complete dopo errore di frame normalizzato.
- Apertura/header/flush del recorder sul worker; test mapping isolati dalla
  sorgente reale. Crossing esclude clock di ricezione arretrato.
- Evidenze per motivo/giro, versione algoritmo, copertura e timing diagnostici;
  allineamento 50 ms configurabile senza cambiare il default.
- Annotazioni indipendenti, timeline, valutazione, profili offline, confronto e
  batch JSON/CSV con split protetti; nessun coaching/accuracy inventato.
- Buffer geometrici riutilizzati: 1.053 → 50 allocazioni nel caso sintetico,
  risultato identico. Nessun miglioramento CPU/FPS dichiarato.
- 254 test passati, fmt/check/Clippy/Release e quattro benchmark passati;
  due catture reali rianalizzate, metriche reali assenti senza etichette.
- Report, maturità, limiti e 16 prove personali in RIE_AUDIT.md,
  RIE_VALIDATION.md, DATASET_GUIDE.md e PROJECT_STATUS.md.

## 6 dicembre 2026 — correzione dei giri validi scartati

- Corretto un errore di quantizzazione temporale: pubblicare più volte lo stesso
  campione UDP poteva far oscillare il timestamp ricostruito di 1 µs e scartare
  tutto il giro come `sample_gap`. Gli offset vengono ora quantizzati rispetto
  allo stesso clock; nessuna soglia di qualità è stata allentata.
- Aggiunto un test con pacchetti separati e frazioni di microsecondo: prima della
  correzione scartava quattro giri su quattro, dopo li ammette tutti.
- Accettate distanze quantizzate ripetute con cronometro crescente, conservando
  il primo tempo alla distanza. Gestiti gli aggiornamenti asincroni al traguardo
  e la partenza lanciata con cronometro zero.
- Una pausa con metadati temporaneamente assenti conserva i giri conclusi;
  assenze durante la guida e cambi noti mantengono le verifiche di compatibilità.
- Session History accetta i numeri best lap inutilizzati `199` osservati nel TT
  reale; restano i controlli su conteggi, vettura, dimensioni e flag riservati.
- Replay della cattura reale: recuperati due giri validi, 1:17.134 e 1:16.861.
  Suite finale: 238 test passati. L'helper GDI usa bitmap grandi quanto i controlli.
- La diagnostica mostra il motivo dell'ultimo giro scartato e l'ultimo errore UDP.
- Aggiunto `Avvia-registrazione.cmd`, con nomi univoci, report e protezione contro
  un'istanza già aperta. L'EXE aperto senza opzioni non registra su disco.

## 6 dicembre 2026 — primo nucleo deterministico

- Contratto normalizzato con sorgente, sessione, timeline, età e frame per canale.
- Worker limitato e separato da ricezione e rendering; diagnostica delle perdite.
- Recorder esplicito, raw UDP e osservazioni, formato versionato, limite di spazio e recupero della coda troncata.
- Replay offline, clock registrato, velocità configurabile e API per step/seek.
- Giri ammessi/scartati, confronto spaziale, delta per microsettore, tracce input e separazione delle traiettorie.
- Statistiche robuste e traiettoria multi-giro sperimentale con curvatura e curve provvisorie.
- CLI `race-intelligence`, opzioni dell'app, diagnostica e inclusione nel pacchetto.
- Scansione dei file ERS in background, dopo un test di acquisizione UDP che evidenziava blocchi all'avvio.
- Specifiche, roadmap, guida dataset, decisioni e verifiche persistenti.

La working tree conteneva già modifiche multi-sorgente Swofty: queste non sono
attribuite al ciclo RIE. Nessuna funzionalità AI, vocale, di strategia o coaching
causale viene dichiarata completa con questo incremento.
