# Architettura e scelte native

## Recorder e storage — RIE v7.3, 11 dicembre 2026

Il servizio recorder mantiene lo stato autorevole e un journal bounded dei
comandi. UI e hotkey inviano comandi con ID, origine e Capture ID attraverso
la coda esistente; Stop non dipende dalla modalità Manual o dall'arrivo di UDP.
Stop esplicito sospende Automatic sulla SessionKey corrente. Il blocco si
conserva su pausa/fallback/riconnessione del provider e si libera per una nuova
sessione o epoca valida. Starting e chiusura impediscono operazioni concorrenti;
Saved segue drain, sync, finalizzazione e verifica Replay.

Un worker storage distinto mantiene catalogo e protezioni, aggiorna il ledger
globale e gestisce anteprime/cleanup manuale. Il writer controlla il ledger
senza scansioni nel percorso dei record. La lease copre anche verifica e
sidecar, serializzando mutazioni e cleanup. Quest'ultimo rivalida protezioni,
metadati e identità, blocca directory e file e verifica Replay prima della
rimozione per handle. Nessuna retention automatica e nessuna nuova dipendenza.

Parser, fusione, ammissione dei giri, schema 2 e rendering Direct2D restano nei
confini precedenti. L'unico cambio in `analysis.rs` è la versione algoritmo.
[Politiche e limiti storage](STORAGE_MANAGEMENT.md),
[report ed evidenze](RIE_V7_3_RECORDER_STORAGE_REPORT.md).

## SDK 10 nella vista legacy — RIE v7.2

Il mapping Live esistente mantiene envelope1,17888 byte e32 vetture. Il corpo
Session all'offset 40 porta versione 10 ma conserva il layout C verificato delle
versioni7/9. Non viene invocata la nuova API wide64 e non serve un adapter del
mapping. Nessuna variazione alla fusione o ai worker RIE/recorder.
Incompatible rilascia il mapping e riapre dopo 10 s; i retry temporanei restano
a1 s. `retry_in_us` rende osservabile il backoff senza I/O o attese nel polling.
[Evidenze reali e contratto](RIE_V7_2_SDK_COMPATIBILITY_REPORT.md).

## Hotfix RIE v7.1 — 10 dicembre 2026

La revisione `rie-deterministic-7.1` conserva i confini UDP, normalizzazione,
RIE, recorder e Direct2D. Il reader accetta il layout Live SDK verificato fino
alla versione interna 9, mantenendo dimensioni e indici rigorosi. Diagnostica
a dimensione fissa, quattro tentativi seqlock, riapertura con backoff di 1 s e
rilascio Stale dopo il budget esistente di 500 ms rendono osservabili i rifiuti.
Nessun log per frame o I/O diagnostico sul polling.

Un reset dei contatori con target FLBK fresco e compatibile conserva sessione
e target per il rollback RIE. Senza evidenza sufficiente resta il confine
conservativo, ora esplicitamente UnclassifiedCounterReset. Export e job di
finalizzazione sono associati a Capture ID e percorso; nessun fallback implicito
alla precedente registrazione. Identità recorder/analisi/esportatore restano
fuori da `analysis`. Fingerprint EXE calcolata una sola volta prima dei worker.
Contratti, misure e limiti: [report v7.1](RIE_V7_1_HOTFIX_REPORT.md).

## RIE v7 — 10 dicembre 2026

La revisione `rie-deterministic-7` conserva parser, normalizzazione, analisi e
Direct2D separati. `SourceManager` espone stati analitici distinti da quelli HUD:
Waiting, EaActive, MixedCompatible, EaPaused, EaTemporarilyUnavailable,
SourceTransitionPending, SwoftyActive, SwoftyLimited e SessionEnded. Il silenzio
EA conserva il dominio precedente. Il comando **Reset acquisition**, disponibile
quando il recorder è fermo, riusa il reset sincrono del receiver, incrementa
`source_epoch` e rende osservabile il nuovo contesto senza riavviare l'app.

L'identità Mixed richiede il giocatore Live documentato e il nome locale EA
unico fra i soli `active_cars`, oltre ai predicati esistenti di freschezza,
sessione e progressione. Slot, UID, frame e clock dei provider restano distinti.
Le copie EA continuano a fornire gli input allineati al cronometro EA.
Tentativi, successi, rifiuti, coppie consecutive nuove/ripetute ed evidenza
dell'ultimo abbinamento hanno memoria limitata; non misurano indipendenza statistica.

