# Usare il nucleo deterministico RIE

## Release v7.3 — 11 dicembre 2026

Avvio isolato e verificato: [Avvia-RIE-v7.3.cmd](../Avvia-RIE-v7.3.cmd).
**Source Auto** sceglie la sorgente; **Recorder Automatic** controlla il
lifecycle della registrazione. Il pannello mostra la modalità effettivamente
applicata dal servizio, che può differire dalla selezione ancora non salvata.
Stop & Save funziona anche in Automatic e senza UDP. Dopo Stop esplicito,
Automatic resta sospeso per la sessione corrente; una nuova sessione o epoca
valida lo riabilita. Pausa e riavvio del solo provider non rimuovono il blocco.

Gli stati sono Idle, Starting, Recording, StopRequested, Draining, Finalizing,
Verifying, Saved ed Error. Durante la chiusura attendere Saved prima di nuovo
Start, Reset acquisition o Export. Il journal comando conserva ID/origine,
consegna, rifiuti e transizioni con memoria limitata. La nuova pagina
[Storage Management](STORAGE_MANAGEMENT.md) espone archivio, protezioni,
budget e pulizia manuale. Non sono previste cancellazioni automatiche.
La nuova Release richiede ancora i [test reali A–D e Cold Start](RIE_V7_3_REAL_WORLD_TEST_PLAN.md).

## Stabilizzazione v6 — 9 dicembre 2026

Il RIE mantiene il dominio EA durante il fallback degli HUD a Live. Le
pubblicazioni diagnostiche senza nuovi dati EA non creano frame analitici
scaduti. Nel misto compatibile restano gli arricchimenti e la provenienza
originale dei canali; un nuovo UID Live non viene equiparato a EA.

Report aggiornato con evidenze dei rifiuti, readiness, riferimenti confermati
distinti da quelli provisional e contatori campionati per cattura. Il formato
rimane v2. Le limitazioni Live-only su clock/key/History/target FLBK restano
esplicite. Per pausa lunga offline non segnalata da EA usare Manual: Automatic
può chiudere per disconnessione dopo 30 s.

Nuovo EXE isolato, hash, verifiche e gate ancora chiuso:
[RIE_STABILIZATION_REPORT](RIE_STABILIZATION_REPORT.md).
Le prove reali della nuova revisione seguono [DATASET_GUIDE](DATASET_GUIDE.md);
Driving Coach e Adaptive Learning non sono ancora avviati.

## Pausa e flashback

L'algoritmo v5 mantiene giro e riferimento durante una pausa verificata.
I giri con flashback restano esclusi dai riferimenti prestazionali; quando
target e campioni lo consentono, il ramo analitico viene ripristinato e le
porzioni coerenti restano utilizzabili per descrizione e diagnostica.
Nei v2 precedenti il target non era normalizzato: usare `reparse-udp` se i raw
sono presenti, producendo un report in una nuova destinazione. Il replay
normalizzato non inventa il target mancante. Catture originali immutate.
[Evidenze e limiti](RIE_PAUSE_FLASHBACK_HOTFIX_REPORT.md).

## Recorder e replay V2 — uso corrente

Aprire la Release v7.3, quindi Telemetry Recorder. In Manual usare
**Start recording** → guida → **Stop & Save** → **Saved** → **Export session report**.
La modalità predefinita per nuove preferenze è **Manual**, inizialmente inattiva;
le preferenze già salvate sono conservate, inclusa Automatic.

Il pannello offre **Disabled**, **Manual** e **Automatic**. Disabled esclude la
cattura su disco; Manual usa Start recording / Stop & Save senza riavviare
l'app. Automatic riconosce le sessioni osservate, chiude su `SEND`, cambio
identità/generazione o assenza prolungata dei dati e crea file nuovi.
Un'interruzione inferiore a **30 secondi** mantiene la stessa registrazione.
Una pausa esplicitamente osservata non viene interpretata come abbandono;
flashback conserva il file e applica il lifecycle analitico sopra descritto;
restart separa i file.
Con sorgenti prive di contesto di sessione identificabile usare Manual:
il recorder non inventa un'identità per poter avviare Automatic.

Selezione della modalità, cartella, limiti in MiB e canali raw/frame si salvano
con **Apply and save**. I limiti e i canali di una cattura già aperta restano
quelli iniziali; le modifiche valgono per la successiva. **Ctrl+Shift+R** ferma
una cattura attiva in qualsiasi modalità; da inattivo avvia solo in Manual.
È configurabile in Shortcuts con verifica dei conflitti.
Il pannello mostra REC, durata, byte, segmenti, giri, sorgente, avvisi ed errori.
Open folder apre la destinazione; Export session report esporta un report nuovo,
provvisorio se la registrazione è ancora in corso.

