# Dataset necessari e protocollo di raccolta

## Identità catture e prove minime v7.1

Gli export nuovi dichiarano Capture ID, percorso/manifest, timestamp disponibili
e build recorder, analisi ed esportatore. I report storici restano leggibili:
metadati non registrati rimangono sconosciuti. Versione e fingerprint storici
del manifest vengono conservati separatamente dalla build che rianalizza.

I nuovi Test A/B/B2 v7 sono distinti dai precedenti A/B v6. Il primo export B
è identico ad A; B2 registrato con algoritmo v4 resta un dataset separato.
Non rinominare i file per correggere queste associazioni. Il replay normalizzato
non può recuperare header Live mai registrati o il target FLBK cancellato dal
vecchio parser; il reparse UDP è una verifica distinta. Prima prova reale nuova:
[preflight senza giri](RIE_V7_1_REAL_WORLD_TEST_PLAN.md).

## Validazione corrente v7 — 10 dicembre 2026

Usare [Avvia-RIE-v7.cmd](../Avvia-RIE-v7.cmd), dopo l'uscita normale dall'istanza
precedente. Il [piano v7](RIE_V7_REAL_WORLD_TEST_PLAN.md) sostituisce le istruzioni
di raccolta v6 per le nuove prove; non modifica gli artefatti storici.
Annotare hash della Release, sorgente analitica/HUD, epoca, circuito e condizioni.
Porta app osservata nelle preferenze: 20778; gateway 20777 verso 20778/20779.
La porta nella schermata del gioco va ancora verificata dal giocatore.

Per il passaggio EA → Swofty ambiguo: Stop & Save, attendere il salvataggio,
**Reset acquisition**, quindi avviare una nuova cattura. Il semplice silenzio UDP
non è una prova di fine sessione e non autorizza a unire UID indipendenti.
Conservare manifest, tutti i segmenti, `.run.json`, `.diagnostics.json`, report,
annotazioni e video. `complete=true` certifica solo l'integrità fisica: verificare
anche `capture_content` e frame registrati. Empty e RawOnly non sono dataset
normalizzati riusciti. Per ogni prova reale usare nuovi file e nomi espliciti.

## Prima validazione reale della stabilizzazione v6 — 9 dicembre 2026

Usare l'EXE isolato indicato nel [report v6](RIE_STABILIZATION_REPORT.md), dopo
Exit normale dell'istanza precedente. `Avvia-registrazione.cmd` esistente può
selezionare un altro EXE: non certifica la revisione appena compilata. L'EXE v6
legge le preferenze ordinarie in `%LOCALAPPDATA%/F1HaloTelemetry/settings.json`;
annotare SHA-256 e porta effettiva nel pannello. Il gateway del repository
ascolta 20777 e inoltra a 20778/20779; non aprire un secondo receiver sulla stessa
porta. La selezione delle sorgenti è automatica, senza selettore UDP/Swofty UI.

Per il primo riscontro bastano due catture mirate, poi un controllo Live isolato.
Manual mantiene aperta la pausa lunga anche quando EA offline tace senza flag;
Automatic può chiudere dopo 30 s se la pausa non è osservabile dal suo dominio.
Conservare impostazioni abituali, scegliere nuove destinazioni, Start recording,
poi Stop & Save e attendere verifica finale. Nessuna prova sintetica apre il gate.

| Prova | Azioni minime e risultato da confrontare col gioco |
|---|---|
| V6-A UDP TT | Due giri puliti e passaggio di conferma; pausa 2 s e 60 s, ripetuta/vicino al traguardo; successivo giro pulito. Invalidazione intenzionale separata e History osservata |
| V6-B modded UDP + Live | Stessa pista/setup; pause e ritorno in guida. HUD può passare Live mentre timing/UID restano EA. Flashback singolo/doppio/oltre traguardo dove consentito; preservare invalidità, ramo unico, nessun riferimento da Flashback |
| V6-C Live senza UDP diretto app | Nuova acquisizione, giro pulito, pausa e Flashback separati; `capture.datagrams=0`. Dichiarare key/clock/History/target realmente assenti e degradazione: zero eventi RIE non prova zero azioni nel gioco |
| Interruzione controllata | Interrompere solo relay controllato, con clock gioco che avanza; il gap resta escluso. Live ancora attivo significa che non è un blackout completo del RIE |
| Automatic/endurance e rete | Fine/nuova sessione, restart addon documentato, sessione lunga con più segmenti; gara/qualifica e avversari restricted in una prova online consentita. Segnare non eseguito se non disponibile |