Sul worker RIE, `analysis/boundary.rs` conserva un solo prefisso osservato quando
i gruppi Swofty aggiornano traguardo e timer in tick distinti. Riusa i limiti
esistenti di 250 ms e 25 m: scadenza, perdita, cambio contesto o clock assente
restano conservativi. Invalidità e box osservati durante l'attesa non spariscono.
Nessun frame registrato viene riscritto. La preparazione negativa prima della
prima partenza cronometrata non diventa un giro prestazionale.

`metadata.rs` allega campo, valori e stamp disponibili ai rifiuti; il rollback
supportato riusa la riacquisizione metadati già prevista per la pausa, entro 5 s.
I frame mancanti restano mancanti e i giri Flashback esclusi. `capabilities.rs`
osserva 36 campi o gruppi atomici, con contatori e ultimo stamp a dimensione
fissa. Report, episodi (128 per contesto) e confini (128 per contesto) vengono
costruiti fuori dai thread UI/UDP. I gruppi non dimostrano i campi opzionali.

`CaptureContent` distingue Empty, RawOnly e AnalyticalFrames indipendentemente
da `complete` e dalla validità dei giri. Il nuovo campo manifest è opzionale in
lettura; i file storici restano immutati. Il recorder mostra progresso e numero
esatto di frame salvati, conservando errori e avvisi disco prioritari.
Contratti, misure e limiti: [report v7](RIE_V7_STABILIZATION_REPORT.md).

## Separazione HUD e dominio RIE v6 — 9 dicembre 2026

`SourceManager::snapshots` produce snapshot HUD, snapshot analitico e flag di
nuova osservazione analitica. Una sessione EA osservata resta autorevole durante
il fallback HUD a Live. Nel misto compatibile conserva arricchimenti Live, copie
UDP originali e attività Lap EA; UID e clock rimangono EA. Silenzio e pausa non
autorizzano a cucire il dominio indipendente Swofty. Fine EA, nuova identità
osservata o reset della sorgente consentono il confine successivo.

`udp::publish` pubblica soltanto il primo snapshot agli overlay e inoltra il
secondo al worker RIE. Poll Live senza nuovi dati EA aggiorna lifecycle e
diagnostica, senza analizzare/registrare un frame EA scaduto. Invalidazioni del
parser rimangono osservazioni analitiche. Le code restano limitate; perdite di
soli aggiornamenti diagnostici non sono perdite di misure fisiche.

`intelligence::acquisition` distingue contatori cumulativi per epoca da finestre
campionate per cattura. Baseline/finale/delta sono congelati alla chiusura;
baseline assente o reset non producono delta fittizi. I/O sul recorder worker
controllato, evidenze e normalizzazione sul RIE, rendering indipendente.
[Report e limiti di validazione](RIE_STABILIZATION_REPORT.md).

## Lifecycle analitico v5 — 8 dicembre 2026

Pausa e rewind sono gestiti da `intelligence::analysis::lifecycle`, sul worker
RIE, con lo stesso stato e le stesse osservazioni nel replay. Il parser conserva
il target FLBK documentato; l'adapter lo espone come estensione v2 opzionale,
insieme a pausa e attività Lap Data con provenienza temporale. Il contatore
di timeline non separa più da solo una sessione analitica: consente il rollback
verificato del ramo conservato. Sessione, sorgente, vettura e metadati
incompatibili continuano a separare i contesti. Il recorder conserva tutti
i rami originali e non riceve operazioni di cancellazione dal RIE.
I report distinguono validità ufficiale, integrità, uso prestazionale e porzioni
descrittive. I giri con flashback non alimentano riferimenti o geometria.
[Analisi e verifiche](RIE_PAUSE_FLASHBACK_HOTFIX_REPORT.md).

## Controlli recorder e lifecycle — 8 dicembre 2026

Il percorso nativo usa `Worker::start_controlled`: il worker RIE continua a
normalizzare/analizzare; inoltra dati a una coda recorder limitata da 512
elementi con `try_send`. Scrittura, rotazione, spazio e sync sono sul worker
recorder; verifica Replay e report su job di salvataggio separati, al massimo
due in volo. Nessun I/O recorder nei thread UI/UDP/RIE del percorso controllato.
Le API precedenti rimangono disponibili per catture/strumenti compatibili.

Comandi UI su coda limitata, non bloccanti; un producer viene contato prima
di leggere il flag attivo. Stop disabilita l'ammissione e drena anche i producer
già in volo prima di chiudere. Le perdite recorder e quelle RIE successive
all'avvio sono conservate nel footer; quelle precedenti non appartengono alla
nuova cattura. L'analisi per-file parte da zero e non incorpora il prefisso live.
Un salvataggio precedente non sovrascrive lo stato della cattura successiva.

