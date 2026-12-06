# Decisioni RIE — 6 dicembre 2026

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