Annotare azioni, giro e validità mostrati dal gioco prima di leggere il RIE;
build gioco/launcher/addon, sorgenti, pista/key/layout, setup/assistenze/condizioni,
video e incertezza temporale. Conservare file iniziale, tutti i segmenti, manifest,
run/diagnostica e note. Le dipendenze interne Swofty da UDP restano distinte
dall'isolamento dell'ingresso diretto dell'app.

Per le prestazioni reali usare ancora la matrice sotto: warm-up, almeno 60 s,
ripetizioni e FPS/frametime del gioco da contatore indipendente, con app spenta,
HUD singoli/tutti e recorder off/on. Le misure native sintetiche v6 non sono
questa validazione. Gate complessivo chiuso fino alle prove richieste.

## Partire da due sessioni — fondazione v4, 7 dicembre 2026

Le quattro catture del 6 dicembre restano utilizzabili e non vanno ripetute
per recuperare i dati già presenti. Ora servono **due nuove sessioni mirate**
per verificare l'acquisizione aggiornata durante il gioco. Il piano R01–R16
sotto è un ampliamento successivo, non un prerequisito per il primo riscontro.
Report tecnico: [RIE_FOUNDATION_HARDENING_REPORT](RIE_FOUNDATION_HARDENING_REPORT.md).

### Avviare, interrompere, esportare

1. Usare il binario aggiornato in `target/release`; chiudere l'istanza precedente
   con **Exit**, poi avviare `Avvia-registrazione.cmd`. Annotare SHA256 EXE,
   build gioco/addon, stagione, impostazione/frequenza UDP e porta effettiva.
   Con gateway ogni consumer mantiene la propria porta; non aprire due receiver
   sulla stessa porta. Il gioco può restare aperto.
   Nel pannello Telemetry Recorder scegliere Manual e **Start recording**:
   il launcher aggiornato non avvia più la cattura implicitamente.
2. Registrare video del cronometro/invalidità e note prima di leggere l'analisi.
   Annotare anche setup, assistenze, periferica, vettura, mescola, fuel, meteo
   e temperatura osservabili; sconosciuto resta sconosciuto.
3. Dopo l'ultimo giro utile attraversare il traguardo e percorrere circa 100 m.
   Lasciare arrivare History per qualche secondo, quindi **Stop & Save** e
   attendere lo stato finale del salvataggio. Exit normale finalizza comunque.
   Non usare la chiusura forzata come stop ordinario.
4. Aprire `Esporta-sessione.cmd`: sceglie la registrazione più recente in exports. Oppure
   trascinare il file `.f1rie` o il manifest sullo stesso comando per sceglierlo
   esplicitamente. La cartella `exports/bundle-...` contiene dati e report.
   Con una destinazione personalizzata trascinare esplicitamente il file o
   il manifest; **Export session report** nel pannello salva invece il report
   direttamente nella cartella configurata.
5. Leggere `REPORT.md` e `bundle.json`: controllare completezza, frame non nulli,
   segmenti mancanti, perdite, errori, giri/History e `quality.csv`. Conservare
   **tutti** i `.partNNNNNN.f1rie`, il file iniziale e il manifest. Aggiungere
   video/audio/annotazioni indipendenti al bundle prima di consegnarlo.

Un file fisicamente completo con zero frame non è una sessione utile. Un
prefisso incompleto resta analizzabile, ma non diventa completo. Il recorder
scrive automaticamente `.f1rie.run.json` e `.f1rie.diagnostics.json` al
salvataggio. Il flag CLI `--intelligence-report` rimane disponibile per il
report esplicitamente richiesto nel formato precedente.

Per H01 forzare rotazioni frequenti senza toccare layout/preferenze esistenti:

```powershell
.\target\release\f1-halo-telemetry.exe --record-telemetry .\exports\H01-nuovo.f1rie --recording-options .\validation\recording-pilot-v2.json
```

Il profilo usa segmenti da 8 MiB, budget telemetrico 2 GiB e riserva libera
64 MiB. I default ordinari sono 256 MiB/segmento e 4 GiB/sessione. Il budget
copre i segmenti: manifest, report, CSV e copia bundle richiedono spazio
aggiuntivo. Per H01 tenere almeno 6 GiB liberi prima di iniziare. Non viene
eliminata automaticamente alcuna cattura. Esaurimento budget/spazio produce
errore e sessione incompleta, non una conclusione fittizia.