Il lifecycle segue identità/epoca/generazione osservate, senza equiparare i clock
Live/EA. `SEND` accettato è latched nello Snapshot; SSTA, nuova identità e reset
lo azzerano. Pausa e flashback non chiudono la cattura. Timeout disconnessione
30 s; una pausa nota richiede ripresa, fine esplicita, nuova sessione o chiusura
normale. Le impostazioni storiche diventano Manual inattivo; nessun flag di
attività viene persistito. [Uso](RIE.md), [verifiche](PROJECT_STATUS.md).

## Foundation hardening v4 — 7 dicembre 2026

Il confine resta parser/stato → Snapshot → adapter/Frame → worker RIE. Il
renderer non legge recorder o dati di analisi. Le copie UDP originali di input
e Status sopravvivono alla fusione HUD; il RIE usa il dominio EA per il clock
EA e conserva assenze/provenienza Live. Buffer limitato a 64 stamp dello stesso
frame/sorgente; tolleranze invariate.

History completa entra nel Frame v2 e riconcilia giri già conclusi. Reference,
statistiche, microsettori e geometria derivano dai giri attualmente ammessi.
Stato/identità separano flashback e riavvii. Il worker scrive segmenti `.f1rie`,
manifest sostituito atomicamente e `.f1rie.run.json` alla chiusura. Rotazione,
hash incrementale, spazio, flush e sync non passano dai thread UDP/UI. Le code
restano limitate e non bloccanti nel produttore; il sync finale è distinto dai
timing per campione. Replay continuo e bundle sono consumatori offline.
La CLI raw esercita il parser; il replay normalizzato mantiene il suo significato
storico. [Contratto](DATA_REQUIREMENTS.md), [verifiche](RIE_FOUNDATION_HARDENING_REPORT.md).

## Gateway UDP locale

`f1-telemetry-gateway` è un processo autonomo: riceve datagrammi locali su una
porta e inoltra copie byte per byte alle destinazioni di `gateway.json`.
Non dipende dallo stato Halo/RIE e non interpreta i pacchetti. Gli invii non
bloccanti hanno socket separati, così gli errori di una destinazione non
interrompono le altre né il socket di ingresso. Le app mantengono parsing,
sessioni, scadenze e registrazione. Nessun nuovo lavoro su thread UI/UDP/RIE.
[Configurazione e limiti](GATEWAY.md).

## Audit e validazione del nucleo RIE

Il produttore associa a ciascuno snapshot il conteggio delle perdite precedenti
all'accodamento; la discontinuità viene applicata nel corretto ordine. Il worker
conserva nel successivo frame normalizzato l'eventuale interruzione per contesto
assente e segnala frame non registrabili con cattura incompleta. Anche creazione,
header e flush iniziale del recorder sono sul worker RIE; soltanto l'avvio usa
un handshake per propagare errori. Nessun nuovo recorder I/O nel loop UI/UDP.

`intelligence::validation` è un consumatore offline dello stesso motore:
annotazioni legate alla cattura, timeline CSV, valutazione dei motivi esistenti,
profili espliciti e confronto revisioni. Le osservazioni manuali di errori di
guida restano separate dalle decisioni deterministiche. La diagnostica Win32
esistente legge conteggi e timing, senza generare accuracy/confidenza artificiale.
[Report](RIE_AUDIT.md), [procedura](RIE_VALIDATION.md), [esiti](PROJECT_STATUS.md).

## Motore multi-sorgente

Il worker in `udp` ora coordina ricezione EA e lettori Swofty in sola lettura.
`telemetry::sources` valida ABI e seqlock, conserva uno snapshot Live normalizzato
per ogni frame e lo combina con lo stato UDP senza modificare il parser esistente.
Ogni gruppo mantiene la propria validità; le temperature UDP conservano un
timestamp separato dagli input Live. Gli overlay leggono sempre `Snapshot`.
Demo continua a escludere tutte le sorgenti reali. Il catalogo dei file ERS
viene caricato da un job dedicato, al massimo uno in volo. Il receiver accetta
il risultato soltanto per epoca/sessione/riavvio corrispondenti, senza attendere
scansione e decompressione dei file del gioco.

## Race Intelligence deterministica

