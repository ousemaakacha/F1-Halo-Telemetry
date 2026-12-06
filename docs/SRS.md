# Race Intelligence — specifica software

## Requisiti verificabili

1. Normalizzare gli snapshot esistenti in strutture indipendenti da UDP e Windows.
2. Identificare sorgente, sessione, generazione, timeline, vettura e circuito, inclusa la chiave Swofty quando disponibile.
3. Rappresentare campi assenti con `Option`; validare numeri, intervalli e ordine temporale anche nell'importazione.
4. Usare un canale limitato e invio non bloccante. Contare le perdite e interrompere il giro in corso dopo una perdita.
5. Registrare su un worker, con formato versionato, limite di spazio e apertura esclusiva senza sovrascrittura.
6. Conservare datagrammi originali e osservazioni normalizzate. Recuperare un ultimo record troncato, segnalando la cattura incompleta.
7. Alimentare lo stesso motore con dati live, replay e fixture sintetiche.
8. Confrontare tempi e input per distanza con interpolazione lineare, senza estrapolazione né interpolazione attraverso lacune eccessive.
9. Escludere giri parziali, invalidi, box, cautela, interruzioni e contesti cambiati. Non mescolare sorgenti o sessioni.
10. Esporre conteggi, mediane, MAD e deviazione standard campionaria senza trasformarli in probabilità di errore.
11. Distinguere traiettoria percorsa ricostruita e mezzeria ufficiale. Le curve automatiche hanno identificativi provvisori.
12. Lasciare gli overlay e la modalità Demo esistenti utilizzabili.

I parametri di qualità sono limiti ingegneristici configurabili, non soglie scientificamente validate. Le restrizioni multiplayer e le maschere Swofty continuano a valere.