Stop & Save drena i dati accettati, esegue flush/sync, finalizza segmento e
manifest, verifica tutti i record con Replay ed esporta `.f1rie.run.json` e
`.f1rie.diagnostics.json`. Gli stati finali distinguono Saved · verified,
Saved · incomplete e Save error. Anche Exit normale finalizza e attende i
salvataggi. Ricezione, overlay, radar, RIE e riferimenti continuano con recorder
spento e durante il salvataggio: scrittura e verifica usano worker separati.

Conservare il file iniziale, tutte le parti `.partNNNNNN.f1rie`, il manifest
e i due sidecar diagnostici. Rotazione automatica 256 MiB/segmento, budget telemetrico
4 GiB. La soglia storica di 64 MiB resta nelle preferenze recorder; il servizio
v7.3 aggiunge una riserva storage prudente di 2 GiB e un budget globale default
20 GiB, configurabili separatamente. Nessuna eliminazione automatica.
Report/CSV/bundle occupano spazio aggiuntivo. Le opzioni si impostano in `Settings.recording` o
con `--recording-options <json>` nell'app; la CLI `record` accetta il JSON dopo
porta e durata. Profilo breve: `validation/recording-pilot-v2.json`.

Frame/header schema 2, framing binario invariato: v1 e v2 sono leggibili; i canali
storici mancanti restano assenti. Il manifest v2 lega ID, ordine, limiti, versione/
impronta eseguibile, configurazione, checksum e statistiche. Errori/spazio/parti
mancanti non sono una sessione completa. Un'interruzione conserva il prefisso
verificabile. I vecchi file non vengono migrati o riscritti automaticamente.

La finalizzazione e la completezza dell'acquisizione sono verifiche distinte:
un footer presente e verificato può dichiarare `complete: false` per perdite
della coda. Nel TT del 7 dicembre tutti i nove segmenti e il manifest sono
finalizzati, ma le 105 perdite restano dichiarate. Non correggere il flag per
farlo apparire completo. [Verifica della registrazione](RECORDER_INTEGRITY_TT_20261207.md).

I controlli del recorder devono mantenere la lettura dei file singoli con
header schema 1 o 2, anche senza manifest. L'identità segmentata nell'header
richiede invece il manifest per certificare una sessione completa. Apertura,
analisi e replay non migrano, riaprono in scrittura o eliminano le catture;
sorgente, sessione, timeline, età e canali assenti restano quelli registrati.
Le regressioni dedicate usano anche una fixture sintetica del writer precedente.

La CLI apre il file iniziale o il manifest e attraversa i segmenti. `seek_to_us`
usa l'indice degli inizi dei segmenti; seek non ricostruisce lo stato del motore
dal nulla e non certifica la scansione integrale. Per analisi cumulativa usare
rewind/prefisso. `reparse-udp` verifica il parser attuale sui raw con clock
simulato; `recover-udp-inputs` conserva i vecchi frame e ripristina solo gli input
EA abbinabili esattamente. Nessuno dei due ricrea Live binario o dati mai salvati.

`bundle <capture-or-manifest> <new-directory> [annotations.json]` esporta dati,
analisi, timeline/qualità/giri CSV, annotazioni e Markdown. History distingue
giri Provisional/Confirmed/Invalidated e revoca i risultati dipendenti. Swofty
LAP_TIMES/WORLD sono normalizzati solo con maschere valide; identità pista
ignota impedisce ancora i riferimenti. Nessun consiglio live.
Guida aggiornata: [DATASET_GUIDE](DATASET_GUIDE.md),
[validazione](RIE_VALIDATION.md), [report](RIE_FOUNDATION_HARDENING_REPORT.md).

Le sezioni successive conservano anche i dettagli operativi della prima versione;
i limiti senza rotazione e l'assenza del percorso LAP_TIMES descrivono quella
versione, superata dalle specifiche sopra.

## Audit, annotazioni e profili offline

Disponibili `prepare`, `timeline`, `evaluate`, `compare` e
`calibration-template`; `analyze` accetta facoltativamente un profilo JSON.
Comandi completi, build isolata, schema, split e batch:
[RIE_VALIDATION.md](RIE_VALIDATION.md). Stato reale/maturità:
[RIE_AUDIT.md](RIE_AUDIT.md); piano sessioni: [DATASET_GUIDE.md](DATASET_GUIDE.md).

