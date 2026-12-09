# Annotazioni, calibrazione e confronto RIE

## Revisione v6 — 9 dicembre 2026

Timeline CSV: **50 colonne**, con le precedenti 41 invariate e nove campi finali
per routing HUD e privacy Session/Participants con frame/età. Celle assenti vuote;
permessi per slot separati da `;`, con `Unknown` esplicito. Leggere gli header.
Evidenze del primo rifiuto e `source_readiness` sono diagnostica, non ground truth.

Confrontare l'intero `analysis` della stessa revisione/configurazione, comprese
assenze, tipi e array, senza tolleranze numeriche. I confronti v5/v6 conservano
tutte le differenze per JSON path e ammettono soltanto aggiunte documentate al
report, versione e tre note sui limiti. Un replay storico non esercita la nuova
selezione di sorgente. Il raw riesegue parser/stato/adapter ed è una prova separata;
zero raw rende la prova non applicabile. Gate reale e artefatti:
[RIE_STABILIZATION_REPORT](RIE_STABILIZATION_REPORT.md).

## Fondazione v4 / catture v2

Comandi `analyze`, `replay`, `prepare`, `timeline` ed `evaluate` accettano il file
iniziale o `.f1rie.manifest.json`; vengono attraversati tutti i segmenti.
Mancanze/troncamenti sono espliciti e interrompono la continuità analitica.
Una sessione non è completa se manca una parte. Gli stamp del produttore e le
impronte dei segmenti sono verificati; i file v1 restano leggibili.

`quality` globale e per sessione distingue osservazioni, stamp sorgente unici,
duplicati, associazioni dirette/tardive, motivi di scarto, età, intervalli e scarti
dei clock disponibili. La deduplicazione/associazione è limitata a 64 stamp;
non misura indipendenza statistica. I canali lenti dichiarano un budget proprio.
CSV timeline v2 nella fondazione v4: 41 colonne, con prefisso delle precedenti 20 e nuovi valori,
sorgenti/clock/età. Leggere i nomi delle colonne; una riga di Snapshot non è
automaticamente un input fisico allineato al suo lap clock.

History aggiunge `history_invalidated` e `history_time_conflict`; cambi noti delle
condizioni nel giro aggiungono `comparison_conditions_changed`. Le annotazioni
dei due eventi History possono seguire la fine del giro, entro `observed_end_us`
della stessa sessione. Le altre ancore/eventi di guida mantengono i limiti del giro.
Indice ambiguo e tempo zero non diventano etichette di invalidità.

Le impronte delle catture segmentate includono manifest e tutte le parti
dichiarate, con marker espliciti delle parti assenti. Le annotazioni dei file
storici singoli mantengono la loro impronta precedente. Modificare/rimuovere un
segmento cambia il legame con le etichette.

```powershell
$rie = '.\target\release\race-intelligence.exe'
& $rie recover-udp-inputs '.\exports\vecchia.f1rie' '.\exports\recupero-input.json'
& $rie reparse-udp '.\exports\vecchia.f1rie' '.\exports\parser-corrente.json'
& $rie bundle '.\exports\sessione.f1rie' '.\exports\bundle-nuovo'
# Con annotazioni già revisionate:
& $rie bundle '.\exports\sessione.f1rie' '.\exports\bundle-revisionato' '.\exports\annotazioni.json'
```

Il recupero input conserva le osservazioni storiche e usa solo raw EA con UID,
vettura, formato, frame esatto e ricezione coerente. `reparse-udp` riesegue
parser/stato/adapter con clock simulato; non riproduce mapping Swofty, peer,
eventi OS o cadenza originale. Il replay normalizzato da solo non valida il parser.
I report risultanti restano distinti e gli originali non vengono riscritti.

`Esporta-sessione.cmd` / `scripts/Export-RieSession.ps1` raccolgono registrazioni,
manifest/configurazione, report analitico/live quando disponibile, CSV giri/
qualità/timeline, annotazioni vuote o revisionate e REPORT.md. Se non ci sono
etichette indipendenti non vengono inventate metriche. Video/audio vanno aggiunti
esplicitamente. Procedura minima: [DATASET_GUIDE](DATASET_GUIDE.md).

Recorder: rotazione 256 MiB per segmento, budget telemetrico 4 GiB, riserva
libera 64 MiB; opzioni JSON configurabili. Nessuna cancellazione automatica.
Profilo di raccolta breve in `validation/recording-pilot-v2.json` (8 MiB/2 GiB).
Le indicazioni storiche di un singolo file da 256 MiB sotto descrivono il recorder v1.

## Build e raccolta