### Prove minime di telemetria

| ID | Circuito / modalità / stagione / sorgente | Giri e condizioni | Azioni / annotazioni indipendenti | File e controllo finale |
|---|---|---|---|---|
| H01 | Monza, FP offline, stagione 2026 in F1 25, UDP 2026 + Swofty documentato | 1 out-lap, 3 puliti, 1 invalidato, inizio del giro di conferma; asciutto stabile, auto/setup/assistenze fissi | Usare profilo 8 MiB; annotare ingresso/uscita box, tempi e invalidità. Nessuna frenata da coach da classificare. Confermare in diagnostica se il contesto è davvero Mixed; altrimenti dichiarare UDP, senza fingere una prova mista | `.f1rie`, manifest, parti, `.run.json`, bundle, video e note. Almeno 3 segmenti, zero perdite/errori desiderati; ogni assenza va riportata. Confrontare campioni unici associati e duplicati, non solo il numero delle pubblicazioni. Verificare 3 giri puliti, esclusione box/invalidato, tempi e conferme History |
| H02 | Monza, TT offline, stessa stagione/formato, UDP ufficiale | 2 puliti, 1 invalidato, 1 con pausa; restart/flashback se consentito e passaggio di conferma: circa 6 tentativi | Invalidare vicino alla fine solo quando sicuro offline; annotare prima comparsa della validità ufficiale e successivo aggiornamento History. Pausa 2–5 s. Se TT non offre flashback, annotare indisponibile e usare il restart ordinario. Disabilitare il bridge solo tramite procedura addon documentata; se resta attivo, dichiarare Mixed | Stessi file H01. Riferimento invalidato rimosso; nessun confronto attraversa timeline/restart; metriche annotate non ricavate dall'output. Distinguere Provisional, Confirmed e Invalidated. Un TT ambiguo rimane provvisorio |

Per ogni giro annotare identificativo cattura, tempo video/cattura, giro e
incertezza dell'ancoraggio. Il contatore TT può restare fisso: usare anche
crossing, cronometro e tempi finali. Le etichette generate sono vuote: non
assegnare `reviewed=true` senza aver revisionato il video/note indipendenti.
Le clip della stessa sessione condividono `session_group` e split.

Se H01/H02 mostrano dati coerenti, ampliare soltanto dove serve:

| ID | Prova successiva | Scopo e criterio |
|---|---|---|
| H03 | Monza, gara offline 2026 contro AI, 8 giri, asciutto, UDP/misto, default segmenti o profilo pilota | Verificare copertura e History in gara, mescola/fuel/meteo/setup, continuità traguardo e assenza di perdite. Per durata reale lunga registrare poi uno stint ≥40 minuti; la durata simulata dei benchmark non la sostituisce |
| H04 | Circuito moddato identificato, offline, Swofty-only documentato, 3 giri più pausa/box | Annotare build e maschere LAP_TIMES/PROGRESS/WORLD/pit. Clock o identità mancanti devono lasciare i riferimenti disabilitati. UDP di nuovo attivo soltanto in una cattura distinta per verificare il fallback. Niente FORCE, nuovi hook o memoria di processo |

Per H03 lungo, stimare il consumo dai byte/minuto di H01 e preparare un budget
adeguato prima dello stint. Per esempio `session_bytes=8589934592` (8 GiB),
segmenti ordinari da 256 MiB e almeno 18 GiB liberi se si vuole anche una copia
bundle; non assumere che 4 GiB bastino a ogni durata/frequenza. Il budget resta
un limite esplicito, non una durata garantita.

Tre giri contributori consentono una traiettoria sperimentale; confrontare
il raccordo del traguardo e gli apex con punti/video indipendenti. La linea
percorsa, il riferimento, la mezzeria ufficiale, l'apice geometrico e l'apice
di guida restano concetti distinti. Non rinominare i segmenti come curve ufficiali.

### Coaching: dataset successivo e separato

Solo dopo la verifica telemetrica: C01 calibrazione e C02 valutazione, due
sessioni TT a Monza asciutto con stesso setup/assistenze. Ciascuna: due puliti,
una frenata deliberatamente anticipata e una moderatamente ritardata in T1,
poi crossing di conferma. Registrare intenzione, onset osservabile e incertezza
prima dell'analisi. Non classificare automaticamente l'intenzione come verità
misurata o l'anticipo come errore. Protocollo e criteri in
[DRIVING_COACH_V1.md](DRIVING_COACH_V1.md). Nessun consiglio live abilitato.

