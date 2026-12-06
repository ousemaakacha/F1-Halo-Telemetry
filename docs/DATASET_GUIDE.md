# Dataset necessari e protocollo di raccolta

## Prima validazione reale

1. Scegliere un circuito ufficiale e una vettura, annotando gioco/build, formato UDP, assistenze, periferica, setup e condizioni.
2. Registrare un'uscita e almeno quattro giri puliti consecutivi in Time Trial. Attraversare di nuovo il traguardo: il giro successivo conferma il tempo dell'ultimo giro analizzato.
3. Eseguire una seconda cattura con un giro invalidato, pausa, rientro ai box e flashback. Annotare tempi e numero giro degli eventi.
4. Ripetere in formato 2025 e 2026 senza cambiare formato durante il confronto.
5. Per il moddato, acquisire UDP con il pacchetto Track 200, poi Swofty-only. Documentare esattamente i gruppi Live disponibili e quelli assenti.
6. Analizzare offline e controllare tempi, riferimenti, delta e ragioni di esclusione. Conservare file originale, report e note con lo stesso identificativo.

Per iniziare non servono centinaia di ore: servono catture verificabili. Tre giri
ammessi con Motion permettono la prima traiettoria sperimentale; la ripetibilità
non dimostra che la geometria corrisponda al centro pista.

## Annotazioni

Usare una tabella con `capture_id`, tempo della cattura, giro, distanza/curva,
evento osservato, risultato, annotatore e note. Distinguere il video o dato
misurato dall'interpretazione. La prima versione non offre un editor di etichette;
conservare le note accanto alla cattura senza modificare il file originale.

Per il futuro coach raccogliere frenate controllate, coasting, uscite progressive
e brusche, condizioni e traffico variabili. Le etichette di bloccaggio, wheelspin,+sottosterzo e sovrasterzo richiedono canali fisici adeguati o evidenza indipendente.
Non dedurle soltanto da un giro lento. Misurare precision, recall e falsi positivi
per evento su sessioni mai usate nella calibrazione.

Non esistono ancora dataset reali RIE annotati in questo repository. Il comando
`demo` genera una circonferenza sintetica di 1000 m e quattro giri da 20,000,
21,000, 19,500 e 20,500 s. Serve a verificare matematica e formato, non a stimare
l'efficacia del coaching. Eventuali futuri split training/validation/test devono
essere per sessione e, dove utile, circuito; evitare frame dello stesso giro in
insiemi diversi.