`intelligence` riceve copie tramite una coda limitata con `try_send`; il receiver
non attende il recorder o gli algoritmi. Il worker normalizza osservazioni
versionate, conserva raw UDP solo su richiesta e gestisce giri, confronto
spaziale, statistiche robuste e geometria sperimentale. Gli overlay esistenti
continuano a usare lo stesso Snapshot; la diagnostica legge un riepilogo breve.
Il replay alimenta lo stesso motore senza UDP, finestre o gioco.
[Progetto tecnico](RIE_DESIGN.md), [formato e uso](RIE.md),
[stato e limiti della verifica](PROJECT_STATUS.md).

## Disponibilità delle sorgenti

Il feed ufficiale non esporta validità per campo, pausa o UID EA. Per questo
l'addon abilita il feed e pubblica anche copie delle strutture Live pubbliche,
incluse maschere `have`, lifecycle e HUD visibility. Nessun accesso al processo
viene aggiunto nel ricevitore o nell'addon. La fusione del giocatore richiede
nome univoco e contesto concordante, senza equiparare gli indici vehicle/UDP.
[ABI, flusso, priorità, limiti e misure](SWOFTY.md).

## Separazione del lavoro

Il radar è il terzo overlay Win32/Direct2D e condivide dispositivi, timer,
Edit Mode e persistenza degli altri HUD. `hud::dimensions` fornisce il canvas
di ciascuna finestra. La pagina Radar usa gli stessi controlli del pannello;
la navigazione responsive calcola le righe dal numero effettivo di pagine.

I nomi curva sono la quarta finestra, con pagina Corners e layout persistente
`turns`. Riusa gli stessi dispositivi, Edit Mode e toggle generale. Le zone
di ingresso/uscita e i nomi restano offline in `telemetry::turns`;
`Snapshot::current_corner` applica le stesse verifiche del numero curva e
mantiene la curva precedente nei raccordi fino a 300 m, anche attraverso il traguardo,
fino all'ingresso della successiva. La superficie trasparente viene svuotata sui
rettilinei più lunghi o con dati scaduti. La maschera di aggiornamento e il timer
includono la scadenza della distanza. Dettagli: [overlay curve](TURNS.md).

`telemetry::radar` proietta Motion nello spazio locale del giocatore, filtra
gli slot tramite Lap Data e restituisce contatti solo con dati recenti e guida
attiva. Un tracker di prossimità con isteresi e cooldown genera richieste
audio; `audio::RadarAudio` le invia su un canale limitato a un worker WinMM.
La sintesi PCM include volume e inviluppo: nessuna modifica al mixer globale.
Quando i dati mancano, l'overlay è nascosto o si entra in Edit, la coda non
riproduce nuovi avvisi. Il suono già iniziato dura al massimo 100 ms.

`telemetry/protocol` legge buffer binari senza Windows o renderer. `telemetry/state`
gestisce sequenza, sessioni e timestamp separati. `udp` riceve su un thread
dedicato con buffer fisso da 65535 byte, timeout socket e retry del bind.
La sorgente Demo è selezionata tramite un comando e sostituisce esplicitamente
la sorgente UDP, svuotando lo stato precedente.
Ogni cambio sorgente incrementa un'epoca e svuota subito lo snapshot condiviso:
un aggiornamento ancora in volo della sorgente precedente viene scartato.

`game_data` individua l'installazione e legge soltanto indici ERPK e risorse BXML
di handling. La decompressione Zstandard è in Rust tramite `ruzstd`; dimensioni,
offset e finestra sono limitati prima di allocare. Il catalogo nominale resta sul
thread ricezione, si rinnova per sessione e fornisce un valore Copy allo snapshot.
Non vengono aperti handle con accesso alla memoria del processo di gioco.

Lo snapshot è una struttura Copy dentro un `RwLock`. Il writer copia lo stato
e segnala un evento Win32. Il renderer usa esclusivamente `try_read`: se il lock
non è disponibile conserva la copia precedente e ne verifica comunque la
scadenza. Non attende mai la ricezione né un lock del thread UDP. Questa scelta
mantiene il passaggio tra thread in codice Rust sicuro senza una nuova dipendenza
o un buffer lock-free scritto con unsafe. La contesa riguarda soltanto la copia
di una struttura piccola; le misure locali sono nel documento di verifica.

