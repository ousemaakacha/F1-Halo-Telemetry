# Dataset necessari e protocollo di raccolta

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
| R04 Silverstone | TT, 8 giri, asciutto, auto fissa, UDP | Puliti, invalidazione, pausa in giro, riavvio giro se disponibile | Onset di pausa/invalidità e cronometro. Interrotto escluso; giri già conclusi conservati con metadati temporaneamente assenti | Lifecycle, discontinuità, metadati, riferimenti |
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