### A/B reale durante F1 25

Sessioni comparabili, stesso replay/scenario consentito dal gioco, impostazioni
video, monitor/layout e carico; warm-up ≥2 minuti, almeno 3 ripetizioni ≥120 s,
ordine alternato A/B/B/A. Confrontare gioco senza app, app con HUD nascosti,
singoli HUD, tutti gli HUD e tutti con recorder. HUD nascosti mantengono il RIE:
quel caso non isola il motore disabilitato. Non attribuire al solo RIE l'intera
differenza app presente/assente.

Raccogliere frametime/FPS del **gioco** da contatore indipendente, CPU processo,
working set/private bytes, disco, coda/perdite, timing worker, draw/GPU e
receive-to-submit. Separare startup e sync finale; marcare rotazioni. Conservare
campioni e configurazioni, senza dedurre FPS dai benchmark CPU sintetici. Le
prime due sessioni verificano difetti e fattibilità, non accuracy rappresentativa.

## Piano esteso iniziale, storico e da eseguire progressivamente

## Prima validazione reale

1. Scegliere un circuito ufficiale e una vettura, annotando gioco/build, formato UDP, assistenze, periferica, setup e condizioni.
2. Registrare un'uscita e almeno quattro giri puliti consecutivi in Time Trial. Attraversare di nuovo il traguardo: il giro successivo conferma il tempo dell'ultimo giro analizzato.
3. Eseguire una seconda cattura con un giro invalidato, pausa, rientro ai box e flashback. Annotare tempi e numero giro degli eventi.
4. Ripetere in formato 2025 e 2026 senza cambiare formato durante il confronto.
5. Per il moddato, acquisire UDP con il pacchetto Track 200, poi Swofty-only. Documentare esattamente i gruppi Live disponibili e quelli assenti.
6. Analizzare offline e controllare tempi, riferimenti, delta e ragioni di esclusione. Conservare file originale, report e note con lo stesso identificativo.

Per iniziare non servono centinaia di ore: servono catture verificabili. Tre giri
ammessi con Motion permettono la prima traiettoria sperimentale; la ripetibilità
non dimostra che la geometria corrisponda al centro pista.

## Annotazioni

Usare una tabella con `capture_id`, tempo della cattura, giro, distanza/curva,
evento osservato, risultato, annotatore e note. Distinguere il video o dato
misurato dall'interpretazione. La prima versione non offre un editor di etichette;
conservare le note accanto alla cattura senza modificare il file originale.

Per il futuro coach raccogliere frenate controllate, coasting, uscite progressive
e brusche, condizioni e traffico variabili. Le etichette di bloccaggio, wheelspin,+sottosterzo e sovrasterzo richiedono canali fisici adeguati o evidenza indipendente.
Non dedurle soltanto da un giro lento. Misurare precision, recall e falsi positivi
per evento su sessioni mai usate nella calibrazione.

Non esistono ancora dataset reali RIE annotati in questo repository. Il comando
`demo` genera una circonferenza sintetica di 1000 m e quattro giri da 20,000,
21,000, 19,500 e 20,500 s. Serve a verificare matematica e formato, non a stimare
l'efficacia del coaching. Eventuali futuri split training/validation/test devono
essere per sessione e, dove utile, circuito; evitare frame dello stesso giro in
insiemi diversi.

## Piano personale dettagliato — audit del 6 dicembre 2026

Build, comandi, timeline CSV, schema annotazioni e confronto revisioni:
[RIE_VALIDATION.md](RIE_VALIDATION.md). Esistono due catture TT reali locali,
ancora senza etichette indipendenti. Non inventare precision/recall da esse.
Il contatore UDP TT può restare fisso: usare sequenze, cronometro e video.

Per ogni prova conservare `.f1rie`, report live/offline, timeline, annotazioni,
video e audio quando pertinente. Registrare build gioco/addon, formato/frequenza
UDP, circuito/key, vettura, stagione, assistenze, setup, periferica, meteo,
mescola e fuel osservabile. Chiudere con Exit e controllare footer, frame,
perdite/errori. Catture vuote non validano algoritmi. Il limite è 256 MiB/file;
clip dello stesso esperimento restano nello stesso `session_group` e split.