Il formato binario rimane v1. Il payload Frame aggiunge l'opzionale
`missing_source_context` (default falso nei file precedenti); non è possibile
ricostruire retroattivamente interruzioni che i file vecchi non conservavano.
I report aggiungono versione algoritmo, ancore temporali, eventi del primo
motivo e contatori di allineamento; Config conserva il default 50.000 µs
tramite `max_alignment_us`. Timing del worker esportati separatamente dai
risultati deterministici. Vecchi report e catture non vengono riscritti.

## Avvio e acquisizione

Per registrare senza terminale aprire `Avvia-registrazione.cmd` e premere
**Start recording** nel pannello. Stop & Save consente un'altra registrazione
senza riavvio. Il gioco può restare aperto. Il launcher riporta in primo piano
l'app già aperta; non la termina e non riapre file precedenti in scrittura.
I nomi nuovi vengono creati nella cartella configurata, `exports` per default.

Il semplice doppio clic sull'EXE analizza i giri in memoria. `recording false`
significa che la scrittura non è attiva: la cattura può non essere stata avviata,
essere terminata o essersi fermata per errore. Da solo non certifica la
finalizzazione o la completezza dei file e non indica che l'analisi sia
disabilitata. La diagnostica ora mostra anche `Last rejected lap` e
`Last rejected UDP`, per distinguere esclusioni RIE ed errori del parser.

Compilare con `scripts/Build.ps1 -Test`. Il comando produce l'app e la CLI
`target/release/race-intelligence.exe`. Il nuovo motore gira su un thread dedicato;
gli overlay leggono gli snapshot precedenti come prima. Nessuna registrazione su
disco avviene finché non viene richiesta.

Per l'avvio esplicito via CLI resta compatibile il comando seguente. Il flag
`--record-telemetry` richiede intenzionalmente la cattura iniziale; non viene
più aggiunto dal launcher. Disabled mantiene la precedenza.

```powershell
New-Item -ItemType Directory -Force .\exports | Out-Null
.\target\release\f1-halo-telemetry.exe --record-telemetry .\exports\sessione-01.f1rie --intelligence-report .\exports\sessione-01.json
```

Chiudere l'app con Exit per drenare la coda e scrivere footer e report. Il report
contiene `analysis`, metadati della cattura e perdite della coda. La registrazione
include anche osservazioni Swofty realmente disponibili; l'assenza del cronometro
e della validità nel bridge corrente impedisce i riferimenti Swofty-only.
Nella modalità mista i frame Live non equivalgono ai frame EA: input non
allineabili restano assenti dai confronti, mentre il cronometro UDP si conserva.

Per acquisire senza overlay, per 600 secondi sulla porta 20777:

```powershell
.\target\release\race-intelligence.exe record .\exports\sessione-02.f1rie 600 20777
```

Non avviare due ricevitori sulla stessa porta. La CLI utilizza lo stesso receiver
e la medesima fusione dell'app. Il recorder richiede un nome nuovo, limita il
file a 256 MiB e non sovrascrive né elimina altre sessioni. Una cattura può
raggiungere il limite prima della fine di una gara lunga. Frequenza automatica,
compressione, rotazione e conservazione configurabile restano nella roadmap.

## Analisi e replay

```powershell
.\target\release\race-intelligence.exe analyze .\exports\sessione-01.f1rie .\exports\analisi-01.json
.\target\release\race-intelligence.exe replay .\exports\sessione-01.f1rie 2
```

`analyze` esegue il replay alla massima velocità e salva `analysis`, stato di
completezza e recupero. `replay` usa il clock registrato con moltiplicatore
0,1–100. I raw vengono verificati e saltati durante l'analisi: i moduli consumano
le osservazioni normalizzate registrate, non una seconda ricezione UDP.

L'API `Replay::next_frame` permette pausa e avanzamento di un frame per chiamata.
`rewind` riparte dall'inizio; `seek_to_us` posiziona il cursore. Dopo un seek,
l'analisi cumulativa richiede il ripasso del prefisso: non si può trasferire uno
stato appreso in un altro punto della timeline. Navigazione grafica per giro e
curva, loop di segmenti e replay negli overlay non sono ancora implementati.

## Leggere i risultati

Un riferimento richiede inizio e fine osservati, tempo finale confermato dal
giro successivo, copertura e continuità sufficienti, giro valido e assenza di box,
cautela o interruzioni. Il giro ancora in corso non compare fra quelli conclusi.
Le ragioni di scarto sono in `rejection_reasons`.