Session History viene filtrato con `carIdx == playerCarIndex`. Il parser scorre
al massimo 100 record, esclude il giro parziale finale e conserva soltanto il
tempo dell'ultimo giro valido completato e il miglior tempo valido precedente.
Il confronto storico rimane nel modello dati. Gli HUD usano invece il distacco
live posteriore di Lap Data: cercano la posizione di classifica successiva in
tutti i 24 slot e leggono da quella vettura l'intervallo rispetto a chi precede.
Il distacco usa millisecondi interi, senza stime da distanza o velocità, e ha un
timestamp separato con scadenza a 500 ms. Nessun inseguitore attivo e guida
inattiva producono `--`. Reset, cambio sorgente/sessione e flashback svuotano
anche questi campi. La diagnostica esporta `gap_behind_ms`.

Per la zona sinistra di Shift, Lap Data conserva inoltre le identità delle due
auto adiacenti in classifica e il delta anteriore della vettura locale. Questi
dati sono separati dal distacco posteriore usato dagli altri modelli. Il thread
ricezione confronta intervalli della stessa auto su finestre di almeno un
secondo, sia nel tempo di gioco sia nei timestamp di ricezione, con una soglia
di 50 ms. Campioni duplicati o riordinati non aggiornano lo storico; tempo
fermo, intervalli fra campioni superiori a 500 ms, auto diversa, dato assente o
non valido e guida inattiva azzerano l'andamento. Il renderer legge soltanto
valori già calcolati e ne verifica la scadenza a 500 ms.

## Rendering e composizione

Gli avvisi Shift sono calcolati sul thread UDP da `telemetry/alerts` e copiati
nello snapshot come valori temporizzati. Si conservano separatamente bandiere
locali, SC/VSC, penalità, warning ed eventi rossa/scacchi; viene mostrato il
messaggio valido di priorità maggiore. I cambi di stato avviano cinque secondi
di visibilità massima; ricevere lo stesso stato non rinnova il timer.
La cessazione o scadenza del dato sorgente invalida il messaggio. Gli aumenti
dei contatori richiedono un campione precedente entro 500 ms; nessuna differenza
viene calcolata da dati assenti. Le notifiche ignorano inoltre campioni già
vecchi nel tempo di gioco rispetto all'header più recente. Pausa, spettatore,
garage, reset e cambi timeline azzerano gli avvisi.

Il renderer aggiunge soltanto il banner Shift nella fascia libera sotto il
quadrante e lascia il precedente stato di connessione nella sua posizione.
La maschera di aggiornamento include il tipo di avviso attivo; il timer UI
si sveglia alla scadenza del messaggio o della Session da cui dipende.
Gli eventi rossa/scacchi si deduplicano per tipo e frame anche se un diverso
evento occupa lo stesso frame, senza cambiare i dati dei modelli precedenti.

Il mini HUD pneumatici usa `assets/tyre-car-transparent.png`, incorporato
nell'eseguibile. Il fondo trasparente lascia visibile soltanto il fondo uniforme
del pannello; `assets/tyre-car.png` conserva l'immagine originale.
Windows Imaging Component decodifica il PNG in BGRA premoltiplicato una volta
per device. Direct2D riutilizza la bitmap, conserva le proporzioni verticali
e la ricrea insieme alle altre risorse grafiche dopo un reset.

`HaloModel` seleziona Modern, Shift o f1 tv sullo stesso canvas
1000 × 300. Shift riusa direttamente `Modern::draw_frame` per il materiale,
il bordo e l'arco superiore, senza modificare il renderer Modern originale.
I riquadri dedicati hanno gli stessi limiti angolari esterni, da 12° a 28°
su entrambi i lati del centro: due colonne AHEAD/BEHIND a sinistra e tre
ERS/Straight/Fuel a destra. Le tre righe sono a profondità uguali; testi e
angoli arrotondati seguono la stessa circonferenza da 710 unità di Modern.
I pedali sono compatti e speculari e rientrano nella fascia. La marcia centrale
è ingrandita e sotto mostra soltanto le due velocità in km/h e mph; ERS e
modalità restano esclusivamente nella colonna destra. Gli mph derivano dal
medesimo `speed_kmh` dividendo per 1.609344; nessun dato aggiuntivo o valore
predefinito viene introdotto. Il numero RPM è omesso. I 15 segmenti di Shift
usano `rpm / max_rpm`, così la tacca gialla 10k corrisponde esattamente a
10.000 RPM sulla stessa scala. Senza limite valido rimangono i bit LED del
gioco e la tacca è omessa. Dalla soglia fissa di 12.500 RPM, nelle
marce 1–8, marcia e anello alternano il rosso ogni 100 ms con una fase comune
basata su `Instant`; la tacca gialla resta leggibile anche durante il lampeggio.
Gli aggiornamenti usano il normale ciclo di rendering della telemetria.
I valori riusano i filtri a 500 ms e
gli helper comuni per percentuale ERS, modalità, stato/distanza SM e segno Fuel.
In assenza di capacità ERS si mostrano i MJ ricevuti, senza ricavarla dal limite
di recupero per giro. Le sottolineature di attenzione sono statiche e locali;
nessun avviso temporaneo aggiuntivo. Geometrie e curve sono in cache.
Modern usa una fascia continua con estremità curve e un gradiente Direct2D;
il brush viene creato con la superficie e riutilizzato, compresi i reset del
device. Geometrie e arco RPM restano in cache. Il quadrante condiviso viene
scalato intorno allo stesso centro, mentre Fuel e indicatori laterali usano una
disposizione integrata. La logica live di ERS, Fuel e Straight Mode è comune a
tutti i modelli. Il cambio di modello conserva layout e profili nominati.