I giri indicati comprendono preparazione/conferma; attraversare nuovamente il
traguardo dopo l'ultimo giro utile. Se una modalità impone una distanza maggiore,
completarla annotando il conteggio effettivo. Mantenere meno di 32 giri conclusi
per contesto/cattura nel dataset da valutare.

| ID / circuito | Modalità, giri, condizioni e sorgenti | Azioni | Dati e risultati attesi | Algoritmi/capacità |
|---|---|---|---|---|
| R01 Monza | TT, 8 giri, asciutto, setup fisso, UDP-only 2025 | Lancio, ≥4 puliti, un giro invalidato deliberatamente, conferma | Video tempi/invalidità, Lap Data/Motion e raw. Puliti ammessi solo se continui; invalidato escluso; geometria solo con ≥3 giri con coordinate nello stesso contesto | Parser 2025, recorder/replay, ammissione, reference, statistiche, geometria |
| R02 Monza | TT, 8 giri, condizioni R01, nuova sessione UDP-only 2026 | Ripetere protocollo senza cambio formato durante la cattura | Confrontare tempi dentro ciascuna sessione; nessuna fusione dei riferimenti 2025/2026; stagione annotata | Parser 2026, separazione contesti, delta |
| R03 Monza, T1 | TT, 10 giri, asciutto, UDP 2026 | 2 puliti; 2 frenate anticipate; 2 moderatamente ritardate; 2 accelerazioni intenzionalmente tardive/progressive; preparazione/conferma | Curva, distanza, input e intenzione in `manual_observations`. Attesi delta diversi se allineati; nessuna diagnosi causale automatica | Allineamento, tracce, microsettori; dataset per futuro coach |
| R04 Silverstone | TT, 8 giri, asciutto, auto fissa, UDP | Puliti, invalidazione, pausa in giro, riavvio giro se disponibile | Onset di pausa/invalidità e cronometro. Pausa ammessa solo con ripresa verificata; vere perdite/restart restano esclusi. Riferimento mantenuto durante la pausa | Lifecycle, discontinuità, metadati, riferimenti |
| R05 Bahrain | Prove libere, 14 giri, asciutto, UDP-only | Out-lap, riscaldamento, 8 giri stint, in-lap/box e ripartenza | Fuel/mescola a ogni uscita, raw e pit/driver status. Box esclusi; passo diverso non dimostra degrado o strategia | Ammissione fuori TT, pit, statistiche e limiti del contesto |
| R06 Monza | Qualifica, 9 giri in 3 uscite, asciutto, UDP | Preparazione, lanciato, rientro in ogni uscita; traffico in una | Tempi/flag, visibilità, audio/video degli avvisi. Separare out/in-lap dai lanciati | Qualifica, TTL, reference, banner/chime |
| R07 Bahrain | Gara offline contro AI, ≥10 giri osservati, asciutto, distanza consentita dal gioco, UDP | ≥2 attacchi, ≥2 difese, sorpasso e doppiaggio se presente | Classifica/intervalli, Motion, audio. Auto diversa o dato vecchio azzerano trend; nessuna previsione di sorpasso attesa | Radar, prossimità, gap/trend, identità e avvisi |
| R08 Monaco | FP o gara offline, 8 giri, asciutto, traffico intenso, UDP | Accodarsi, tratti lenti, passaggio senza vicini | Contatti/assenze, ripetizioni, velocità e copertura. Buchi conservativi nelle tracce lente possono essere corretti; nessun valore riempito | Radar/falsi avvisi, allineamento e lacune |
| R09 Silverstone | FP, 10 giri, bagnato stabile, nuova sessione UDP | ≥4 puliti; frenata anticipata/tardiva e uscite progressiva/brusca annotate | Meteo/gomme/fuel/assistenze osservati. Nessuna soglia asciutto automaticamente valida sul bagnato | Qualità dati, riferimento; dataset meteo |
| R10 Silverstone | FP, 8 giri, transizione meteo/gomme se disponibile, UDP | Marcare cambiamento condizioni e pit/mescola | Separazione con mescola conosciuta diversa. Solo meteo diverso non è compatibilità fisica certificata dal RIE corrente | Sensibilità/limiti del contesto |
| R11 Melbourne | DLC 2026: TT 8 giri + FP 6 in file separato, asciutto, UDP 2026 | ≥4 puliti; in FP aero/energia dai normali comandi del gioco, stato annotato | Build DLC, formula/team/mescola, raw packet 16/status. Canali assenti restano assenti; nessuna strategia energia dedotta | Layout 2026, lifecycle, HUD, riferimenti e copertura energia/aero |
| R12 Circuito moddato con key reale | Sessione offline moddata, 8 giri, asciutto, UDP-only | ≥4 puliti, invalidato, rientro | Nome, ID/key Packet 200, versione addon, lunghezza. Nessun alias EA o nome curva inventato | Identità pista, parser esteso, contesti |
| R13 Stesso circuito R12 | Offline moddato, 8 giri, asciutto, Swofty-only documentato | Disabilitare UDP nelle opzioni gioco; guida, pausa/menu/box e ripartenza | Maschere/versione/gruppi dalla diagnostica. Nessun FORCE; senza lap clock/invalidità normalizzati **nessun riferimento RIE** | Reader/seqlock, disponibilità e limite Swofty-only |
| R14 Stesso circuito R12 | Offline moddato, 8 giri, asciutto, Swofty + UDP | Puliti, disabilitare/riabilitare UDP dalle opzioni; riavvio feed solo con procedura addon documentata fra catture | Switch/fallback, identità, età separate. Frame Live non equiparati a EA; input confrontabili possono essere assenti con HUD funzionante | Fusione conservativa, epoca/sessione, disponibilità |
| R15 Barcelona | FP offline, 10 giri, UDP 2026 | Pausa 5 s, menu, garage, ritorno; flashback se la modalità lo permette; cambi vettura/sessione in file separati | Marker lifecycle, timeline e video validità. Giro interrotto escluso; reference RIE non attraversa identità/timeline diverse | Reset, clock, flashback, scarti e isolamento |
| R16 Monza | TT, 6 giri/cattura, sessioni distinte a frequenze selezionabili: es. 20/60 Hz, 120 solo se realmente disponibile | Ripetere 4 puliti e conferma; frequenza costante per file | Frequenza configurata/osservata, gap, coda e copertura. Misurare scarti/buchi; non simulare opzioni assenti | Soglie gap/allineamento, qualità telemetria |

