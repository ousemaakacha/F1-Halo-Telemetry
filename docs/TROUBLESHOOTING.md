# Diagnostica RIE

## RIE v7.2: SDK 10 e backoff ABI

SDK 10 è ora supportato dopo verifica ABI e feed reale. Se una versione futura
viene rifiutata, conserva versione osservata, reason/offset e dimensioni; non
alterare l'header. Incompatible riprova dopo10 s e mostra `retry_in_us`;
Missing/Initializing/Stale hanno retry temporaneo1 s. Nessun riavvio richiesto
per il fix SDK 10 dell'addon attualmente installato.

Live Ready e frame crescenti dimostrano connettività, non Mixed. Nei campioni
reali MissingLapProgress/MissingUdpParticipants sono precondizioni EA assenti:
attendi dati freschi senza ridurre il controllo. UDP sul20777 del gioco non
arriva all'app 20778 senza il flusso gateway configurato. Conserva le porte e
usa il [gateway esistente](GATEWAY.md). [Preflight senza giri](RIE_V7_2_SDK_COMPATIBILITY_REPORT.md).

## Preflight RIE v7.1

Avvia [Avvia-RIE-v7.1.cmd](../Avvia-RIE-v7.1.cmd) dopo l'uscita normale dalla
precedente istanza. Verifica RIE v7.1 e Build ID nel titolo/Diagnostics. UDP,
Official, Live, HUD, analysis e fusione hanno stati distinti: Official Ready
non dimostra Live Ready e due feed connessi non dimostrano Mixed analitico.

Per Invalid leggi `live_reader.last_rejection`, `last_validation_failure`,
versioni, dimensioni, contatori per causa e riconnessioni nella diagnostica JSON.
MappingNotFound riguarda il mapping pubblico; UnsupportedStructVersion e
IncompatibleStructSize richiedono un contratto compatibile, non soglie più
permissive. Initializing non produce frame utilizzabili. Busy è temporaneo;
Stale conserva l'età e provoca riacquisizione con backoff. Non avviare sessioni
lunghe finché il preflight Live non riesce. Nessun aggiornamento automatico del
provider è stato eseguito. [Prova senza giri](RIE_V7_1_REAL_WORLD_TEST_PLAN.md).

Saving/Finalizing indica che la verifica della cattura non è conclusa. L'export
UI attende; una richiesta pendente conserva il Capture ID selezionato. Il nome
temporale dell'export non identifica la sessione: confronta `capture_identity`
e `export.capture_id`. Gli errori di salvataggio non selezionano il report precedente.

## Diagnostica v7

| Sintomo | Verifica e azione |
|---|---|
| HUD Live, RIE fermo su EA | Il dominio EA è trattenuto per sicurezza. Se hai concluso la sessione EA: Stop & Save, attendi il salvataggio, Reset acquisition, poi nuova cattura. Non basta il silenzio UDP. |
| `REC — Source transition pending` | Dati in ingresso ma zero frame salvati dopo 5 s. Controlla HUD/sorgente analitica ed epoca; usa il reset esplicito quando il cambio è intenzionale. |
| `REC — Waiting for telemetry` | Avvio, menu, pausa o nessuna ricezione osservata: nessuna notifica ripetuta. |
| `Empty` con `complete=true` | File integro senza frame o datagrammi. Non contiene giri recuperabili e non valida l'analisi. |
| `RawOnly` | Ci sono datagrammi, nessun frame normalizzato registrato. È ammesso dalla configurazione, ma richiede riparsing UDP e non prova il routing Live. |
| Swofty lap `Provisional`, `unknown_track_identity` | Il reader non espone una key pista stabile o History sufficiente. Nome e lunghezza non sostituiscono identità/conferma; le parti coerenti restano descrittive. |
| `LapBoundaryPending` | Gruppi progressione/timer non ancora coerenti; attesa limitata a 250 ms con evidenza. Scadenza e perdita non vengono nascoste. |
| `comparison_conditions_changed` | Leggi `metadata_changes`: campo, valori, stamp disponibili. In A TC 0→1 e differenziale 80→70→80 sono cambiamenti reali osservati. |
| History unmatched molto alto | Il contatore v6 conta tentativi per giro e update, non giri distinti. Usare nuove metriche, per-lap e record ufficiali senza match conservato. |
| Molte `discontinuities` | Restano chiamate attive a `Engine::interrupt`; confrontare episodi, durata, inattività, gap/reversal e contesti separati. |

La Fase 2 resta chiusa. Avvio, hash e prove richieste:
[piano v7](RIE_V7_REAL_WORLD_TEST_PLAN.md).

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