I due EXE verificati sono aggiornati in **`target/release`**, con una copia
identica in `.cache/rie-audit/target/release`. Nessuna istanza dell'utente è stata
interrotta: l'aggiornamento ordinario è avvenuto quando risultava chiusa.
Per raccogliere nuove sessioni usare `Avvia-registrazione.cmd`; se un'istanza
è aperta, chiuderla con **Exit** prima del launcher. Per ricompilare i sorgenti
usare `scripts/Build.ps1 -Test`.
Non avviare due ricevitori sulla stessa porta.

Da PowerShell, nella radice del progetto:

```powershell
$rie = '.\target\release\race-intelligence.exe'
$app = '.\target\release\f1-halo-telemetry.exe'
& $app --record-telemetry '.\exports\R01-udp26.f1rie' --intelligence-report '.\exports\R01-live.json'
```

Senza HUD: `& $rie record '.\exports\R01-headless.f1rie' 600 20777`.
Usare nomi nuovi; limite 256 MiB per file. Clip della stessa sessione devono
conservare lo stesso gruppo. Il report si salva con Exit; controllare footer,
frame, perdite ed errori. Un file completo senza frame è una cattura vuota.

## Preparare la revisione indipendente

```powershell
& $rie analyze '.\exports\R01-udp26.f1rie' '.\exports\R01-analysis.json'
& $rie prepare '.\exports\R01-udp26.f1rie' '.\exports\R01-annotations.json'
& $rie timeline '.\exports\R01-udp26.f1rie' '.\exports\R01-timeline.csv'
```

Il template include le ancore dei giri conservati: `expected_eligible` e
`expected_total_ms` sono `null`, `reviewed` è `false`, gli eventi sono vuoti.
Non copia i risultati del motore nelle etichette. Impronta FNV64+dimensione
legano le etichette alla cattura esatta; sono controlli di errore accidentale,
non firme crittografiche. Non modificare la cattura per farla combaciare.

La timeline esporta ogni osservazione, `captured_us`, sorgente, sessione,
epoca, generazione, timeline, vettura, progressi ed età dei canali; le assenze
restano celle vuote. Associare video/cronometro/distanza tramite eventi
riconoscibili e conservare l'incertezza di sincronizzazione. L'ora Unix
dell'header da sola non certifica l'allineamento al frame video. Non dichiarare
latenze al millisecondo da marker con risoluzione insufficiente.

Annotare prima di esaminare le decisioni, idealmente con un secondo revisore.
Confrontare anche il conteggio dei giri nel video: i candidati non dimostrano
che tutti i giri siano stati riconosciuti. Giri assenti, retention o segmentazione
diversa fanno arrestare il valutatore: non diventano veri negativi artificiali.

## Compilare il JSON

Impostare `session_group` per l'intera sessione di gioco e tutte le sue clip;
`split` a `Calibration` oppure `Evaluation`; `reviewer` ed `evidence` con
annotatore e riferimento al video/note indipendenti. Compilare `study_context`
con circuito, vettura, stagione, modalità, meteo, mescola, fuel, azioni/stile,
qualità, build gioco/Swofty, assistenze, setup e periferica. Dato non osservato
significa sconosciuto, non stimato dal delta.

Per ogni giro controllato impostare `reviewed: true`. `expected_eligible` è il
giudizio indipendente di ammissibilità al confronto secondo il protocollo
(copertura, validità, box, flag e interruzioni), non “buona guida”. Un tempo finale
verificato va in `expected_total_ms`, anche per un giro escluso. Altrimenti `null`.

`reviewed_reasons` elenca i motivi di esclusione controllati **esaustivamente in
ogni giro revisionato**: soltanto per questi si possono contare TN/FP. Esempi:
`invalid_lap`, `pit_lap`, `caution`, `not_driving`, `missing_lap_clock`, `sample_gap`.
Elenco completo in `intelligence::validation::REASONS`.

Prima invalidità osservata, da inserire in `events` del giro corretto:

```json
{
  "reason": "invalid_lap",
  "onset_us": 32150000,
  "distance_m": 1420.0,
  "corner": "T4 — nome annotato manualmente",
  "evidence": "Video R01, 00:32.15: prima invalidità visibile"
}
```

`onset_us` appartiene a `start_us..end_us`. Un evento per motivo/giro: viene
valutato il primo latch, non tutte le ripetizioni. Distanza/curva sconosciute
restano `null`; le curve geometriche provvisorie non sono numeri ufficiali.

Frenate anticipate/ritardate, accelerazioni errate, attacco, difesa e traffico
si annotano in `manual_observations`, con la stessa struttura e per esempio
`reason: "braking_early"`. Sono conservate senza misurare precision/recall di
un coach inesistente. Separare intenzione, fenomeno osservato e causa fisica:
un giro lento non dimostra sottosterzo, wheelspin o errore di frenata.

