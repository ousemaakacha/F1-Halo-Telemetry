# Race Performance Intelligence — requisiti di prodotto

Data: 6 dicembre 2026. Primo ciclo: fondamenta deterministiche.

L'applicazione deve trasformare telemetria disponibile in confronti verificabili, senza perdere le funzionalità degli overlay. L'utente deve poter registrare una sessione, rianalizzarla senza il gioco e trovare le differenze di tempo, velocità e input alla stessa distanza.

Il primo incremento comprende acquisizione esplicita, replay deterministico, selezione di giri completi e validi, microsettori, statistiche robuste e ricostruzione sperimentale della traiettoria percorsa. Un report deve dichiarare dati mancanti, scarti e limiti del confronto.

Voce, conversazione, strategie, setup e diagnosi di sottosterzo/sovrasterzo dipendono da dataset e sensori sufficienti. Non appartengono al primo incremento. Nessuna funzione controlla la vettura.

Accettazione: registrazione e replay producono gli stessi risultati; un confronto sintetico con delta noto restituisce quel delta; pause, box, flashback e dati incompleti non diventano riferimenti; la ricezione non attende il disco; nessuna dipendenza aggiuntiva obbligatoria.