La distanza può ripetersi per quantizzazione mentre il cronometro avanza: si
conserva il primo tempo osservato a quella distanza. Al traguardo si attende
il passaggio della distanza e si rimuovono i campioni oltre il tempo ufficiale
confermato, verificando comunque la copertura residua. Una pausa con metadati
assenti conserva i giri conclusi; il descrittore mantiene l'identità appresa,
senza riempire i canali mancanti nei frame. Cambi noti separano i contesti;
auto o gomme mancanti durante la guida impediscono l'ammissione del giro.

La lunghezza EA della pista è espressa in metri interi, mentre `lapDistance`
è un float: è ammesso uno scarto inferiore a 1 m oltre la lunghezza nominale,
conservando la misura originale. Uno scarto maggiore o uguale a 1 m resta un
frame non valido. La cattura reale in prove libere riportava 4323,068359375 m
contro 4323 m nominali: la vecchia validazione fermava il recorder al traguardo.

Le pubblicazioni UDP e Mixed condividono il contesto dei giri solo con formato
EA noto e identica epoca, UID, generazione, timeline e vettura. La temporanea
assenza degli input Live non spezza più il cronometro UDP al traguardo. Le
sorgenti nei frame registrati restano originali e gli input Swofty non diventano
allineati ai frame EA. Passaggi a Swofty-only e cambi noti restano separati.
Queste regole appartengono alla revisione `rie-deterministic-3`.

Il confronto usa il miglior giro ammesso fra quelli conservati dello stesso
contesto. Il delta cumulativo è positivo se il giro è più lento. Il delta di
microsettore sottrae i tempi di percorrenza del segmento. Le tracce interpolano
soltanto fra campioni disponibili; un segmento non interamente coperto resta
assente. Il delta totale usa il cronometro ufficiale, quindi i microsettori
disponibili possono non sommare al totale.

`pace` contiene numerosità, media, mediana, MAD non scalata e deviazione standard
campionaria. Un singolo giro non produce deviazione standard. Statistiche e
riferimenti coprono al massimo gli ultimi 32 giri per contesto, negli ultimi
otto contesti; i conteggi omessi sono espliciti. Il limite corrente è 16.384
campioni per giro, ricampionati con passo minimo 5 m. I limiti sono modificabili
tramite `analysis::Config`, non dal pannello in questa versione.

La ricostruzione richiede almeno tre giri ammessi con coordinate. Conserva
mediana XYZ, supporto per punto, dispersione mediana e curvatura nel piano XZ.
Gli identificativi delle curve sono provvisori. Nessuna curva è automaticamente
equiparata alla numerazione ufficiale o alla mezzeria del circuito.

Carburante, setup, assistenze e condizioni complete non sono ancora verificati
nel contratto RIE. Non usare il delta come diagnosi causale. Il sistema non
produce percentuali di confidenza, punteggi di abilità o consigli fisici inventati.

L'ammissione dei nuovi giri RIE usa la validità osservata in Lap Data. La
riconciliazione di invalidazioni tardive con Session History resta da integrare;
il tracker TT precedente dell'HUD non è stato sostituito. Inoltre la velocità
proviene dallo Snapshot in km/h interi, anche quando Swofty disponeva di un float:
la conversione in m/s non aumenta la precisione della misura.

## Formato `.f1rie`, versione 1

Magic di otto byte: `46 31 52 49 45 00 01 00`. Seguono record con:

| Campo | Dimensione | Significato |
|---|---:|---|
| kind | 1 byte | 0 header JSON, 1 osservazione JSON, 2 raw UDP, 3 footer JSON |
| length | 4 byte LE | Lunghezza del payload, massimo 1 MiB |
| captured_us | 8 byte LE | Tempo monotono dall'inizio della cattura |
| checksum | 4 byte LE | FNV-1a su kind, timestamp LE e payload |
| payload | length | JSON UTF-8 o datagramma originale |

L'header include schema, versione app e ora Unix di creazione. Il footer include
conteggi, perdite, completezza ed eventuale errore. L'hash rileva corruzione
accidentale; non autentica il file. Il lettore limita l'importazione a 1 GiB,
verifica record e numeri e accetta solo un ultimo record troncato come recupero
parziale. Footer assente o cattura interrotta non diventano una cattura completa.
La libreria `serde_json` usa `float_roundtrip` per conservare i valori f64 nel
passaggio registrazione/replay. Per lo stesso flusso valido i report matematici
sono identici; metadati live e di recupero hanno scopi diversi.

I file contengono telemetria e restano locali. `.gitignore` esclude `.f1rie` e
i report JSON in `exports`; il pacchetto sorgente esclude le catture `.f1rie`.
Non esiste sincronizzazione cloud nel RIE.
