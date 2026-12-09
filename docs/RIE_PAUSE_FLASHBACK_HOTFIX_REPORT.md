# RIE — Pause & Flashback Lifecycle Hotfix

8 dicembre 2026. Algoritmo **`rie-deterministic-5`**, successore di v4.
Formato delle osservazioni **v2**, estensioni opzionali con default assente.
Nessuna migrazione o riscrittura delle catture precedenti.

## Conservazione e baseline reale

Prima delle modifiche sono stati inventariati con SHA-256, dimensioni e data UTC
**283 file** in `exports`, `artifacts` e `%LOCALAPPDATA%/F1HaloTelemetry`.
Gli export sono copiati integralmente, inclusi sottopercorsi: **109 file,
8.076.065.022 byte**, tutte le impronte delle copie corrispondenti. Sono state
conservate anche diagnostica, impostazioni, riferimenti e gli eseguibili iniziali.
Audit locale: `.cache/rie-pause-flashback-20261208/`, escluso da Git.

La cattura cercata è `sessione-1796721560028-6404-0.f1rie`, formato UDP 2026,
Monza `track_id=11`. Contiene **506.189 frame normalizzati e 560.327 datagrammi**.
Il replay v4 conferma footer e manifest completi, zero perdite dichiarate,
nessun segmento mancante/incompleto e nessuna coda troncata. Il suo intero
oggetto `analysis` è uguale al report live originale: **8 ammessi, 11 rifiutati**.

I tre `FLBK` sono effettivamente nei raw, non soltanto nel contatore cumulativo
dell'applicazione. Due appartengono al tentativo poi abbandonato, UID
`14859641578401522331`; il terzo al giro 5 della gara successiva, UID
`2303037545087669043`, con **13 giri programmati**, coerenti con il 25% indicato.
Non sono tre rewind nella stessa gara finale. Il file include anche la sessione
precedente; il totale 8/11 riguarda l'intera registrazione.

| Evento, tempo monotono dall'avvio | Clock nel FLBK | Frame / overall nel FLBK | Frame target | Clock target |
|---|---:|---|---:|---:|
| 717,000878 s | 37,375618 s | 2677 / 2677 | 2043 | 26,793243 s |
| 727,479355 s | 28,742258 s | 2156 / 2790 | 2042 | 26,841555 s |
| 1129,923887 s | 376,939392 s | 23215 / 23215 | 22464 | 364,406128 s |

## Cause accertate

**Pausa.** `adapter` pubblicava `driving=false` anche durante una pausa;
`Engine::ingest` lo trasformava immediatamente in `not_driving`, interrompendo
il collegamento con il campione precedente. In assenza di pacchetti durante
una pausa offline, il successivo intervallo di ricezione poteva inoltre
superare 250 ms e diventare `sample_gap`, anche se cronometri e posizione di
gioco erano continui. `Conditions.paused` esisteva nei v2, ma non governava
il lifecycle analitico. Una pausa non è tuttavia la spiegazione di ogni rifiuto.

**Flashback.** Il parser leggeva soltanto il codice `FLBK`, scartando i due
campi del punto di ripristino. Lo stato rilevava il ritorno di frame/clock con
overall crescente, azzerava i canali incompatibili e incrementava `timeline`.
Il confronto dell'intera identità nel RIE apriva quindi un nuovo contesto,
chiudeva il giro precedente senza tempo confermato e ripartiva a metà giro.
Anche i riferimenti di giri precedenti venivano separati in più contesti.

Nei raw di Monza il terzo restore ha già Lap Data a **364,450317 s**, prima
del ritorno dei metadati lenti che rendevano `on_track` nuovamente vero a
circa **364,955 s**. Scartare quell'intervallo in analisi creerebbe un buco pur
avendo i pacchetti disponibili. EA può anche usare lo stesso overall del FLBK
per il primo pacchetto ripristinato: il rollback del clock di quel pacchetto
precede l'incremento del contatore di timeline interno all'applicazione.

Restano rifiuti indipendenti e osservati: giro parziale, ingresso/uscita box,
bandiere, cambio condizioni/mescola, progressione invertita e conflitti History.
Non sono cancellati per migliorare il numero di giri ammessi.

## Riferimenti ufficiali

