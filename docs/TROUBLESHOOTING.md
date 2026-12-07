# Diagnostica RIE

| Sintomo | Verifica e azione |
|---|---|
| Nessun giro nel report | Attraversare il traguardo dopo il giro da analizzare. Un giro in corso non è completo. |
| `partial_start` | L'acquisizione è iniziata a giro avviato; completare il giro successivo. |
| `invalid normalized lap` al traguardo | La build aggiornata conserva le frazioni di metro oltre la lunghezza EA intera. Controllare comunque la cattura: valori fuori limite restano errori e fermano il recorder. |
| Giri spezzati fra `Mixed` e `UDP` | La revisione `rie-deterministic-3` mantiene lo stesso contesto EA quando cambia soltanto la disponibilità Live. Swofty-only resta separato. |
| `non_unique_distance` in un vecchio report | Il vecchio motore scartava distanze quantizzate ripetute. Usare l'EXE aggiornato e rianalizzare la cattura; non occorre ripetere i giri registrati. |
| `missing_comparison_metadata` | Auto o gomme non disponibili durante la guida: il giro non diventa un riferimento. Una pausa non cancella quelli già conclusi. |
| UDP packet 11 / `historyCounts` | La build aggiornata accetta i numeri best lap inutilizzati `199` osservati in TT; conteggi oltre 100 giri o 8 stint restano errori. |
| `sample_gap` / `queue_loss` | Controllare scadenze, frequenza del feed, perdite della coda e carico del sistema. Non abbassare le verifiche per ottenere un riferimento. |
| `unknown_flags` | Mancano gli stati necessari per un confronto in gara; provare una cattura TT con UDP completo. |
| Swofty-only senza riferimenti | Il bridge attuale non normalizza cronometro e invalidità. Usare UDP quando serve un confronto verificabile. |
| Delta ma input mancanti in modalità mista | Frame Live e UDP non sono equivalenti. Il motore conserva tempi EA, senza attribuire input a un frame non verificato. |
| Nessuna geometria | Servono almeno tre giri ammessi con Motion allineato e identità del circuito. |
| File già esistente | Usare un nome nuovo. L'apertura esclusiva preserva le sessioni precedenti. |
| `capture size limit reached` | Raggiunti 256 MiB: la registrazione si interrompe, gli HUD continuano. Analizzare il file e iniziare una nuova cattura. |
| Footer assente / `truncated_tail` | Arresto non pulito: i record completi sono recuperabili, la cattura resta incompleta. |
| `record checksum mismatch` | Dati corrotti: non vengono usati silenziosamente. Conservare l'originale per investigare. |
| `cargo` non trovato | Usare `scripts/Build.ps1` o aggiungere `%USERPROFILE%\.cargo\bin` e `.cache/build-tools` al PATH come nello script. |

La pagina Diagnostics e il JSON diagnostico includono stato del worker, giri
ammessi/scartati, conteggi registrati, perdite ed errori. Nessun log per frame
viene scritto nella modalità normale senza registrazione esplicita.
