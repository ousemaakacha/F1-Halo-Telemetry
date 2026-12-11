# RIE v7.3 — protocollo reale minimo

Stato alla consegna: **NOT_TESTED sulla nuova Release**. Le catture reali
precedenti e i replay non certificano la nuova UI/Stop in gioco. Gate Fase 1
chiuso, Fase 2 non autorizzata. Questo protocollo non avvia né controlla il gioco.

## Preparazione

Aprire [Avvia-RIE-v7.3.cmd](../Avvia-RIE-v7.3.cmd), dopo aver chiuso normalmente
un'eventuale precedente istanza. Verificare algoritmo `rie-deterministic-7.3`,
schema 2 e Build ID indicata nel [gate](RIE_V7_3_VALIDATION_GATE.json).
Le release precedenti restano disponibili. Non cambiare addon, porte o provider
per questa prova. Conservare tutti i file delle catture e dei report.

Annotare per ogni caso: Build ID, Recorder mode **applicata**, Source richiesta,
HUD e analysis source, Capture ID/percorso, source epoch start/end, frame,
datagrammi, losses, segmenti/byte, stato finale, completezza, verifica e file
export. Non confondere **Source Auto** con **Recorder Automatic**.

Durante Stop annotare la sequenza osservabile StopRequested, Draining,
Finalizing, Verifying, Saved/Error e l'ultimo Command ID/origine. Alcune fasi
possono durare meno di un refresh UI: usare il journal nell'export per verificarle.
Saved deve seguire la verifica e riferirsi alla cattura selezionata. Un tempo
lungo con file grandi non dimostra un deadlock; conservare errore e diagnostica.

## Test A — Swofty-only Automatic

1. UDP OFF nel gioco, Bridge ON, Source Auto, Recorder Automatic applicato.
2. Entrare in una sessione valida. Verificare avvio automatico e nuovo Capture ID.
3. Guidare brevemente; non è richiesto un giro completo.
4. Premere Stop & Save durante REC. Attendere Saved e integrità verificata.
5. Esportare e confrontare Capture ID di manifest, run, diagnostica e report.
6. Restare nella stessa sessione: nessun riavvio automatico. Deve essere visibile
   **Automatic suspended for current session**. Pausa/ripresa o perdita breve
   del feed non devono riaprire la cattura.
7. Entrare realmente in una nuova sessione: verificare riavvio Automatic e ID
   distinto. Arrestare con Ctrl+Shift+R; attendere Saved ed esportare.

Pass: Stop e hotkey funzionano senza UDP, losses 0, nessuna ripartenza sulla
stessa SessionKey, nuova sessione abilitata. Errori o canali mancanti rimangono
espliciti; non si modificano i criteri di ammissione dei giri per far passare il test.

## Test B — Swofty-only Manual

Applicare Manual, effettuare una registrazione breve, Stop & Save, attendere
Saved e poi Export. Verificare zero UDP, Capture ID coerente e assenza di
riavvio implicito. Ripetere Stop/hotkey dopo Saved: nessuna nuova registrazione
deve partire in Automatic; in Manual la hotkey inattiva avvia come previsto.
Evitare di usarla dopo Saved se non si desidera iniziare una nuova cattura Manual.

## Test C — UDP/Mixed Manual

Effettuare due registrazioni brevi consecutive con Manual. Per ciascuna:
Start, guida breve, Stop, Saved, Export. Non avviare la seconda durante Verifying.
Verificare due Capture ID e percorsi distinti e due report riferiti alla cattura
corretta. Controllare sorgente analitica reale, losses 0 e replay integrale.
Questo verifica il percorso che funzionava nei Test 1–3 v7.2 con la nuova UI.

## Test D — Storage, dati sacrificabili

Aprire Storage Management e verificare percorso, budget, volume libero,
totale, protezione dei dataset reali e gruppo completo del Test 4
`18f0028e4261cd54-20c0`. Nessun dataset reale deve risultare eliminabile.

Usare un archivio temporaneo dedicato e catture dichiarate sacrificabili per
le operazioni seguenti. Annotare e poi ripristinare intenzionalmente le proprie
preferenze attraverso la GUI; non modificare il provider o le sue porte.

1. Impostare un budget inferiore al margine necessario: Start deve essere
   rifiutato con errore chiaro, senza eliminazioni o tentativi Automatic continui.
2. Simulare riserva insufficiente impostando una soglia superiore allo spazio
   disponibile, entro i limiti accettati. Non riempire il disco realmente.
3. Ripristinare valori sicuri. Registrare e salvare due catture sacrificabili.
4. Proteggerne una e riaprire l'app normalmente: la protezione deve persistere.
5. Richiedere cleanup dell'altra: verificare anteprima, ID, elenco file e avviso
   irreversibile. Prima provare **No**; tutti i file devono restare presenti.
6. Solo con scelta esplicita dell'utente, confermare cleanup della cattura
   sacrificabile. Verificare eventuali file rimasti ed errori parziali.
7. La cattura protetta, file sconosciuti e una cattura attiva/in verifica devono
   rimanere non eliminabili. Nessuna cancellazione automatica dopo sforamento.

## Test 5 — Swofty-only Cold Start

Rimane richiesto: avvio a freddo senza precedente dominio UDP, UDP OFF, Bridge
ON, Source Auto. Verificare mapping Live SDK 10, identità/sessione/epoca,
frame realmente nuovi e comportamento recorder; salvare/esportare e confrontare
il replay. Il Test 4 recuperato dimostra la transizione UDP→Swofty già osservata;
non servono nuovi giri completi per ridimostrare quella sola transizione.

## Validazione residua

Restano le prove del piano precedente non ancora chiuse: modalità e piste
modificate, identità pista reale sufficiente, online/traffico, sessioni lunghe,
pause/flashback nel contesto d'uso, cold start e impatto prestazionale reale.
FPS e latenza ottica richiedono misure dedicate: i benchmark sintetici non li
certificano. Nessuna funzione della Fase 2 è sbloccata da questo protocollo.

In caso di errore conservare la registrazione intera; non troncare segmenti e
non ricostruire manifest sopra l'originale. Allegare report/diagnostica e
descrizione precisa dell'uscita dall'app. Eventuale recupero si esegue su copie
separate e con autorizzazione, mantenendo gli originali immutati.
