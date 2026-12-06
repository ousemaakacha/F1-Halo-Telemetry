# Requisiti dei dati RIE

Ogni osservazione conserva tempo monotono della cattura in microsecondi, identità e contesto. Ogni canale conserva sorgente, frame e anzianità. I nomi includono le unità: metri, secondi, millisecondi, m/s; pedali normalizzati 0–1. Gli input vengono convertiti dalle unità della sorgente senza attribuire loro una precisione aggiuntiva.

Per un giro confrontabile servono: circuito e lunghezza, cronometro e validità del giro, distanza monotona, inizio e fine osservati, stato di guida e assenza di interruzioni. Input e posizione sono canali facoltativi: la loro assenza non si sostituisce con zeri. Per ricostruire la traiettoria servono più giri validi con coordinate coerenti.

UID, sorgente, generazione, timeline, formato, vettura e identità del tracciato impediscono contaminazioni. Team e mescola sono conservati quando disponibili. Setup, assistenze, carburante in kg, usura per campione e condizioni complete non sono ancora nel contratto normalizzato iniziale: non si dichiara equivalenza fisica fra giri.

I dati raw permettono di recuperare altri campi in un successivo decoder, senza inventarli. Il file è locale e non viene inviato a servizi esterni. Il formato e lo schema sono versionati. Dati non finiti, indici fuori intervallo, lunghezze eccessive e versioni sconosciute vengono respinti all'importazione.

L'identità della vettura è specifica della sorgente: indice EA per UDP/misto,
vehicle ID Live per Swofty-only. Lo slot compatto 0 usato dagli HUD Swofty non
viene presentato come un participant index EA o come il vero vehicle ID.
