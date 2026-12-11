# Modifiche RIE

## RIE v7.3 — 11 dicembre 2026

- BUG-014: Stop e hotkey disponibili in Automatic/Manual, indipendenti da UDP;
  sospensione Automatic sulla sessione corrente dopo Stop esplicito.
- Lifecycle autorevole, comandi correlati alla cattura e journal bounded;
  blocco delle operazioni premature durante drain/finalizzazione/verifica.
- Storage Management nativo con inventario asincrono, budget globale, riserva
  disco, protezioni persistenti e cleanup manuale con anteprima/rivalidazione.
- Sostituzione manifest compatibile con snapshot lettori aperti; nessun cambio
  ai criteri analitici, parser, fusione, addon o frame schema 2.
- Release e launcher isolati. Risultati completi nel
  [report](RIE_V7_3_RECORDER_STORAGE_REPORT.md); nuova validazione reale pendente,
  Fase 2 chiusa, nessuna cancellazione reale o commit/push.

## RIE v7.2 — 10 dicembre 2026

- SDK 10 legacy compatibile verificato contro SDK 7/9 e mapping reali read-only;
  accettazione massima10, futura11 rifiutata, addon installato invariato.
- Backoff ABI10 s distinto dai retry temporanei1 s; prossimo retry in diagnostica.
- Fixture C SDK 10 e test negativi/recovery;393 test e41 regressioni PASS.
- Nuova Release/launcher isolati,7 scenari sorgente sintetici e3 catture reali
  con analysis live/replay identiche. Mixed reale resta non verificato.
- [Report e preflight](RIE_V7_2_SDK_COMPATIBILITY_REPORT.md);
  Fase 2 bloccata, nessun commit/push/installazione.

## RIE v7.1 — 10 dicembre 2026

- BUG-013/IMP-013: compatibilità del layout Live SDK 9 verificato, rifiuti
  dettagliati, contatori/età e recupero controllato; preflight nel pannello esistente.
- BUG-011: target FLBK conservato quando il gioco azzera anche i contatori;
  evidenza dei reset non classificati e regressioni positive/negative.
- BUG-012: export associato al Capture ID corrente, attesa della finalizzazione,
  stato Saved dopo verifica e protezione dai fallimenti di avvio/salvataggio.
- IMP-011/012: versione visibile derivata dal motore, Build ID e fingerprint
  runtime memorizzata una volta; build recorder/analisi/export distinte.
- Release e launcher isolati, originali v6/v7 preservati. Gate reale ancora
  chiuso; [report](RIE_V7_1_HOTFIX_REPORT.md) e [piano minimo](RIE_V7_1_REAL_WORLD_TEST_PLAN.md).

## 10 dicembre 2026 — RIE v7

- `rie-deterministic-7`: nomi dei soli partecipanti attivi per Mixed, evidenza e
  contatori di fusione, stati sorgente analitica e reset esplicito dell'acquisizione.
- Prima partenza TT separata dalla preparazione negativa; riconciliazione Swofty
  limitata dei gruppi asincroni al traguardo, con evidenza originale e scadenza.
- Riacquisizione metadati dopo rollback supportato, valori/stamp delle modifiche,
  History distinta per update/tentativo/duplicato e interruzioni raggruppate in episodi.
- Matrice a 36 campi o gruppi atomici; disponibilità opzionali, sorgenti e freschezza
  separate. Nessuna parità artificiale fra Live e UDP.
- Recorder con stato di progresso, conteggio frame/raw e classificazione contenuto
  indipendente da `complete`; lettura dei vecchi manifest compatibile.
- Release e launcher v7 isolati. Prove reali nuove e gate Fase 1 ancora richiesti:
  [report](RIE_V7_STABILIZATION_REPORT.md), [gate](RIE_V7_VALIDATION_GATE.json).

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
