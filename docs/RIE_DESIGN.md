# Race Intelligence — progetto tecnico

## Affidabilità recorder v7.3 — 11 dicembre 2026

`rie-deterministic-7.3` conserva analisi e ammissione dei giri della v7.2.
Estende il contratto del recorder: Stop qualsiasi cattura attiva, Start manuale
soltanto Manual, correlazione del comando alla cattura e sospensione Automatic
dopo Stop esplicito. Non esiste una state machine UI indipendente: il pannello
legge le fasi del servizio, fino a Saved dopo verifica o Error con causa/fase.

Storage usa metadati esterni ai frame: catalogo asincrono, protezioni persistenti,
budget globale e riserva distinti dai limiti per cattura. L'inventario non
certifica nuovamente tutti i checksum; cleanup li verifica sotto lock prima
di agire. Quote applicative campionate, filesystem non verificati e prove reali
residue rimangono limiti espliciti. Frame schema 2 conservato; Fase 2 chiusa.
[Report completo](RIE_V7_3_RECORDER_STORAGE_REPORT.md).

## Hotfix v7.1 — 10 dicembre 2026

`rie-deterministic-7.1` corregge acquisizione Live compatibile, distinzione del
reset con target FLBK e associazione degli export. Non cambia soglie Mixed,
ammissione dei giri, input allineati o politica dei riferimenti v7. I reset
privi di target compatibile restano conservativi; `restarts` non certifica
l'azione dell'utente. Metadati della build e della cattura sono esterni
all'oggetto deterministico `analysis`. [Report e limiti](RIE_V7_1_HOTFIX_REPORT.md).

## Stabilizzazione v6 — 9 dicembre 2026

`rie-deterministic-6` separa sorgente HUD e dominio analitico EA, conserva la
provenienza dell'attività Lap e aggiunge evidenza al primo rifiuto di ciascun
motivo. Il lifecycle v5, le sue soglie e il rollback restano riusati.
`source_readiness` distingue contratto opzionale dell'adapter da canali osservati:
non è una validazione di modalità, né conferma di un giro.

La politica storica dei riferimenti provisional resta invariata.
`confirmed_reference_eligible` e `confirmed_reference_sequence` richiedono anche
`Confirmed`; neppure questi campi certificano condizioni, traffico o coaching.
`retained_laps_by_rejection_reason` conta una volta ogni motivo nei soli giri
trattenuti; non ricostruisce i contesti omessi. Dettagli e gate:
[RIE_STABILIZATION_REPORT](RIE_STABILIZATION_REPORT.md).

## Lifecycle v5: pausa e flashback

`rie-deterministic-5` sospende l'analisi durante la pausa e verifica clock e
progressione prima di riprendere il giro; il solo tempo reale non è guida.
Il punto FLBK documentato consente rollback del solo ramo analitico, anche
oltre il traguardo, con rivalutazione di History, riferimenti e statistiche.
Senza target o prefisso conservato si applica il fallback conservativo.
I raw restano integrali. I giri con flashback sono esclusi da riferimenti e
apprendimento della pista; le porzioni coerenti hanno classificazione
descrittiva separata dalla validità ufficiale e dall'integrità dei dati.
Le estensioni v2 sono opzionali, con sorgente/frame/età conservati.
Dettagli, evidenze reali e limiti:
[RIE_PAUSE_FLASHBACK_HOTFIX_REPORT.md](RIE_PAUSE_FLASHBACK_HOTFIX_REPORT.md).

## Revisione v4 delle fondamenta

Stato corrente: [RIE_FOUNDATION_HARDENING_REPORT.md](RIE_FOUNDATION_HARDENING_REPORT.md).
Frame v2 aggiunge gruppi fisici opzionali e History completa, con migrazione
additiva da v1. Diagnostica per sessione e globale distingue osservazioni,
stamp unici, duplicati, scarti e associazioni dirette/tardive. I gruppi lenti
mantengono budget distinti dai canali rapidi; nessun clock Live è equiparato a EA.

Gli input UDP già conservati nello Snapshot misto sono preferiti per il clock
UDP; Live continua a poter alimentare gli HUD. Un canale tardivo completa un
campione recente solo con stessa sorgente/frame e ricezione coerente, entro
i limiti esistenti. Non si allarga la tolleranza per migliorare la copertura.

History usa record/validità completi, indice noto o abbinamento TT univoco.
I riferimenti provisional sono espliciti; il futuro coach richiede conferma.
Invalidazioni latched e aggiornamenti del tempo rivalutano i risultati
dipendenti. Setup/meteo/mescola effettiva/TC/ABS osservati separano i riferimenti;
condizioni ignote non diventano una prova di equivalenza.

Recorder V2 riusa il framing esistente, con manifest e segmenti verificati.
Seek usa gli inizi dei segmenti; lo stato analitico richiede il prefisso.
Retention conservativa: nessuna eliminazione automatica, budget esplicito e
incompletezza su esaurimento/errori. Compressione rinviata dopo misure: nessuna
dipendenza di encoding installata; Zstd già presente è un decoder. Il primo
[coach](DRIVING_COACH_V1.md) resta successivo, offline/shadow.

## Infrastruttura di audit e validazione

`validation` lavora offline sopra lo stesso `Engine::ingest` del worker live.
Profili JSON versionati forniscono Config, scope osservabile e provenienza della
calibrazione; non fanno auto tuning né modificano il default live. Annotazioni
esterne hanno impronta cattura, gruppo/split, revisore, evidenza, giro/ancore,
prima occorrenza per motivo e osservazioni manuali di guida non classificate.
Metriche con denominatore assente restano indisponibili. Il batch confronta
revisioni sugli stessi dati senza confondere etichette e decisioni del motore.

Il produttore fotografa il contatore perdite prima del `try_send`; il worker
non attribuisce nuove perdite a elementi precedenti già in coda. Assenza di
contesto viene conservata nel successivo frame osservabile, così il replay
applica la stessa interruzione. Un frame non registrabile interrompe il recorder
con errore/incompletezza. Apertura/header/flush/final sync del recorder avvengono
sul worker; handshake soltanto all'avvio per restituire errori di creazione.

Il riepilogo nativo include copertura dei canali e tempi misurati di coda,
analisi e recorder. Nessuna percentuale di accuratezza senza annotazioni,
nessuna nuova dashboard web e nessun nuovo runtime/dipendenza.
Dettagli e limiti: [RIE_AUDIT.md](RIE_AUDIT.md), [RIE_VALIDATION.md](RIE_VALIDATION.md).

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
