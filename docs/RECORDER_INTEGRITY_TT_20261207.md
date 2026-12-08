# Verifica della registrazione TT e compatibilità recorder

Verifica del 7 dicembre 2026 su `exports/sessione-20261207-225209-255`.
Questo report descrive la verifica preliminare, prima dell'implementazione
dei controlli recorder dell'8 dicembre; gli esiti successivi sono in
[PROJECT_STATUS.md](PROJECT_STATUS.md).
**Manifest e nove segmenti sono integri e finalizzati. L'acquisizione rimane
incompleta per 105 elementi persi dalla coda, già dichiarati prima della chiusura.**
Il replay riproduce esattamente l'intera analisi live, inclusi nove giri ammessi
e cinque rifiutati. Non è stato necessario modificare il codice applicativo.

## Integrità della registrazione

La prima scansione integrale è stata eseguita con la CLI installata, prima di
aggiungere test o modificare documentazione. La CLI Release ricompilata ha poi
ripetuto la verifica sul file iniziale, attraversando tutti i segmenti.

| Voce | Esito |
|---|---|
| Recording ID | `18ef173d93949f40-16c8` |
| Header / manifest | schema 2 / schema 2 |
| Algoritmo | `rie-deterministic-4` |
| Byte dei soli segmenti | **2.184.395.099**, circa 2,18 GB / 2,03 GiB |
| Osservazioni normalizzate | **462.692** |
| Datagrammi raw conservati | **512.727** |
| Giri ammessi / rifiutati | **9 / 5** |
| Frame invalidi nel replay | **0** |
| Segmenti mancanti / senza footer | **0 / 0** |
| Coda file troncata | **No** |
| Errori recorder / analisi | `null` / `null` |
| Perdite di coda dichiarate | **105** |
| `complete` di manifest, run report e replay | **`false`**, concordanti |

Le scansioni verificano lunghezze, FNV-1a 64 dell'intero segmento, checksum di
ogni record, ordinamento temporale, identità degli header, conteggi dei footer
e assenza di dati successivi al footer. Un controllo separato degli header e
dei footer a fine file conferma identità, timestamp e statistiche del manifest.

| Segmento | Byte | Frame | Raw | Footer verificato | `complete` |
|---:|---:|---:|---:|---|---|
| 0, file iniziale | 268.430.753 | 61.728 | 68.447 | sì | `true` |
| 1 | 268.428.712 | 59.043 | 65.422 | sì | `true` |
| 2 | 268.430.702 | 58.062 | 64.330 | sì | `true` |
| 3 | 268.430.234 | 57.144 | 63.312 | sì | `true` |
| 4 | 268.429.225 | 56.224 | 62.291 | sì | `true` |
| 5 | 268.430.968 | 55.310 | 61.289 | sì | `true` |
| 6 | 268.430.371 | 54.399 | 60.274 | sì | `true` |
| 7 | 268.431.282 | 53.475 | 59.258 | sì | `true` |
| 8 | 36.952.852 | 7.307 | 8.104 | sì | `false` |

## Finalizzazione alla chiusura

Il manifest contiene per tutte le parti `end_us`, `bytes`, `fnv1a64` e `stats`,
coerenti con i file. Non rimane il manifest temporaneo `.json.tmp`. Il footer
finale è all'EOF e dichiara gli stessi totali del manifest e del run report.
Il log eventi conserva `shutdown` del processo **5832**, corrispondente al
Recording ID. Il suo timestamp è `1796682697254` ms Unix.

`diagnostics.json`, esportato prima di Exit, riportava già 105 perdite, nove
segmenti, 462.692 frame, nove giri ammessi e cinque rifiutati; la registrazione
era ancora attiva, senza errori. I byte passano da **2.184.394.999** in quella
diagnostica a **2.184.395.099** dopo la chiusura: i 100 byte aggiunti sono
esattamente il record del footer finale. Le perdite non sono un errore
introdotto dalla finalizzazione.

Il contatore riguarda gli elementi della coda RIE, che può contenere snapshot
e raw: non equivale a 105 datagrammi UDP o giri persi. Il totale globale viene
scritto nel footer dell'ultima parte; ciò non localizza tutte le perdite in
quel segmento. I dati persi non vengono ricostruiti né rimossi dai diagnostici.

Il report `.json` esportato dall'app coincide byte per byte con
`.f1rie.run.json`. L'intero campo `analysis` di entrambi i replay coincide con
il run report, non soltanto i conteggi. Tutti i nove giri ammessi risultano
`Confirmed`; il riferimento è il giro 7 da **81.212 ms**.

## Preservazione