Un device Direct3D 11 hardware con BGRA support è condiviso dalle due superfici.
Ogni HUD ha una swap chain composition BGRA8, due buffer, alpha premoltiplicato,
flip sequential e latenza massima di coda 1. Direct2D disegna direttamente sul
backbuffer DXGI; DirectWrite gestisce il testo con antialias grayscale adatto
alla trasparenza. DirectComposition collega la superficie all'HWND. L'opacità
viene applicata soltanto alle primitive di fondo e al brush del materiale Modern;
testo, bitmap auto, contorni e indicatori mantengono la propria opacità.
Non viene usato `UpdateLayeredWindow` né un upload CPU del framebuffer.
Nel pannello **Background %** accetta 0–100; nel JSON `Layout.opacity` resta un
valore 0.00–1.00. Applicare un campo invariato conserva la precisione originale,
anche se la percentuale visualizzata è arrotondata.

Le righe sinistre SM e delta usano `TextCurve`, campionata dalla stessa geometria
circolare o Bézier del modello. I glifi sono posizionati per lunghezza d'arco e
ruotati sulla tangente locale. Gli avanzamenti dei caratteri DirectWrite sono
misurati alla creazione del device; il rendering riusa questi valori e i buffer
di testo sullo stack. I valori lunghi vengono ridotti per rientrare nella curva.

Geometria Halo, segmenti curvi, formati testo e brush vengono creati una volta.
Il testo variabile viene formattato in buffer sullo stack. Il brush viene
riutilizzato cambiandone il colore. Gli oggetti COM vivono soltanto sul thread UI.
In caso di errore grafico vengono rilasciati i riferimenti ai backbuffer e
ricreate tutte le risorse; il loop esegue retry con backoff, non un ciclo pieno.

`Present(0)` consegna i frame al compositore DWM. Il pacing dell'app usa un timer
waitable ad alta risoluzione e scadenze assolute; evita due attese vsync seriali
per i due HUD. La frequenza configurata è un limite. Senza nuovi dati o modifiche
di stato il renderer non disegna; il message loop attende eventi, input o scadenze.
La modalità adattiva legge il refresh del monitor Halo e ne conserva il valore
fino a uno spostamento o cambio display, evitando query monitor per frame.

Riferimenti Microsoft:

- [CreateSwapChainForComposition](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/nf-dxgi1_2-idxgifactory2-createswapchainforcomposition)
- [Composizione senza copie di framebuffer CPU](https://learn.microsoft.com/en-us/archive/msdn-magazine/2014/june/windows-with-c-high-performance-window-layering-using-the-windows-composition-engine)
- [Extended window styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles)

## Input, focus e pannello

Race Mode usa WS_EX_LAYERED, WS_EX_TRANSPARENT, WS_EX_NOACTIVATE,
WS_EX_TOOLWINDOW e WS_EX_NOREDIRECTIONBITMAP. `SetLayeredWindowAttributes`
imposta l'alpha globale a 255 per il comportamento input Win32; i pixel e
l'opacità effettiva restano su DirectComposition. Edit Mode rende gli HUD
interattivi e individuabili nella navigazione tra finestre. Non installa hook
globali: le due scorciatoie usano RegisterHotKey. La registrazione è transazionale:
un conflitto conserva entrambe le combinazioni precedenti. Il comando globale di
visibilità applica un filtro ai layout senza sovrascrivere le preferenze salvate;
quando il filtro nasconde gli HUD non vengono effettuati draw o Present.

`input/rear_view` legge stick destro, touchpad DualSense e Share DualShock 4
tramite Raw Input HID USB/Bluetooth, con fallback XInput per Xbox e i pad
virtuali Steam Input. Il pannello registra joystick/gamepad con INPUTSINK e
DEVNOTIFY: l'input del gioco non viene consumato. I report vengono letti durante
WM_INPUT, prima di DefWindowProc; vengono accettati soltanto vendor/prodotto Sony
e formati di lunghezza nota. La coda UI conserva assi, pulsante, ammissibilità
del clic e identificatore dispositivo,
senza riferimenti ai buffer Windows. La rimozione invalida subito il campione.

La pressione verso il basso, a destra o a sinistra si attiva al 55% e si rilascia
al 35%, evitando sfarfallii vicino alla soglia. Il filtro usa il massimo fra il
valore assoluto orizzontale e il valore verso il basso: resta attivo nei passaggi
diagonali fra retro e lati. Un campione HID scade dopo 500 ms; input assente,
telemetria scaduta, pausa, perdita del focus, Demo ed Edit ripristinano la
visibilità. Il focus verifica soltanto nome e percorso del processo F1_25.exe.
Con controller presente il timer ricontrolla al massimo ogni 16 ms, anche con
entrambi gli HUD nascosti, per rilevare rilasci e pressioni. La scansione degli slot XInput assenti
avviene al massimo una volta al secondo.

Due fronti di pressione entro 400 ms alternano la visibilità globale.
Su XInput viene letto Back/View; su DualShock 4 Share; su DualSense il clic
fisico del touchpad con almeno un contatto attivo nella metà sinistra
(`x < 960`, superficie 1920 × 1080). Il contatto può occupare uno dei due slot.
La posizione viene verificata soltanto all'inizio del clic: trascinare il dito
mentre il pulsante resta premuto non crea altre pressioni. Un clic non ammesso
interrompe la sequenza. Create non viene usato dal decoder DualSense.

I report DualSense USB `0x01/64` e Bluetooth `0x31/78` contengono pulsante e
coordinate. I report semplici `0x01/10` e `0x01/78` conservano gli assi ma non
possono attivare il comando, perché mancano le coordinate. Al primo rilevamento
di un DualSense l'app apre temporaneamente il device con accesso condiviso e
legge la feature seriale `0x09`, che abilita i report Bluetooth completi secondo
il protocollo SDL. L'handle viene chiuso subito; coordinate assenti o non valide
non producono toggle. Un pad nascosto da un driver, esposto soltanto come XInput,
non permette di distinguere le metà del touchpad.
Ogni report di un batch HID viene elaborato per conservare anche pressioni e
rilasci rapidi. Una pressione mantenuta non si ripete. Disconnessione, sorgente
o controller diverso azzerano la sequenza; il primo stato con tasto già premuto
richiede prima un rilascio. La sorgente HID recente ha priorità su XInput, così
Steam Input non genera un secondo toggle per lo stesso gesto. Il comando è
globale, indipendente da guida, focus, Edit, Demo e filtro dello stick destro.

La sospensione è un filtro temporaneo soltanto sul layout Halo. Draw, applicazione
impostazioni e hotkey usano lo stesso filtro; i layout salvati e il mini HUD
pneumatici rimangono indipendenti. `hide_halo_rear_view` abilita soltanto l'asse
verso il basso; `hide_halo_side_view` abilita soltanto l'asse orizzontale.
I due toggle del pannello vengono salvati separatamente e gli assi disabilitati
sono neutralizzati prima di applicare soglie e isteresi. Cambiare i toggle con
Applica azzera lo stato di sospensione precedente. I clic sui due toggle si
applicano e si salvano subito, senza leggere o applicare gli altri campi del
pannello; un errore ripristina i toggle e il layout precedenti. Disattivare
entrambi neutralizza il filtro anche nel calcolo dei layout, senza dipendere
dal precedente stato di sospensione. Entrambi sono attivi per
default; `Settings::load` copia il vecchio valore comune nel toggle laterale
quando il nuovo campo manca, conservando anche le precedenti disattivazioni.
La diagnostica esporta `rear_view_enabled`, `side_view_enabled`, stato
del filtro, registrazione Raw Input, conteggio campioni, sorgente e ultimi assi
(`right_stick_down` e `right_stick_horizontal`).
Non viene dedotta la visuale dai flag UDP: il filtro segue il comando concordato
con l'utente, quindi richiede la stessa assegnazione nel gioco.

Riferimenti: [Raw Input](https://learn.microsoft.com/en-us/windows/win32/inputdev/raw-input),
[XInputGetState](https://learn.microsoft.com/en-us/windows/win32/api/xinput/nf-xinput-xinputgetstate),
[formati DualSense in SDL](https://github.com/libsdl-org/SDL/blob/main/src/joystick/hidapi/SDL_hidapi_ps5.c),
[formati DualShock 4 in SDL](https://github.com/libsdl-org/SDL/blob/main/src/joystick/hidapi/SDL_hidapi_ps4.c).

Drag e resize usano cattura del mouse e la posizione conservata nel messaggio
di input, non la posizione corrente che potrebbe essere già cambiata quando
si svuota la coda. Il resize conserva il rapporto del singolo HUD. Le window
procedure usano dati con interior mutability e accodano azioni: non rientrano
con un riferimento mutabile al controller durante le chiamate Win32.

Il pannello usa EDIT, BUTTON, COMBOBOX, STATIC e scrollbar Win32 standard.
`panel/layout` conserva una geometria comune per HWND e decorazioni GDI:
tre colonne da 1120 unità logiche, comandi generali sotto le impostazioni sotto
tale larghezza, categorie in alto sotto 850 e riquadri su una colonna quando
la zona centrale è inferiore a 580. `WM_SIZE` applica il layout direttamente
tramite stato con Cell e `DeferWindowPos`, anche nel loop modale del trascinamento.
Una guardia evita rientri quando la comparsa delle scrollbar cambia il client.
`WS_OVERLAPPEDWINDOW` abilita bordi, angoli, ingrandimento e ripristino;
`WM_GETMINMAXINFO` adatta i limiti minimi al DPI e all'area del monitor.
La navigazione da tastiera riporta in vista il controllo che riceve il focus.
La diagnostica usa un EDIT multilinea di sola lettura e conserva la posizione
di scorrimento durante gli aggiornamenti.
La skin navy/ciano è disegnata con GDI in `app/panel/theme`: font e brush sono
posseduti dal pannello e rilasciati alla chiusura o al cambio DPI. I controlli
mantengono semantica, input e navigazione tastiera Win32; subclass e owner draw
personalizzano pulsanti, interruttori e combobox. Le sei categorie mostrano o
nascondono gli stessi HWND, conservando i valori non applicati; comandi rapidi,
stato e salvataggio restano comuni. Il tema riceve soltanto uno stato immutabile
con selezione tramite Cell; i comandi continuano a passare dalla coda azioni.
I pulsanti usano `BS_OWNERDRAW` / `WM_DRAWITEM`; le combobox disegnano contenuto
e cornice nello stesso ciclo di paint, preservando lo stato del DC. L'hover
invalida soltanto il controllo all'ingresso e all'uscita. I campi di testo
ridisegnano la cornice al cambio focus, e i colori aggiornano solo il campione.
Anche gli HUD DirectComposition completano `BeginPaint` / `EndPaint` per
scaricare le richieste di ridisegno Windows, comprese quelle a HUD nascosti.
Supporta tastiera tramite IsDialogMessage e layout DPI per monitor. È topmost
quando visibile per evitare che gli HUD coprano i controlli. Chiuso, non riceve
ridisegni periodici o aggiornamenti delle etichette. Non introduce un secondo
renderer, runtime UI o motore browser.

I profili Halo sono una mappa ordinata `halo_profiles` nel JSON, con nome libero
e valori X/Y/scala. `active_halo_profile` conserva l'ultimo nome salvato o caricato;
il layout corrente resta indipendente dai preset. Salva profilo legge soltanto
i tre campi geometrici Halo, conserva la precisione della scala e applica il
clamp DPI/area di lavoro prima di registrare le dimensioni effettive. Carica profilo
modifica soltanto quei valori, usando i normali filtri di visibilità globale e
visuale posteriore. Le modifiche tramite mouse non sovrascrivono i preset.

Entrambi i comandi operano su una copia delle impostazioni e salvano tramite la
sostituzione atomica già esistente. Un errore di salvataggio ripristina la geometria
precedente senza aggiornare la mappa in memoria. I nomi vengono normalizzati negli
spazi esterni e confrontati senza distinzione di maiuscole; nomi vuoti, caratteri
di controllo e scale non finite/fuori intervallo sono rifiutati prima dell'applicazione.
I profili precedenti senza questi campi rimangono compatibili. Il pannello offre
una combobox modificabile e i comandi espliciti Salva/Carica, senza cambio sorgente UDP.

La configurazione JSON usa serde e serde_json; ruzstd legge le risorse compresse
del gioco. Sono dipendenze Rust, senza un runtime UI aggiuntivo. Non sono stati
adottati backend grafici alternativi allo stack richiesto.