Verificati la [pagina EA, versione 11.0](https://forums.ea.com/blog/f1-games-game-info-hub-en/ea-sports%E2%84%A2-f1%C2%AE25-2026-season-pack-udp-specification/12187347),
le [strutture F1 25](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/5/F1%2025%20Telemetry%20Output%20Structures.txt)
e le [strutture Season Pack 2026](https://forums.ea.com/t5/s/tghpe58374/attachments/tghpe58374/f1-games-game-info-hub-en/61/8/2026%20Season%20Pack%20Telemetry%20Output%20Structures%20%281%29.txt).
Le due specifiche espongono frame ordinario, overall non riavvolto, timestamp
di sessione e target frame/tempo nell'evento FLBK. I flag `gamePaused` e
`networkPaused` sono documentati per il gioco in rete: non si presume che
descrivano ogni pausa offline. La sola assenza di UDP non prova una pausa.

## Correzioni e criteri di ammissione

Il parser conserva il target FLBK e ne valida il tempo finito/non negativo.
`Snapshot` conserva la relativa ricezione attraverso il reset da rewind,
senza riutilizzare i canali dinamici cancellati. Eventi diversi nello stesso
overall non fanno perdere il target; i reset di sessione lo eliminano.
L'adapter aggiunge soltanto campi osservati: pausa con sorgente/età, target,
frame EA di Lap Data e driver/result status con sorgente/frame/età propri.

Il RIE sospende la guida durante la pausa senza perdere giro o riferimento.
Alla ripresa controlla identità, clock del giro e di gioco, distanza, sorgente,
sequenza e posizione quando allineata. Il salto di tempo monotono è escluso
dal solo controllo dell'intervallo di guida se la continuità è verificata.
Per il silenzio offline l'evidenza è distinta: `FrozenGameClock`, con entrambi
i cronometri e progressione fisica coerenti, contro `GameSignal` esplicito.
Senza tali prove rimangono i rifiuti per discontinuità. Invalidità ufficiale,
perdite di coda, canali assenti e sessione cambiata non sono neutralizzati.

Dopo una pausa lunga i Lap Data possono tornare prima dei metadati scaduti.
I campioni veloci osservati vengono conservati usando l'identità già nota,
con `resume_context_pending`: l'ammissione rimane sospesa finché tornano
contesto, flag e condizioni prima conosciute. Anche un giro terminato nel
frattempo resta escluso fino alla riconferma. Contesto cambiato o non
riconfermato entro 5 s mantiene l'esclusione; altre pause non consumano questa
finestra di guida. Nessun campo mancante del Frame viene riempito. In Mixed
si accetta anche l'evidenza di pausa del bridge Swofty documentato, verificando
la ripresa sul clock UDP proprio. Le invalidazioni ufficiali e History
continuano ad applicarsi durante la sospensione dell'analisi di guida.

Il rewind resta nello stesso contesto base. Il rollback richiede un target
registrato, un ancoraggio ancora conservato entro le tolleranze esistenti e
una ripresa compatibile. Elimina soltanto il suffisso analitico abbandonato,
annulla anche eventuali completamenti oltre il traguardo e ripristina campioni,
condizioni e motivi al checkpoint. Riferimenti, statistiche, confronti e pista
si ricalcolano sul ramo mantenuto. History precedente al rewind non può
riconfermare un completamento abbandonato; serve una nuova osservazione.
Eventi tardivi non applicano un secondo rollback. Una parte già scartata dal
fallback conservativo non viene ricreata dall'arrivo tardivo di un evento.

Se il rewind attraversa anche un contesto incompatibile, per esempio una
mescola diversa, i completamenti del medesimo UID/epoca/generazione/vettura
che non sono dimostrabilmente precedenti al target vengono rimossi dalla
timeline analitica e conteggiati come omessi. Non si conservano riferimenti
di rami abbandonati in un altro contesto. La ricostruzione oltre quel confine
resta conservativa. Un FLBK osservato prima del primo campione di giro
esclude comunque il giro dal riferimento, anche senza un Lap già attivo.

Durante la breve riacquisizione dopo rewind si usano i Lap Data realmente
presenti se driver/result status concordano con sorgente e frame del clock.
La geometria nota della stessa sessione serve al tracciamento; i metadati
dinamici assenti rimangono assenti. La finestra è limitata a 5 s e non amplia
i limiti di continuità dei campioni. Senza target/copertura sufficienti il
giro interessato rimane `flashback_unresolved`.

| Campo del risultato | Significato |
|---|---|
| `official_game_validity` | Provisional / Confirmed / Invalidated da clock e History; indipendente dal flashback |
| `telemetry_integrity` | Coherent / Partial / Discontinuous; un flashback ricostruito non è da solo una perdita di dati |
| `performance_reference_eligible` | Alias esplicito dell'ammissione conservativa `eligible`; sempre falso con flashback |
| `descriptive_analysis_eligible` | Almeno una porzione con tre campioni coerenti; non certifica l'intero giro |
| `descriptive_segments` | Copertura distanza/tempo/campioni, separata a ogni vera discontinuità; nessuna interpolazione oltre il taglio |
| `pauses_present`, `pauses` | Evidenza, inizio/fine e verifica della ripresa |
| `flashbacks_present`, `flashbacks` | Presenza e numero di eventi sul giro; log per sessione con target e scarti analitici |

I giri con flashback sono esclusi da riferimento, passo e apprendimento della
pista, anche se ufficialmente validi e descrittivamente coerenti. La stessa
esclusione è il default per un futuro Adaptive Learning, qui non implementato.
Un giro con sola pausa può essere ammesso con tutti gli altri requisiti.
Contatori di acquisizione/qualità comprendono anche i rami raw abbandonati;
i campioni di giro, il passo e i riferimenti rappresentano il ramo analitico.

Non cambiano le soglie di guida: **250 ms, 50 m, allineamento 50 ms**.
Nessun nuovo I/O nei thread UDP/UI o nell'analisi: recorder e code restano
indipendenti. Nessuna modifica agli overlay, al Reference Lap TT del HUD,
alla configurazione o ai controlli recorder; nessuna nuova dipendenza.

Il ricalcolo raw mantiene anche i marker di perdita e assenza di contesto
registrati nelle osservazioni normalizzate. La presenza dei datagrammi non
dimostra che una perdita di coda sia stata riparata. Un test indipendente
conserva deliberatamente tutti i pacchetti, inserisce il marker e verifica
che il giro resti escluso. I conteggi dei marker non equivalgono al numero
di input persi nel footer.

## Risultati dei replay reali

Confrontati **12 file radice**, tutti leggibili, e tutte le **8 catture con raw**,
con eseguibili v4/v5 congelati e SHA-256 registrati. Ogni destinazione è nuova.
Risultati definitivi: `.cache/rie-pause-flashback-20261208/replay-completed/`;
`normalized-matrix.json`, `raw-matrix.json`, report individuali ed esiti CLI.
Nessun giro già ammesso da v4 è stato perso, in nessuno dei due percorsi.

Nella tabella i nomi hanno prefisso `sessione-` e suffisso `.f1rie`;
ogni coppia indica **ammessi/rifiutati**, prima → dopo.

| Cattura | Normalizzato v4 → v5 | Raw v4 → v5 | Completezza del file, invariata |
|---|---|---|---|
| `1796721560028-6404-0` | 8/11 → 8/8 | 8/11 → 8/8 | Completo |
| `1796724333869-6404-1` | 3/11 → 3/11 | 3/11 → 3/11 | Completo |
| `20261206-182923-392` | 0/0 → 0/0 | Nessun raw | Completo, vuoto |
| `20261206-183001-859` | 2/3 → 2/3 | 2/3 → 2/3 | Completo |
| `20261206-185737-570` | 0/0 → 0/0 | Nessun raw | Completo, vuoto |
| `20261206-194452-698` | 1/1 → 2/0 | 1/1 → 2/0 | Completo |
| `20261206-221600-056` | 0/0 → 0/0 | Nessun raw | Completo, vuoto |
| `20261206-221724-164` | 0/0 → 0/0 | Nessun raw | Completo, vuoto |
| `20261206-223928-550` | 3/1 → 3/1 | 3/1 → 3/1 | Incompleto |
| `20261206-230605-591` | 1/2 → 1/2 | 1/2 → 1/1 | Incompleto |
| `20261207-104549-890` | 0/3 → 0/3 | 0/2 → 0/2 | Incompleto |
| TT `20261207-225209-255` | 9/5 → 10/4 | 9/5 → 10/4 | Incompleto: 105 perdite dichiarate |

**Monza:** il ricalcolo raw supporta tutti e tre i restore. Il giro 5 della gara
finale è `Confirmed`, **83.959 ms**, **1.025 campioni**, `Coherent`, descrittivamente
utilizzabile e **escluso dai riferimenti prestazionali**. Non ha più i due
frammenti separati al rewind. I due rewind del tentativo abbandonato ricompongono
il prefisso ma non producono un giro completo: i rifiuti effettivi restano.
Il replay normalizzato storico, privo dei target, conserva tre fallback
`flashback_unresolved`. La riduzione 11 → 8 dei rifiuti è consolidamento dei
frammenti abbandonati, non tre nuove ammissioni.

**`230605`:** i raw rivelano un rollback del clock/header senza un target FLBK
utilizzabile. Il fallback conserva il giro interessato escluso e consolida due
frammenti in uno; non recupera un giro prestazionale.

**TT storico:** il report originale **9/5**, i **9 segmenti**, i
**2.184.395.099 byte** di segmenti, footer e diagnostica sono immutati. Il nuovo
**10/4** è soltanto una rivalutazione v5 separata. Il file rimane `complete=false`,
con 105 perdite, e non viene dichiarato riparato/completo. Le invalidazioni
ufficiali, il vero `sample_gap` e il `queue_loss` continuano a escludere i giri.

## Evidenza delle pause nei dati originali

I raw confermano clock sospesi, anziché un'interruzione durante la quale il
gioco continuava ad avanzare. Il driver resta `1` e result status `2`; UID e
numero giro non cambiano. Frame e overall avanzano entrambi di **uno** alla
ripresa. I dati seguenti provengono dai file originali copiati, non da fixture.

| Cattura / giro | Intervallo monotono | Avanzamento clock di gioco | Clock del giro | Distanza |
|---|---:|---:|---|---|
| `20261206-194452-698`, 2 | 8,382865 s | 17,136 ms | 54889 → 54906 ms | 3428,887 → 3430,179 m |
| TT `20261207-225209-255`, 10 | 155,548121 s | 16,907 ms | 5000 → 5016 ms | 437,723 → 439,211 m |
| Stesso TT, 2 | 10,141573 s | 17,075 ms | 7900 → 7916 ms | 702,163 → 703,675 m |

Il terzo caso dimostra una pausa, **ma non rende ammissibile il giro**:
al tempo monotono **326,346507 s** è registrato un distinto `queue_loss`.
Il replay normalizzato lo mantieneva già escluso; ora anche il ricalcolo raw
mantiene quel marker. Non si presume che i datagrammi abbiano riparato i 105
input persi dichiarati nel footer. Il report preliminare raw 11/3 nell'audit
è conservato come diagnostica e marcato **superseded**, non è il risultato finale.

I due recuperi ammissibili riguardano **91,386 s** nella cattura del 6 dicembre
e **81,752 s** nel TT. Il primo resta `Provisional`, come previsto dai criteri
precedenti quando manca la conferma History; il secondo è `Confirmed`.
Numero di campioni invariato, rispettivamente **1.062** e **1.016**: nessun
campione è stato inventato o aggiunto per cancellare il rifiuto.

## Test e compilazione Release

Verifiche finali sulla stessa impronta di **98 file** di codice/script/fixture,
senza variazioni fra controlli e binari. Toolchain Windows GNU e LLVM locali
prescritti da `scripts/Build.ps1`. Log ed esiti in
`.cache/rie-pause-flashback-20261208/verification-results.json` e `*-verified.log`.

| Verifica | Esito effettivo |
|---|---|
| `cargo fmt -- --check` | Passato |
| `cargo check --locked --all-targets` | Passato |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | Passato, zero warning |
| `cargo test --locked --features test-sources -- --test-threads=1` | **347 passati**, zero falliti/ignorati, suite seriale completa |
| `cargo build --release --locked --bins --examples` | Passato, cartella di target isolata |
| `cargo bench --locked --bench intelligence` | Passato: 593,4 ns/frame medi; p99 dei lotti 770,9 ns/frame; report con pista 111 µs |
| `cargo bench --locked --bench intelligence_allocations` | Passato: 37 allocazioni/reallocazioni per 801 frame; picco richiesto 168.995 byte; zero residui |
| `cargo bench --locked --bench recording` | Passato: rotazione 16 segmenti da 64 KiB; sessione sintetica lunga 19 segmenti; tutte le verifiche di integrità riuscite |
| `cargo bench --locked --bench parser` | Passato: 2 milioni di Car Telemetry, 47,12 ns/pacchetto |
| `git diff --check` | Passato |

Tre prove sintetiche dei controlli: richiesta Start **0,2–0,3 µs**, Stop
**0,3 µs**; Stop & Save con sync/verifica **13,765–14,979 ms**, sempre completo.
Sono misure del processo sintetico su cache/disco locale, non una garanzia di
latenza massima o FPS in gioco. Nessun I/O aggiunto al percorso UDP/UI.

I **35 test dedicati** coprono pause brevi/lunghe/ripetute, silenzio offline,
ripresa e metadati scaduti, traguardo durante la riconferma, contesto cambiato,
bandiere/invalidità ancora vincolanti, disconnessione reale, Mixed/Swofty,
flashback singoli/multipli/oltre il traguardo, History ufficialmente invalidante,
prefisso o target assente, eventi tardivi, campioni/statistiche senza duplicati,
copertura descrittiva separata e uguaglianza completa live/replay serializzato.
Sono inclusi il rewind attraverso contesti/mescole diversi e l'evento prima
del primo campione di giro.
Il test aggiuntivo raw prova quattro casi, inclusa una perdita durante la
riacquisizione da flashback: il rollback non può cancellarne il marker.
Restano passati i test esistenti di recorder, shutdown, rotazione, errori,
HUD/input/UDP, Swofty, riferimenti TT e validazione.

Il primo tentativo nella directory standard ha trovato occupato
`target/release/f1-halo-telemetry.exe`, PID 6404. **L'app non è stata terminata**:
la Release finale è in `.cache/rie-pause-flashback-20261208/build/release/`.
Prima di usarla occorre chiudere normalmente la vecchia app e avviare da qui
i binari aggiornati, senza mescolare eseguibili di revisioni diverse.

SHA-256 finali:

- `f1-halo-telemetry.exe`: `D9B4BA9BB109FEFF5E4F8938861CF3B89B3B8B03AC449611B1E4187073BAF1E0`
- `race-intelligence.exe`: `39A0EFDFCADCEA9400E43742B54CF82D1B99BF876BDAD1BDD4D06FA8C90607F5`

## Limiti e validazione in pista

- I v1/v2 precedenti non contengono il target FLBK né l'attività Lap Data
  normalizzata aggiunti ora. Il replay normalizzato rimane conservativo quando
  tali informazioni servono; il ricalcolo raw può usarle solo se sono nei
  datagrammi realmente conservati. Il prefisso assente o espulso dai limiti
  di memoria non viene ricreato. Contatori di storico omesso non consentono
  di rivalutare giri non più conservati in memoria.
- Un flag di pausa ancora attivo con clock/progressione incompatibili, un
  cambio sessione o una ripresa non verificabile mantengono l'esclusione.
  I contatori di qualità continuano a mostrare le interruzioni della ricezione
  nel clock reale, comprese le pause: non sono automaticamente perdite di guida.
- `Coherent` descrive clock/progressione della porzione analitica; canali
  fisici opzionali possono essere assenti. `descriptive_analysis_eligible`
  non certifica l'intero giro. Il giro corrente non concluso resta fuori da
  statistiche e riferimenti, come prima.
- I limiti dei contesti e l'ordine dei giri cambiano quando si eliminano i
  frammenti abbandonati: annotazioni v4 basate su quegli indici richiedono
  revisione indipendente, non una migrazione automatica. Gli originali restano
  leggibili e immutati. `recover-udp-inputs` conserva le osservazioni storiche;
  non equivale al ricalcolo completo `reparse-udp`.
- Replay reali e test sintetici non dimostrano FPS in F1 25, precisione di un
  coach o comportamento di tutte le build Swofty. Serve una nuova prova in
  gioco con la Release v5; non è stata simulata o dichiarata già effettuata.

Procedura breve, offline e con tutti i file precedenti conservati:

1. Chiudere normalmente l'app attuale, usando Stop & Save se registra.
   Avviare la nuova Release dalla cartella indicata sotto, con directory di
   lavoro del repository; scegliere Manual e una nuova destinazione di prova,
   con raw UDP e frame normalizzati abilitati e budget sufficiente.
2. Registrare un giro pulito, poi pause di 2 s e 60 s, pause ripetute e una
   vicino al traguardo. Annotare inizio/fine, tempo ufficiale e History.
   Atteso: continuità verificata, riferimento mantenuto, nessuna ammissione
   anticipata mentre il contesto si riconferma.
3. In una nuova cattura provare un flashback nel giro, due nello stesso giro
   e uno oltre il traguardo. Completare il giro e il passaggio di conferma;
   ripetere con invalidazione ufficiale. Attesi ramo unico, nessun tempo
   duplicato, descrizione coerente quando ricostruibile e riferimento escluso.
4. Provare una vera interruzione UDP mentre il clock del gioco continua
   (se presente, interrompere soltanto il relay documentato). Deve restare
   distinta da una pausa e non cancellare i marker di perdita.
5. Stop & Save, chiusura normale, poi `analyze` in una nuova destinazione.
   Confrontare `analysis` live/replay sui medesimi Frame, tempi ufficiali,
   classificazioni, checksum/footer/manifest e diagnostica. Per una verifica
   del parser usare separatamente `reparse-udp`, conservando entrambi i report.