Originali aperti esclusivamente in lettura. Inventario iniziale SHA-256 di
**258 file** in `exports`, `artifacts` e `%LOCALAPPDATA%/F1HaloTelemetry`,
con confronto finale di contenuto, dimensioni e ultima scrittura.
Copiati e verificati separatamente **19 file**: i 12 della nuova sessione
(file iniziale, otto parti, manifest, run report e report), diagnostica,
entrambi i log eventi, impostazioni e tre riferimenti TT esistenti.

Le copie sono in `.cache/recorder-integrity-tt-20261207-225209/preserved/`.
L'inventario iniziale dei 286 file del working tree e la patch preesistente
sono conservati nello stesso audit. Nessun sorgente applicativo, configurazione
utente, registrazione precedente o eseguibile installato è stato sostituito
durante questa verifica preliminare.

Impronte SHA-256 principali:

- Manifest: `4382E2870C88E22F5821F8BB6A834E98AD3543714EA5032BB0A8108CDAF7557B`.
- Run report: `32D991116CA2C943D2C0F9716EF87241D6B6B43E14705767F9C4B52D9D4B081C`.

L'FNV-1a 64 dell'app installata coincide con quello dichiarato dal manifest,
`62753a1a48ddceaf`. Le impronte individuali dei nove segmenti e delle copie
sono in `protected-before.json` e `all-preserved-copies.json` nell'audit.

## Compatibilità delle registrazioni precedenti

La build verificata legge tutte le **nove catture precedenti**, schema 1,
comprese quattro vuote. I quattro report storici già revisionati mantengono
identici l'intero campo `analysis` e lo stato `recovery` della verifica v4
precedente. I file incompleti conservano il loro stato.

| Cattura precedente | Frame | Ammessi / rifiutati | Completa |
|---|---:|---:|---|
| `20261206-183001-859` | 82.635 | 2 / 3 | sì |
| `20261206-194452-698` | 82.894 | 1 / 1 | sì |
| `20261206-223928-550` | 144.184 | 3 / 1 | no |
| `20261206-230605-591` | 87.962 | 1 / 2 | no |
| `20261207-104549-890`, non revisionata indipendentemente | 93.420 | 0 / 3 | no |
| Quattro catture vuote del 6 dicembre | 0 | 0 / 0 | sì |

Aggiunte quattro regressioni in `tests/foundation.rs`: lettura v1 senza
manifest e senza riscrittura; recupero del footer v1 troncato senza dichiarare
completezza; file singolo v2 con età e assenze conservate; sessione segmentata
finalizzata con 105 perdite, apribile da file iniziale e manifest e sempre
incompleta. La fixture v1 è un prefisso sintetico del writer pre-v4 conservato,
con provenienza/SHA-256 in `tests/fixtures/recording-v1.json`. Non usa il
serializzatore attuale e non costituisce validazione reale.

Il contratto per i controlli del recorder resta: file singoli v1/v2 senza
identità segmentata non richiedono un manifest; parti segmentate senza manifest
non certificano una sessione completa. Lettura e controllo non migrano o
riaprono in scrittura gli originali. Canali nuovi assenti nei vecchi file
rimangono indisponibili; identità, timeline e anzianità non vengono sostituite.

## Verifiche di compilazione e benchmark

Formattazione, `cargo check --locked --all-targets`, Clippy con `--all-features`
e `-D warnings`, **295 test seriali** con `test-sources`, build Release
`--bins --examples` e benchmark `recording`: tutti passati. Toolchain GNU,
LLVM locali e flag di `scripts/Build.ps1`; target isolato nell'audit.

Benchmark sintetico, tre esecuzioni per caso, incluso sync finale e letture di
integrità. Il gioco era aperto; carico del PC non isolato.

| Caso | Frame / segmenti | Scrittura media / max ms | Replay medio / max ms |
|---|---:|---:|---:|
| Singolo segmento | 801 / 1 | 15,237 / 18,307 | 5,050 / 5,085 |
| Rotazione forzata 64 KiB | 801 / 15 | 73,344 / 82,118 | 11,935 / 12,569 |
| Sessione simulata, segmenti 1 MiB | 16.020 / 18 | 284,363 / 296,010 | 85,104 / 88,410 |

Sono misure sintetiche, non endurance reale o FPS del gioco. Non è stata
ricercata la causa delle 105 perdite né acquisita una nuova sessione.
Esiti e comandi in `checks-results.json`; matrice reale in
`replay-compatibility.json`; verifica iniziale in `integrity-before-code.json`;
confronto finale in `preservation-final.json`, tutti nell'audit.
