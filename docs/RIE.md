# Usare il nucleo deterministico RIE

## Avvio e acquisizione

Per registrare senza terminale, chiudere l'overlay con **Exit** e aprire
`Avvia-registrazione.cmd` nella cartella del progetto. Crea nomi univoci in
`exports` e avvia l'EXE con registrazione e report attivi. Il gioco può restare
aperto. Se l'overlay è già aperto, il launcher chiede di chiuderlo, senza
interromperlo o riavviarlo automaticamente.

Il semplice doppio clic sull'EXE analizza i giri in memoria; `recording false`
significa che la cattura su disco non è stata avviata. Non indica che l'analisi
sia disabilitata. La diagnostica ora mostra anche `Last rejected lap` e
`Last rejected UDP`, per distinguere esclusioni RIE ed errori del parser.

Compilare con `scripts/Build.ps1 -Test`. Il comando produce l'app e la CLI
`target/release/race-intelligence.exe`. Il nuovo motore gira su un thread dedicato;
gli overlay leggono gli snapshot precedenti come prima. Nessuna registrazione su
disco avviene finché non viene richiesta.

Con il gioco configurato per UDP, avviare:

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
