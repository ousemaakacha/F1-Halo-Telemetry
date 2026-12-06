# Race Intelligence — progetto tecnico

## Analisi del repository

Un singolo crate Rust 2024 contiene parser indipendente, stato temporizzato, gestione multi-sorgente, input, Direct3D/Direct2D e pannello Win32. Non serve un Cargo workspace. Quattro overlay leggono una struttura `Snapshot: Copy` tramite `RwLock`; il renderer usa `try_read`. Il worker UDP gestisce sequenze, reset, flashback e sorgenti. I riferimenti TT esistenti salvano distanza e tempo ma non input e geometria.

`telemetry::sources` integra già Shared Memory Swofty e il bridge Live pubblico, con disponibilità per gruppo e fusione conservativa. Le modifiche erano presenti prima di questo ciclo. Il feed ufficiale Swofty può riutilizzare dati UDP: non è una sorgente indipendente certificata. Gli indici Live non equivalgono agli slot UDP. L'identità dei circuiti moddati è già conservata.

Persistenza esistente: JSON impostazioni e riferimenti TT; diagnostica JSON ed eventi JSONL. Nessun recorder completo o replay generale. Dipendenze riutilizzabili: `serde`, `serde_json`, libreria standard; `ruzstd` serve già ai file di handling. Nessuna libreria aggiunta per il RIE.

## Flusso

Il receiver pubblica gli snapshot come prima e inoltra copie a un worker RIE tramite `try_send`. Solo il worker normalizza, registra e analizza. Una coda piena incrementa un contatore; il successivo campione interrompe il giro per impedire confronti su dati persi. Il recorder è esplicito, non registra di nascosto. Il raw UDP si conserva solo quando richiesto.

`intelligence::adapter` conosce `Snapshot`; il motore matematico conosce solo `Frame`. Replay e fixture forniscono lo stesso `Frame`. Una struttura di riepilogo condivisa rende visibile lo stato senza copiare continuamente l'intero report. I report completi si generano su richiesta o alla fine del replay.

## Algoritmi e limiti

- Giro: sequenza monotona distanza/tempo; la linea viene riconosciuta da fine/inizio distanza e reset cronometro, anche con contatore giro TT invariato. Il tempo finale deve essere confermato dal giro successivo.
- Riferimento: miglior giro valido nel medesimo contesto osservato. Nessun confronto automatico fra sessioni.
- Confronto: ricerca binaria e interpolazione lineare rispetto ai metri. Il delta di segmento è la differenza dei tempi di percorrenza del segmento, non il delta cumulativo.
- Statistica: mediana, MAD non scalata, media e deviazione standard campionaria sui soli giri ammessi. Nessun punteggio artificiale di abilità.
- Pista: ricampionamento spaziale di più giri, mediana delle coordinate e dispersione osservata. Curvatura geometrica a tre punti nel piano XZ. Soglia e lunghezza minima producono segmenti sperimentali, non numerazione ufficiale.
- Diagnosi: differenze osservate di input non dimostrano un errore né attribuiscono causalmente il tempo perso. Carburante, setup, assistenze e condizioni non completamente esposti dal modello esistente restano limiti dichiarati.

I limiti di memoria, campioni, record e spazio sono espliciti. Un formato binario a record con payload JSON per le osservazioni e raw binario evita nuove dipendenze. Compressione e SQLite si valuteranno dopo misure con catture reali; la prima versione non li simula.