R13/R14 riguardano esclusivamente sessioni offline moddate e interfacce
pubbliche documentate. Non richiedono memoria del processo o controllo del gioco.

## Annotazioni e criteri per le prove

Annotare prima di leggere le decisioni, possibilmente con secondo revisore:

- Giro, tempo finale e validità ufficiale; onset di pausa, box, cautela, perdita
  dati e flashback, con risoluzione e incertezza temporale dichiarate.
- Curva/punto di frenata o uscita, intenzione e fenomeno. Causa fisica sconosciuta
  se mancano canali o evidenza indipendente.
- Avversario, attacco/difesa/traffico e utilità/tempestività degli avvisi; motivare
  ogni segnalazione inutile, ripetuta o distraente.
- Sorgente effettiva, versioni/maschere Swofty, frame/età, perdite, durata e bytes.

Usare `manual_observations` per le manovre e `events` soltanto per motivi di
esclusione esistenti, revisionati esaustivamente. Nessuna percentuale di efficacia
del coach può essere ricavata da un modulo ancora assente. Stabilire prima
opportunità, tolleranze ed evidenze; valutare separatamente conteggi e ritardi.

## A/B prestazioni e audio durante il gioco

Prove separate ≥60 s, tre ripetizioni dopo warm-up, impostazioni video/monitor
e scena comparabili. Gioco senza app; app con HUD nascosti; Halo, Tyres, Radar,
Corners singoli; tutti insieme; tutti con recorder. Audio spento/acceso con
contatti comparabili. HUD nascosti non disabilitano automaticamente il RIE.

Raccogliere CPU processo, working set/private bytes, coda/perdite, bytes disco,
latenze analisi/recorder, draw/GPU/receive-to-submit e FPS/frametime del gioco da
un contatore indipendente. Sync finale separato. Nessun frontend web: il costo
fra thread passa da Snapshot/RwLock, canale e sveglia Win32. Coach, strategie e
radio ingegnere non hanno casi acceso/spento perché non implementati.

I benchmark sintetici CPU/disco/allocazioni non sostituiscono questo A/B. Gli FPS
del gioco non sono stati misurati nell'audit. Cominciare da R01/R02/R04, poi
FP/qualifica/gara e infine condizioni/sorgenti moddate. Tenere nuove sessioni
distinte per valutazione, mai frame o giri dello stesso stint in split diversi.
