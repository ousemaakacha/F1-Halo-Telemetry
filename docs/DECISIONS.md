# Decisioni RIE — 6 dicembre 2026

## RIE v7.1 — identità e compatibilità conservative

Il layout SDK 9 viene ammesso dopo verifica C indipendente; le versioni future
restano rifiutate. I rifiuti riportano condizioni effettive del contratto, senza
inventare magic o vincoli HAVE. Nessuna modifica alle soglie di fusione.

Il reset dei contatori è classificato FLBK soltanto con target osservato fresco
e clock compatibile; gli altri reset restano esplicitamente non classificati.
Il recorder seleziona per Capture ID/percorso e attende il suo salvataggio.
Metadati build esterni ad `analysis` consentono identità runtime e confronto
deterministico completo. Nessun hash dell'EXE per frame, nessuna dipendenza nuova.
Evidenze e limiti: [report v7.1](RIE_V7_1_HOTFIX_REPORT.md).

1. Un modulo nel crate esistente: il repository non giustifica un workspace o una nuova applicazione grafica.
2. Un worker separato con coda da 64 elementi e `try_send`: nessuna attesa sul disco o sui calcoli nel receiver; le perdite sono osservabili e invalidano il giro.
3. Nessun LLM, provider cloud, TTS o microfono in questo ciclo: prima dati, matematica e test riproducibili.
4. Conservare il cronometro UDP con numero giro e stato box nello stesso gruppo. La fusione Swofty può sostituire i campi HUD, ma non deve accoppiare un frame Live con un cronometro EA.
5. Interpolazione lineare per distanza, senza estrapolazione; differenze descrittive anziché diagnosi causali.
6. Mediana/MAD e deviazione standard campionaria, senza un consistency score arbitrario o probabilità di affidabilità.
7. Geometria mediante mediana di più traiettorie e curvatura a tre punti; nessuna pretesa di mappa ufficiale. Soglie configurabili e sperimentali.
8. Formato a record binari con osservazioni JSON e datagrammi binari, dimensioni limitate e checksum. Nessuna nuova dipendenza. Compressione e SQLite attendono misure di catture reali.
9. Abilitare `serde_json/float_roundtrip`: il test live/replay ha evidenziato differenze di arrotondamento con il parser predefinito.
10. Registrazione e report con `create_new`, niente sovrascrittura o cancellazione automatica. Catture escluse da Git.
11. Limiti di memoria dichiarati: ultimi 32 giri per contesto e otto contesti; i conteggi omessi impediscono di presentare questa finestra come uno storico illimitato.
12. La prova UDP ha esposto la scansione/decompressione ERS sincrona nel receiver. Un solo job dedicato carica il catalogo; un risultato di un'epoca/sessione/riavvio precedente viene scartato. Il receiver non attende il job.
13. I test grafici Win32 vengono verificati anche in seriale dopo un fallimento intermittente di GDI. Non si indeboliscono le asserzioni per nascondere il risultato.

## Decisioni v7 — 10 dicembre 2026

14. Unicità Mixed limitata ai partecipanti EA attivi; nomi attivi duplicati restano
    ambigui. Nessuna equivalenza fra slot, UID o frame di provider diversi.
15. Il reset esplicito riusa il receiver e apre una nuova epoca; il silenzio EA
    continua a non autorizzare il cambio di dominio. Il recorder deve essere fermo.
16. Confine Swofty pendente con un solo anchor, 250 ms e 25 m già configurati.
    Nei sei confini C2/C3 esaminati il ritardo osservato varia da 0 a 74,642 ms.
    La finestra non viene allargata per aumentare i giri ammessi. Invalidità,
    box, perdite e incompatibilità restano osservate.
17. Preparazione negativa esclusa prima della prima partenza cronometrata.
    L'avvio realmente parziale conserva l'esclusione, anche se il gioco comunica
    successivamente un tempo ufficiale.
18. Il rollback supportato riusa la riacquisizione metadati entro 5 s; non riempie
    i frame originali. Modifiche note a setup/assistenze restano incompatibili.
19. History, interruzioni e capacità ricevono metriche additive con scope esplicito.
    La semantica dei contatori v6 resta disponibile; nessun azzeramento cosmetico.
20. Empty/RawOnly/AnalyticalFrames sono distinti dall'integrità dei file e dalla
    validità dei giri. La Release v7 resta separata e non sostituisce v6/installati.
21. B normalizzato non può validare la nuova fusione upstream; servono fixture
    native controllate e nuove sessioni reali. Nessun logger indiscriminato Live
    aggiunto: l'evidenza corrente è un solo snapshot di fusione con contatori.
22. Fase 2 chiusa: validazione reale della fondazione e nuova autorizzazione
    esplicita sono condizioni necessarie, non conseguenze dei test locali.