## Valutare

```powershell
& $rie evaluate '.\exports\R01-udp26.f1rie' '.\exports\R01-annotations.json' '.\exports\R01-evaluation.json'
```

Il report identifica versione algoritmo, profilo, cattura/etichette, split,
dati sintetici e completezza. Esporta TP/FP/FN/TN, precision, recall, F1, FPR/FNR
del **rifiuto del giro** e di ogni motivo revisionato, errori dei tempi finali e
numero di tempi non disponibili. Unità: un giro conservato; per gli eventi,
un'opportunità binaria per motivo/giro. Nessuna accuratezza frame-wise spacciata
per efficacia del rilevatore.

`contains_synthetic` riconosce le sorgenti esplicite Demo/Synthetic. Un valore
falso non certifica l'origine reale: anche un generatore può inviare UDP.
Documentare sempre l'origine in `study_context`/`evidence`; non inserire le
catture native di benchmark sintetico nel dataset reale annotato.

Denominatore nullo produce `null`, anche con zero errori.
`event_detection_offset` confronta primo latch e onset annotato; valori negativi
indicano anticipo. L'abbinamento è per motivo/giro: esaminare anche offset e
tolleranza stabilita prima dello studio per giudicare la tempestività.
I timing live del worker `queue_wait`, `analysis`, `recorder` misurano conteggio,
somma e massimo; la media deriva da essi. Escludono sync finale, audio, display,
FPS e cause fisiche. Prediction error e accuratezza del coach restano assenti.

## Profili, split e confronto

`validation/calibration-baseline-v1.json` descrive i default sperimentali,
non una calibrazione reale. Copiare in un nuovo file, assegnare ID/revisione,
motivazione, scope e tutti i gruppi/UID usati per scegliere le soglie.

```powershell
& $rie calibration-template '.\exports\candidate-v1.json'
& $rie evaluate '.\exports\R01-udp26.f1rie' '.\exports\R01-annotations.json' '.\exports\R01-candidate.json' '.\exports\candidate-v1.json'
& $rie compare '.\exports\R01-evaluation.json' '.\exports\R01-candidate.json' '.\exports\R01-comparison.json'
```

Config respinge campi sconosciuti e limiti invalidi; scope richiesto ma assente
durante la guida viene respinto. Meteo/fuel/stile annotati non diventano
selettori telemetrici. Profili soltanto offline: nessun auto tuning/promozione
nel live. Riaprire una revisione precedente ripristina le soglie.

Non dividere frame/giri della stessa sessione fra tuning e valutazione. Una
clip non è un nuovo test indipendente. Gruppi e UID dichiarati nel profilo
bloccano sovrapposizioni; registrare correttamente anche sessioni riavviate.
Stabilire copertura, tolleranze e incertezza accettabile prima della prova.
Nessun numero minimo universale di giri dimostra la validità.

Confronto: stessa cattura, stesse etichette e split; metriche prima/dopo e giri
con decisioni/tempi/motivi cambiati. Se cambiano le ancore temporali, rivedere la
corrispondenza e rieseguire entrambe le versioni con le stesse etichette.
Conservare SHA256 EXE, commit/diff e toolchain; incrementare `ALGORITHM_VERSION`
per revisioni della matematica/semantica. La versione app non identifica da sola
una build non committata.

## Batch ripetibile e CSV

Manifest locale basato su `validation/dataset.example.json`; percorsi relativi
alla sua cartella:

```json
{
  "schema_version": 1,
  "captures": [
    { "id": "R01", "capture": "R01-udp26.f1rie", "annotations": "R01-annotations.json" }
  ]
}
```

```powershell
.\scripts\Validate-Rie.ps1 -Manifest '.\exports\dataset.json' -OutputDirectory '.\exports\eval-baseline' -Executable $rie
.\scripts\Validate-Rie.ps1 -Manifest '.\exports\dataset.json' -OutputDirectory '.\exports\eval-candidate' -Calibration '.\exports\candidate-v1.json' -PreviousDirectory '.\exports\eval-baseline' -Executable $rie
```

Destinazione nuova: un JSON per cattura, eventuali confronti e `summary.csv`.
Il batch controlla gruppi/impronte/UID condivisi fra split e non aggrega eventi
eterogenei in una percentuale unica. Risultati parziali di un batch fallito non
sono un risultato completo. Il manifest di esempio è intenzionalmente vuoto.

Self-check ripetibile, interamente sintetico e con risposte note:

```powershell
.\scripts\Test-RieValidation.ps1 -Executable $rie
```
