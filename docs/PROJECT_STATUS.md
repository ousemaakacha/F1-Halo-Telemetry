# Stato Race Performance Intelligence

## Stato corrente RIE v7.3 — V6-C foreground diagnostic evidence, 18 dicembre 2026

**D INCONCLUSIVE. V6-C PARTIAL. Validation Gate globale e Fase 2 CLOSED.**
Audit read-only dei quattro report F0/F0b/F1/F2 originali del caso
18f2694d1700d7cc-3e18: Automatic/Saved/sospensione, stessa chiave completa,
contatori 1/1 e nuovi accepted dopo F1 dimostrati. F2 conserva un segnale
vecchio alla valutazione (1402717 us) e all'export (1436231 us); F0b è fresco
ma precede F1. La pausa Alt+Tab dichiarata dal pilota è coerente col problema
osservativo, senza prova indipendente del focus o degli orari gateway.
Nessun criterio storico allentato e nessuna violazione Recorder dimostrata.

Implementato osservatore diagnostico opt-in --v6c-auto-export: legge la
normale valutazione sul worker recorder, incorpora F0 fresco e F1 Stale,
attende ritorno UDP reale/nuovo accepted/chiave bloccata/valutazione fresca,
ricontrolla lo snapshot dopo I/O e scrive un solo normale report F2.
Reason log separato e bounded, nessun comando o alterazione del journal.
Start/close/lifecycle/update, SessionKey, engine, parser, UDP, replay, storage,
UI preesistente e gateway invariati. Avvia-V6C-diagnostic.cmd abilita
esplicitamente l'opzione sulla candidata Latest; -CheckOnly non avvia nulla.
Il normale Latest mantiene la diagnostica disattivata e il profilo attuale
Disabled: il pilota applicherà Automatic nella futura prova.

**QA completa PASS: fmt/check, Clippy -D warnings, 442 test senza esclusioni,
Release GNU e tutti i sette benchmark sintetici.** Otto test nuovi, incluso
Saved sospeso su cattura temporanea protetta, assenza di seconda cattura,
report unico, originali e journal invariati. Nessuna validazione reale nuova.
Candidata isolata e promossa dopo verifica capability/hash/QA:
rie-c7f03e870605-0.2.0-4a6d3c8fdd624843-release,
SHA-256 app 489eaafb63d963b69200b2c8556ea40b0ada54aa077cd9ac7fd06e1176bbbb1b.
EXE .cache/rie-v6c-foreground-20261218/candidate/target/release/f1-halo-telemetry.exe.
Working directory e profilo Latest precedenti conservati. Build vecchie
preservate; nessun avvio Halo/F1/gateway o interruzione dei processi attivi.
Nessuna registrazione reale, modifica settings/dataset/Protected, Reset,
commit/push o apertura gate. Audit storici e cronologia seguente invariati.

Confrontati 1007 originali: 998 identici, sette modifiche autorizzate e
due log UI attivi ruotati dal PID 15896, come documentato nel report.
Dataset/Protected/settings/build storiche/gate invariati. Nessuna variazione
inspiegata; 138 input della candidata identici durante e dopo QA.

Unico prossimo passo: il pilota raccoglie un nuovo F2 reale con il launcher
opt-in, mantenendo F1 25 in foreground durante l'acquisizione automatica.
[Audit, QA, build e procedura](RIE_V7_3_V6C_FINAL_EVIDENCE_AND_AUTO_EXPORT.md),
[workflow permanente](../builds/README.md).

### UI/UX e pubblicazione gia validate — stato documentato al 14 dicembre 2026

**Fase E: Build publication & Latest launcher permanente.**
Creato nella root `Avvia F1 ZEBBILEMETRY - Latest.lnk`, selezione esplicita della
candidata UI `rie-c7f03e870605-0.2.0-e27cd52c15d8a4a6-release`,
SHA-256 `e36cc09e85f54ff1839531a755a1cca51da7e9892e1f146f00686118ae91ef61`.
Target EXE originale, working directory diagnostica conservata e profilo UI
Disabled separato in builds/local; settings attivi e storage invariati.
`Aggiorna-build-latest.cmd` verifica QA/hash/identita e pubblica senza avviare
l'app; registro locale, rollback e recupero transazioni. Build.ps1 usa target
isolati, registra le build validate e promuove soltanto con -PublishLatest;
packaging/misure seguono il risultato esatto senza assumere target/release.
90 verifiche distinte PASS: 50 publisher su PS5.1/PS7 e 40 workflow con stub
solo in sandbox; nuova sintassi PowerShell e conservazione verificate.
Workflow reale completo PASS: format/check, 434 test senza esclusioni, Clippy,
Release e sette benchmark. Build `rie-c7f03e870605-0.2.0-56ad305258099b62-release`
registrata automaticamente senza promozione; Latest UI e hash del link invariati.
Nessun avvio Halo/F1; sorgenti Rust e originali invariati. Primo Latest reale,
nessuna selezione precedente nel registro. Unico launcher Latest nella root.
[Workflow permanente](../builds/README.md),
[registro](../builds/local/registry.json),
[report Fase E](RIE_V7_3_UI_USABILITY_STABILIZATION_REPORT.md#build-publication--latest-launcher).
Validation Gate globale e Fase 2 CLOSED. Nessun commit/push.

**Correzioni UI circoscritte verificate su controlli Win32 reali.**
Scroll di Recorder/Storage conservato durante gli aggiornamenti; Diagnostics
usa lo stesso percorso con selezione del testo preservata. Riproduzione nativa
prima del fix: prima riga Recorder 2→0, dopo 2→2. Nessun refresh disattivato.
Viewport indipendente da sidebar e footer, posizioni per pagina in DIP;
reflow Recorder/Storage e selettore pagina nativo per finestre strette/basse.

Lista Storage nativa a righe leggibili, ID in prima riga e highlight persistente,
stato/MiB/data/frame senza scroll orizzontale. Refresh/ordinamento/Protect
conservano gli ID selezionati e l'ancora della prima riga visibile; una cattura
rimossa non seleziona un altro ID. Protect/Delete e relative protezioni,
anteprime, token e conferma rimangono sul backend originale invariato.

**434 test PASS, 0 falliti/ignorati/esclusi; 11 test UI/layout, sei nuovi.**
800 aggiornamenti testo e 100 callback, 38 ricostruzioni catalogo, mouse/frecce/Tab,
Protect e rifiuto Delete sul worker con sole fixture sintetiche. Tutte le dieci
pagine su 12 combinazioni native, DPI 100/125/150/200%, inclusi 360×480 DIP.
Render fuori schermo verificati. fmt/check/Clippy -D warnings, benchmark Storage
sintetico e Release GNU PASS. Nessuna validazione in gioco o misura FPS aggiunta.

Candidata isolata: `.cache/rie-v7-3-ui-usability-20261214/target/release/`.
Build ID `rie-c7f03e870605-0.2.0-e27cd52c15d8a4a6-release`; test-sources=false, Frame 2.
SHA-256 app `e36cc09e85f54ff1839531a755a1cca51da7e9892e1f146f00686118ae91ef61`.
131 input censiti: tre file UI modificati, nuovo file test UI, 127 invariati.
App principale candidata non avviata. Avviatore manuale con copia preferenze
Disabled e archivio diagnostico esistente, senza modificare gli settings attivi.

Conservati sorgenti di engine/parser/UDP/Recorder/Storage/replay/gateway,
dataset/registri Protected, build precedenti e audit storici. Nessun Reset,
comando mutante su dati reali, avvio F1, migrazione/cancellazione o commit/push.
Prefisso e cronologia successiva di questo file byte-identici.

**Validation Gate globale CLOSED. Fase 2 CLOSED.** Questa attività UI non
rivaluta V6-C: G già risolto operativamente, assenza di protezione E0/E1/E2
storica conservata, D ancora INCONCLUSIVE e V6-C PARTIAL secondo l'ultimo audit.
Resta la procedura breve D già preparata; nessun PASS dedotto dai test sintetici.

[Report UI e checklist](RIE_V7_3_UI_USABILITY_STABILIZATION_REPORT.md),
[candidata e QA](../.cache/rie-v7-3-ui-usability-20261214/candidate-build.json),
[conservazione](../.cache/rie-v7-3-ui-usability-20261214/preservation-final.json),
[Protected e prova D](RIE_V7_3_V6C_PROTECTION_AND_FINAL_TEST_READINESS.md).

## Recorder e storage RIE v7.3 — 11 dicembre 2026

Implementazione locale completata, nuova validazione in gioco **NOT_TESTED**.
**415 test/0 falliti/0 ignorati**, inclusi tutti i 393 precedenti e 22 nuovi;
fmt/check/Clippy `-D warnings`, Release ordinaria, esempi e **7 benchmark PASS**.
`scripts/Build.ps1 -Test -Examples -Bench`, 2026-12-11T10:12:20.9248408+01:00–2026-12-11T10:15:32.6106378+01:00.
**41 replay storici +7 reali**: intera analysis identica salvo versione;
**7 scenari privati SDK7/9/10** e UI nativa Automatic Stop/hotkey/Reset/Export/
Storage/Protect PASS, senza controllo del gioco. Release senza test-sources.

BUG-014: Stop disponibile indipendentemente da Manual/Automatic/UDP; Automatic
sospeso sulla SessionKey dopo Stop esplicito, ripresa su nuova sessione/epoca.
Fasi autorevoli e journal bounded. Storage asincrono, budget globale 20 GiB e
riserva 2 GiB distinti dai limiti esistenti; protezioni locked 24 ID / 217 percorsi e
cleanup manuale con anteprima/lock/rivalidazione. Nessuna cancellazione automatica.
Scansione reale corretta con BufReader:19,87s→144.07ms.

Archivio: 205 file / 19 catture, 13858596331B (12.91GiB),
recuperabile sicuro 0 B. **364 originali invariati SHA/size/mtime**,129 input congelati,
HEAD/branch preservati; nessun commit/push o cleanup reale. Test4 originale già
salvato,40.680 frame, 0 UDP/losses, 93,82 MiB; analisi conservata.
Build ID `rie-07bcea3df586-0.2.0-a50540438087317f-release`; SHA app
`690568e9fc7d0421db30f32241fb099d83ec18e8f2ec6f0ab3fd5fbcccf2f22c`.

[Avvio v7.3](../Avvia-RIE-v7.3.cmd), [report completo](RIE_V7_3_RECORDER_STORAGE_REPORT.md),
[gate](RIE_V7_3_VALIDATION_GATE.json), [test reali A–D e Cold Start](RIE_V7_3_REAL_WORLD_TEST_PLAN.md).
Fase1 **CHIUSA**, Fase2 **BLOCCATA**. Symlink fisico non creato: privilegi host1314;
barriera reparse verificata con junction. FPS gioco/lat.ottica non misurati.



## Hotfix RIE v7.2 — 10 dicembre 2026

`rie-deterministic-7.2`: compatibilità SDK10 verificata prima con header pubblici
1.10.135 e ABI C 7/9/10, poi **sui mapping reali attivi in sola lettura**.
Offset40 è Session.version; layout440/208/160/48 e envelope17888 invariati,
prefisso API legacy32 compatibile. Addon 0.1.0 e componenti installati preservati.
Retry ABI persistente10 s, temporaneo1 s; prossimo tentativo visibile.

Release reale:349 frame accettati in 3 s,117.20 Hz,0 rifiuti/riconnessioni.
Tre catture reali brevi complete e senza perdite, analysis identica al replay;
SDK 10 Swofty effettivamente osservato nei campi. Mixed reale **non verificato**:
1910 tentativi/0 successi nel campione Release, rifiuto MissingUdpParticipants;
nel Debug diretto MissingLapProgress. Nessuna soglia allentata o dato inventato.

**393 test,41 replay,7 scenari isolati e6 benchmark PASS**; fmt/check/Clippy
`-D warnings`, Release ordinaria ed esempi PASS,123 input congelati invariati.
Tutti41 analysis v7.1 uguali salvo versione;7 parità sintetiche e3 reali integrali.
`scripts/Build.ps1 -Test -Examples -Bench`,20:44:33–20:49:22 Europe/Rome.
**268 file protetti e315 copie precedenti integri**; nessun processo F1/Swofty
riavviato, nessun commit/push/installazione. SHA app
`4c2a08206029a53a59441577291b2ad6251b8d887e59d7ed48023b590fbfc3a4`.

[Avvio v7.2](../Avvia-RIE-v7.2.cmd), [report e preflight senza giri](RIE_V7_2_SDK_COMPATIBILITY_REPORT.md),
[gate](RIE_V7_2_VALIDATION_GATE.json). Gate Fase 1 **CHIUSO**, Fase 2 bloccata:
connettività reale verificata non equivale a sessioni/giri o Mixed validati.

## Esecuzione hotfix RIE v7.1 — 10 dicembre 2026

Hotfix `rie-deterministic-7.1` applicato e verificato localmente. **Gate reale
CHIUSO**, Fase1 non conclusa, Fase2/Driving Coach/Adaptive Learning bloccati.
[Report](RIE_V7_1_HOTFIX_REPORT.md), [gate](RIE_V7_1_VALIDATION_GATE.json),
[prove minime](RIE_V7_1_REAL_WORLD_TEST_PLAN.md).

Corretto il limite SDK Live 7: layout 9 verificato contro l'header pubblico
1.10.132 e fixture C indipendente. Reader v6/v7 identici; nessuna regressione
v7 dimostrata. Header Live storici non registrati: il motivo esatto di tutti
i precedenti Invalid resta non riproducibile. Preflight e rifiuti dettagliati
nel pannello esistente, retry/backoff e diagnostica limitati. Nessun provider
aggiornato, nessuna soglia Mixed allentata.

Raw A riconosce FLBK con contatori azzerati:0 restart,1 rollback supportato,
contesto unico,4 giri puliti invariati e giro FLBK ancora escluso. Export per
Capture ID, attesa della finalizzazione e protezione dagli errori eliminano
il fallback alla cattura precedente. Versione/build runtime visibili; build
recorder/analisi/esportatore distinte fuori da analysis.

Sulla revisione finale congelata: **391 test passati,0 falliti,0 ignorati**;
fmt/check/Clippy `-D warnings`, Release ordinaria, esempi e **6 benchmark PASS**.
`scripts/Build.ps1 -Test -Examples -Bench`, GNU/LLVM Rust 1.99.1,
14:21:48–14:27:39 Europe/Rome; target isolato sotto
`.cache/rie-v7-1-20261210-ccbe16e6/target`.
**41 replay**:33 precedenti+6 nuovi v7+2 v4 separati;40 analysis identiche
salvo versione, solo raw A cambia come previsto. Zero differenze inspiegate;
integrità/marker/incompletezze storiche preservati. **7 smoke nativi sintetici**
PASS, inclusi Swofty/Mixed SDK 9; **6/6 analysis live/replay integralmente uguali**.
Nessuna nuova validazione in gioco o misura FPS attribuita a queste prove.

Benchmark sintetici: Engine 1120.1 ns/frame, picco heap174939 B invariato e zero
residui; Mixed HUD+analysis 1126.8 ns medi; Stop & Save23.623–25.865 ms.
Alcuni percorsi snapshot crescono di frazioni di microsecondo; il confronto
completo v7/v7.1 è nel report. Nessuna promessa di overhead nullo.

**252 file protetti invariati**,121 input compilati invariati,308 copie del
lavoro precedente integre; HEAD, branch, settings, addon e DLL preservati.
SHA-256 app `ddef83bbc7fadb79bdaf1197156ae6f9d9de391420f39332b7ffc032ba373e6e`.
Avvio isolato con [Avvia-RIE-v7.1.cmd](../Avvia-RIE-v7.1.cmd); Build ID
`rie-00f6a6f8079e-0.2.0-9475d2f1fad6689d-release`. Nessun commit/push/installazione.

## Esecuzione v7 — 10 dicembre 2026

**Implementata e verificata localmente la stabilizzazione richiesta dal prompt
v7. Gate complessivo Fase 1 CHIUSO.** Nuove prove in gioco sulla Release v7:
NOT_TESTED. Fase 2, Driving Coach e Adaptive Learning non avviati e non
autorizzati. Lo stato seguente v6 resta storico; la nuova valutazione è nel
[report v7](RIE_V7_STABILIZATION_REPORT.md), [gate](RIE_V7_VALIDATION_GATE.json)
e [piano reale](RIE_V7_REAL_WORLD_TEST_PLAN.md).

Correzioni: nomi dei soli partecipanti attivi per Mixed, evidenza/contatori
fusione, stati sorgente ed esplicito Reset acquisition; preparazione TT negativa
separata dal primo giro, completamento conservato per una vera partenza persa;
confini Swofty asincroni con un solo anchor e limiti esistenti 250 ms/25 m;
riacquisizione metadati dopo rollback supportato senza riempire i frame assenti.
Aggiunti valori/stamp dei cambi noti, History per update/tentativo/giro,
episodi di interruzione, matrice 36 campi o gruppi atomici e classificazione
Empty/RawOnly/AnalyticalFrames separata dall'integrità del recorder.

Verifiche sulla revisione finale, GNU/LLVM, target isolato
`.cache/rie-v7-20261210-1004dc83/target`: **381 test passati, 0 falliti, 0 ignorati**;
fmt/check/Clippy `-D warnings`, Release senza `test-sources`, esempi e tutti i
**6 benchmark** passati. **5 smoke nativi sintetici** passati; intero oggetto
analysis identico fra live e replay nelle quattro catture complete UDP/Swofty/
Mixed/Demo. Un simulatore incoerente (activeCars3, player23) è stato corretto
senza allentare il filtro di produzione. Un test riproduce e protegge anche
l'avvio parziale dopo preparazione negativa.

**33 replay finali**: 16 storici normalizzati + 10 raw, cinque nuovi dataset
normalizzati + raw A/B. Conservati integrità, conteggi originali, marker e
condizioni di incompletezza storiche; tutte le differenze JSON archiviate e
spiegate. Nei nuovi A/B: ammessi/rifiutati 2/6→3/5 e 2/3→3/2, conservati
**6/6 riprese pausa e 8/8 rollback**, zero irrisolti. Cambi TC/differenziale
reali ancora esclusi. B storico resta UDP nell'analisi: non prova la nuova
fusione upstream. C resta Empty. C2/C3 finalizzano rispettivamente uno e tre
completamenti osservati, separati dai prefissi parziali; nessun ID pista o
Confirmed inventato. Il giro invalido C3 rimane Invalidated.

Finale verificato contro 105 file sorgenti/fixture/script/esempi congelati e
150 originali/binari protetti, invariati. Configurazioni preservate: app20778,
gateway20777 verso20778/20779; porta nella schermata del gioco non osservata.
Release, hash e misure effettive nel report; avvio con
[Avvia-RIE-v7.cmd](../Avvia-RIE-v7.cmd), dopo uscita normale dall'istanza precedente.
Nessun commit/push/installazione sopra v6 eseguito per questa richiesta.

## Esecuzione stabilizzazione v6 — 9 dicembre 2026

**Eseguita la parte verificabile localmente della Fase 1**, su richiesta
esplicita dell'utente in questa chat. Nuovo algoritmo `rie-deterministic-6`,
crate 0.2.0 e formato v2. **Gate complessivo CHIUSO**: servono prove reali della
nuova Release; Fase 2, Driving Coach e Adaptive Learning non avviati.
[Report completo](RIE_STABILIZATION_REPORT.md),
[gate per modalità](RIE_STABILIZATION_GATE.json),
[prove richieste](DATASET_GUIDE.md).

Separati snapshot HUD e dominio analitico: il fallback Live durante pausa non
sostituisce più l'UID/clock EA già acquisito. Mixed compatibile conserva copie
UDP e attività EA; poll senza nuovi dati EA aggiorna diagnostica/lifecycle senza
registrare frame scaduti. Invalidazioni del parser restano osservate. Corrette
provenienze attività/pausa, preservato target FLBK quando l'HUD passa Live.
Contesa riprodotta sul segnale Automatic: copia breve sul worker RIE impedisce
di perderlo. Nessun nuovo lavoro analitico o I/O su UI/UDP.

Aggiunti scope/epoca e baseline/finale/delta campionati per cattura, reset e
assenze espliciti, motivi di fusion rejection, evidenza al primo rifiuto,
readiness e riferimenti Confirmed separati dalla politica provisional storica.
Parser privacy Session/Participants 2025/2026 e degradazione per slot; nessun
dato assente completato con zero. Timeline CSV 50 colonne, prefisso 41 invariato.
Build.ps1 stampa ora il target reale derivato da Cargo metadata.

Root cause B verificata su 19 sequenze di sorgente; 18 confini interni hanno
raw EA prima/dopo con stesso UID. C/D restano limitati dall'interfaccia usata:
nessun clock confrontabile, key stabile, History completa o target FLBK.
D/giro 3 resta Provisional/Coherent ed escluso per identità ignota. Il terminale
A contiene un raw BUTN duplicato dopo l'ultimo snapshot: spiega il diverso
punto di campionamento 340100/340101, senza forzare l'uguaglianza dei contatori.

Eseguito `.\scripts\Build.ps1 -Test -Examples -Bench`, Rust 1.99.1 GNU/LLVM,
**13:43:42–13:46:21 Europe/Rome**. **PASS** formatting, check all-targets,
Clippy all-target/all-feature con warning negati, **365 test passati, zero
falliti/ignorati**, Release ordinaria, esempi e tutti i sei benchmark.
Il tentativo precedente con timeout Automatic è conservato; fix e nuova
regressione di contesa verificati nella suite finale, senza allargare timeout.

Benchmark sintetici: Engine 621,2 ns/Frame medi; report con pista 87 µs;
normalizzazione snapshot 344,4 ns; heap Rust Engine picco 169715 B, zero residui.
Mixed HUD+analisi 631,2 ns medi; rotazione recorder 17 segmenti e sessione
simulata 20 segmenti; Stop & Save verificato 12,261–13,765 ms nei tre run.
Parser 53,48 ns/pacchetto; gateway locale due consumer 14,700–14,964 µs medi,
zero errori di uscita. Nessuna misura FPS/frametime del gioco attribuita a tali dati.

Cinque smoke nativi sintetici PASS: Waiting, UDP, Swofty, Mixed e Demo con
ricreazione device; zero errori di presentazione. Quattro catture nuove complete,
zero perdite, **intero analysis per-file identico al replay v6**: 2892/369/3181/362
Frame rispettivamente. Le prove non costituiscono guida reale o verifica ottica.

**16 confronti normalized e 10 raw storici PASS** rispetto al contratto v5,
zero differenze non spiegate dopo le sole aggiunte documentate al report.
Tutte le differenze integrali per JSON path sono conservate. A mantiene 7/1,
9/9 pause e un rollback; B/C/D storici restano 2/24, 0/1 e 0/3 senza riparazioni
fittizie. Raw A non è identico al normalized; raw B mantiene 4/5 e 8/8 pause.
Incompletezza e marker di perdita storici conservati.

Artefatti: `.cache/rie-stabilization-20261209-7390d665/`, log
`final-build-second.log`, `regression-results.json`, confronti, smoke e
`final-integrity.json`. **100 file della revisione sotto test invariati dal
congelamento; 96 originali/binari protetti invariati** per SHA-256, dimensioni e
mtime; meta prompt iniziale invariato. Le modifiche documentali precedenti sono
conservate nella sezione storica seguente. Nessun commit/push o installazione.

EXE effettivi in `.cache/rie-stabilization-20261209-7390d665/target/release/`;
SHA-256 app `9875f3449c4e3f23f15aa19f92eb37d1a3f506b4baecbea363afea4d408965ed`,
CLI `d8aa46b4458a62f5b2702a7c58b3b83a32d4be8290c02703eb520eafc728c69a`.
Launcher isolato `Avvia-RIE-v6.cmd` negli artefatti, preferenze attuali loopback
20778/Manual; EXE storici preservati. Restano NOT TESTED prove reali v6,
Automatic/endurance, multiplayer, degrado Live-only e prestazioni del gioco.
La Fase 2 non si sblocca con i soli controlli locali.

## Audit handoff e meta prompt unificato — 9 dicembre 2026

Preparato [META_PROMPT_RIE_UNIFICATO_2026-12-09.md](META_PROMPT_RIE_UNIFICATO_2026-12-09.md):
Fase 1 di stabilizzazione e Fase 2 evolutiva subordinata a un gate esplicito.
Nessuna modifica applicativa, implementazione di coach o correzione Swofty
effettuata durante questo audit.

### Verifica del repository e del contesto

Baseline `feature/swofty-telemetry`, HEAD
`f4d21cec71e2266ff28b12ff19fba1c49740ef34`, working tree inizialmente pulito.
Consultati architettura, contratto dati, report/roadmap e chat tecniche disponibili,
inclusa la conversazione «Telemetria senza UDP». Confermati hotfix v5,
controlli recorder, normalizzazione Swofty LAP_TIMES/WORLD, compatibilità
UDP/Mixed e riconciliazione History già presenti: non sono attività da rifare.

Verificati nel codice i prerequisiti mancanti del percorso Swofty: clock
analitico non disponibile per `resume_continuity`, identità pista senza key
stabile e assenza di History/target FLBK nel reader Live corrente. La selezione
HUD basata anche su `udp.driving` è un punto da correlare alle transizioni B;
non è stata dichiarata causa provata di ogni rifiuto. BUG-003 e IMP-001/002/003
richiedono completamento mirato, senza duplicare le protezioni esistenti.

### Verifica dell'archivio e dei replay

ZIP ricevuto: 11 file, tutti i dieci SHA-256 elencati nell'indice verificati.
Handoff separato identico a quello incluso; hotfix allegato identico al report
versionato. Le catture binarie, assenti dallo ZIP, sono presenti localmente.
I report C/D corrispondono semanticamente ai run delle catture
`sessione-1796813744803-23492-3` e `sessione-1796814226470-23492-6`:
interi JSON senza differenze, pur con nomi di esportazione diversi.

Riconfermato dai supporti locali il precedente PASS normalizzato A:
58.434 nodi, zero differenze; raw A distinto, identità completa FAIL con
241 differenze già documentate in
[RIE_LIVE_REPLAY_1796807453276_REPORT.md](RIE_LIVE_REPLAY_1796807453276_REPORT.md).

Eseguito ora `analyze` con CLI v5 e configurazioni originali su B/C/D:
**PASS dell'intero `analysis`, zero differenze**, rispettivamente 286.797,
34.066 e 38.354 Frame; catture complete. Questo dimostra riproducibilità
delle decisioni Swofty problematiche, non la loro correttezza.

Eseguito separatamente `reparse-udp` B: 221.434 raw, zero rifiuti parser,
configurazione uguale, 199.766 Frame, 4 ammessi/5 rifiutati, 8 pause e
8 riprese verificate, zero Flashback, due contesti. Il contatore
`discontinuities` è zero, ma alcuni giri mantengono `sample_gap` e
`progress_reversed`: non rappresenta tutti i motivi per-giro. Il percorso raw
non ricrea Live o la cadenza originale e non è una prova di identità con il
percorso misto, che riportava 2/24 e 0/19 riprese verificate.
Raw replay C/D non applicabile: nessun datagramma registrato.

Artefatti, comandi, confronti e impronte in
`.cache/meta-prompt-rie-20261209-90982864/`. **33 file originali e binari
protetti invariati** per SHA-256, dimensioni e ultima scrittura anche dopo
il ricalcolo raw. EXE locali corrispondenti alle impronte dell'hotfix verificati.

### Controlli finali del repository

Eseguito `.\scripts\Build.ps1 -Test -Examples -Bench`, Rust 1.99.1 GNU/LLVM
locali, 9 dicembre 2026 ore 12:40–12:45 Europe/Rome. **PASS** formatting,
cargo check all-targets, Clippy all-target/all-feature con warning negati,
**347 test seriali passati, zero falliti/ignorati**, Release dei binari,
esempi e tutti i sei benchmark. Nessuna modifica nei **103 file applicativi**
confrontati prima/dopo; originali protetti ancora invariati.

Benchmark sintetici: intelligence 616,6 ns/Frame medi; report con pista
101 µs; picco heap Rust Engine su 801 Frame 168.995 B, zero residui.
Recording: rotazione 16 segmenti da 64 KiB e sessione simulata da 19 segmenti
passate; tre Stop & Save 12,745–14,318 ms. Mixed 387,9 ns medi nel benchmark
CPU sources; parser 46,78 ns/pacchetto; gateway locale a due consumer
13,881/14,899/14,977 µs medi per 64/1448/4096 B, zero errori di uscita.
Queste misure non costituiscono un confronto controllato degli FPS di F1.

Target reale della nuova build: `.cache/meta-prompt-rie-20261209-90982864/validation-target/release/`.
EXE e hash in `repository-verification-summary.json`; log completo
`repository-checks.log`. Gli EXE precedenti non sono stati sostituiti.
Discrepanza rilevata: Build.ps1 stampa comunque il percorso standard finale
anche quando `CARGO_TARGET_DIR` indirizza Cargo altrove; non fidarsi di quella
riga senza verificare il percorso effettivo. Nessuna correzione dello script
applicata in questo lavoro documentale.

Ricalcolati infine A/B/C/D anche con la **CLI appena ricompilata**: quattro
PASS, `analysis` interamente uguali agli originali e catture complete.
Esiti/comandi in `rebuilt-replay-results.json`; verifica JSON rigorosa di
chiavi duplicate e numeri non finiti passata. Nessuna nuova prova in-game o
misura FPS effettuata. Il gate della Fase 2 resta **chiuso** fino ai fix
residui e alla loro validazione reale.

## Hotfix RIE pausa/flashback — 8 dicembre 2026

Implementato **`rie-deterministic-5`**, Frame v2 con estensioni opzionali.
Pausa con verifica dei clock/progressione e riconferma dei metadati scaduti;
rollback del ramo analitico tramite target FLBK documentato, anche oltre il
traguardo. Le registrazioni raw restano integrali. Validità ufficiale,
integrità, riferimento prestazionale e uso descrittivo sono distinti; i giri
con flashback restano esclusi da riferimenti e apprendimento della pista.
Nessuna nuova dipendenza, modifica agli overlay o alle modalità recorder.

Verificate tutte le **12 catture originali** e tutte le **8 con raw** contro v4.
Monza: tre restore supportati; giro 5 **83,959 s**, 1.025 campioni, coerente e
utilizzabile descrittivamente, riferimento escluso. I rifiuti 11 → 8 consolidano
frammenti, gli ammessi restano 8. Recuperati per pausa **91,386 s** nella cattura
`194452-698` (Provisional) e **81,752 s** nel TT `225209-255` (Confirmed).
Il giro TT **82,045 s** resta escluso: il ricalcolo raw ora conserva anche
il marker `queue_loss` storico, senza presumere riparate le perdite.
Nessun giro prima ammesso è perso. Originali e diagnostica: **283 impronte
SHA-256** preservate, copie verificate; export copiati per 8.076.065.022 byte.
Il TT originale resta 9/5 e `complete=false` con 105 perdite; il 10/4 è un
nuovo report v5 separato. Nessun dataset precedente è riscritto.

### Verifiche finali

Windows GNU con LLVM locali: formatting, `cargo check --locked --all-targets`,
Clippy all-target/all-feature con warning negati, **347 test seriali passati**
con `test-sources`, Release di binari/esempi e benchmark intelligence,
allocazioni, recording e parser tutti passati. Nessun cambiamento nei 98 file
di codice/fixture tra impronta di verifica e build. Nessun test sintetico
è dichiarato validazione di guida reale.

Benchmark sintetico finale: RIE **593,4 ns/frame** medi; normalizzazione
275,8 ns; report con pista 111 µs. Picco heap Rust richiesto dall'Engine su 801
frame **168.995 byte**, zero residui. Rotazione forzata 16 segmenti da 64 KiB
e sessione sintetica 19 segmenti verificate; tre Stop & Save **13,765–14,979 ms**,
richieste Start/Stop al massimo **0,3/0,3 µs** nelle tre prove. Parser 2 milioni
di pacchetti a 47,12 ns/pacchetto. Non sono misure di FPS/RAM di F1 25.

Release isolata in `.cache/rie-pause-flashback-20261208/build/release/`:
l'eseguibile standard è ancora aperto, quindi non è stato terminato per
sostituirlo. Va chiuso normalmente prima di avviare il nuovo binario.
Resta una nuova validazione in pista con v5. Cause, matrice completa, hash,
criteri e procedura: [RIE_PAUSE_FLASHBACK_HOTFIX_REPORT.md](RIE_PAUSE_FLASHBACK_HOTFIX_REPORT.md).

## Telemetry Recorder: controlli e lifecycle — 8 dicembre 2026

Implementati Disabled, Manual e Automatic nel pannello Win32. **Manual è il
default e riparte inattivo**; Start recording / Stop & Save funzionano senza
riavvio. REC rosso, durata, dimensioni, segmenti, giri, sorgente, avvisi/errori,
cartella, esportazione report e hotkey configurabile **Ctrl+Shift+R**.
Dimensione segmento, budget, directory, raw UDP e frame normalizzati sono
configurabili; impostazioni storiche e manifest senza il nuovo flag mantengono
i frame abilitati. Nessun formato storico viene migrato o riscritto.

### Causa del comportamento precedente

Il launcher passava sempre `--record-telemetry`: era una richiesta esplicita
all'avvio, anche se non visibile come comando nel pannello. Il recorder era
legato alla vita del worker/app e non chiudeva su fine sessione. Ora il launcher
apre soltanto i controlli; il flag CLI resta disponibile intenzionalmente,
con precedenza di Disabled. Lo stato attivo non viene persistito.

Automatic segue sessioni osservate, `SEND` accettato, cambio UID/epoca/
generazione e timeout di **30 s**. Interruzioni brevi, pausa nota e flashback
mantengono la cattura; restart crea un file nuovo. Il solo traffico raw non
mantiene indefinitamente aperta una cattura senza metadati validi di sessione.
Sessione non identificabile
rimane in attesa, senza identità inventate. Una pausa nota senza ulteriori dati
richiede ripresa, fine esplicita, nuova identità o Exit: il silenzio da solo non
dimostra l'abbandono. Manual resta disponibile anche senza contesto completo.

### Stop, salvataggio e indipendenza dell'analisi

Scrittura/rotazione/spazio/sync su worker recorder dedicato, coda dati da 512
elementi; verifica e report su massimo due job di salvataggio. Comandi UI su
coda limitata e `try_send`. Stop chiude l'ammissione, drena i producer già in
volo, finalizza footer/manifest, rilegge tramite Replay e salva run report e
diagnostica per file. Exit normale attende i salvataggi; errori irrisolti e
perdite impediscono di dichiarare la cattura completa. Nessuna cancellazione
automatica. Avviso al 90% del budget e vicino alla riserva di spazio libero.

UDP/Swofty, HUD, radar, RIE e riferimenti continuano con recorder inattivo e
durante Stop & Save. L'analisi per-file parte dal prefisso realmente acquisito;
non incorpora giri precedenti alla pressione di Start. Con frame disabilitati
rimane la registrazione raw: il replay normalizzato non può inventare i frame,
mentre `reparse-udp` può rielaborare i raw disponibili.

### Formattazione

`cargo +stable-x86_64-pc-windows-gnu fmt -- --check`: passato, anche dopo la
correzione finale del repaint. Log `completed-fmt.log`.

### Cargo check

`check --locked --all-targets`: passato; `completed-check.log`.

### Clippy

`clippy --locked --all-targets --all-features -- -D warnings`: passato;
`completed-clippy.log`.

### Test

Suite seriale `--features test-sources -- --test-threads=1`: **309 passati,
zero falliti/ignorati**; `completed-tests.log`. Coperti start/stop, automatico,
fine/restart, pausa/flashback, disconnessione breve/lunga, rotazione, shutdown,
manifest, metadati sessione assenti con raw ancora attivi, errori/budget/
collisione report, catture consecutive, raw/frame,
replay, hotkey/rollback e ricezione/analisi con recorder disabilitato.

Il test UDP ha rilevato una regressione dello startup esplicito, risolta con
handshake iniziale prima del bind: **108/108 raw** e analisi live/replay uguali.
I comandi interattivi restano asincroni. La verifica visiva ha poi rilevato un
crash user32 nel disegno di testo vuoto: il painter ora lo salta e il test
Win32 forza `UpdateWindow` sulla pagina Recorder. Repaint e riapertura Release
sono passati; i log dei tentativi falliti sono conservati.

### Build Release e installazione

GNU/LLVM locali e flag di Build.ps1. Build `--locked --release --bins --examples`
passata; build finale dei binari dopo il fix di repaint passata. Installati
Halo e CLI in `target/release`, SHA-256 uguali alla build verificata. Copie
precedenti in `.cache/recorder-controls-20261208/previous-*.exe`; dettagli in
`install.json`. Gateway installato e pacchetti dist non sostituiti.
Smoke finale dell'EXE installato, Demo di 3 s: uscita 0, recorder inattivo,
181 osservazioni RIE, 168 frame renderizzati, zero errori Present. La prova
usa configurazione isolata; non crea catture implicite. Matrice delle catture
precedenti ripetuta anche con la CLI installata, in `replay-installed-compatibility.json`.

### Benchmark recorder

`bench --locked --bench recording`: passato, tre esecuzioni per caso.
Scrittura/replay medi: 801 Frame / una parte **14,167/5,152 ms**; 801 Frame /
15 parti **54,117/11,940 ms**; 16.020 Frame / 18 parti **266,094/85,329 ms**.
Nel controllo Manual sintetico, 100 Frame per esecuzione: richiesta Start
**0,2–6,9 µs**, Stop **0,2–0,3 µs**; Stop/drain/sync/verifica/report complessivi
**13,684–16,402 ms**, zero perdite e catture complete. I tempi delle richieste
misurano l'accodamento, non la conclusione dell'I/O. Carico non isolato;
nessuna misura di FPS del gioco o endurance reale.

### Prova nativa e compatibilità reale

Prova **sintetica Demo** tramite UI/Computer Use, Halo Replica scala 0,65,
60 Hz, audio muto, configurazione isolata: tre catture da **1.371/2.032/4.214
Frame**, **51/76/157 segmenti** da 64 KiB, tutte complete, zero perdite,
intere analisi per-file uguali a Replay. Verificati Start/Stop, REC, hotkey,
export report, apertura cartella e chiusura normale con cattura attiva.
16.349 osservazioni live totali contro 7.617 registrate: l'analisi continua
fuori dalle finestre di registrazione. Zero errori Present; 16.333 frame
renderizzati, 59,98 Hz osservati. Prova breve di un solo HUD Demo, non una
validazione degli FPS di F1 o del lifecycle Automatic durante una sessione reale.

Tutte le **nove catture precedenti** schema 1 sono leggibili; le quattro già
revisionate mantengono identici `analysis` e `recovery`. Il TT recente conserva
462.692 Frame, 512.727 raw e **9/5 giri ammessi/rifiutati**, analisi interamente
uguale al run report. I nove segmenti sono finalizzati; `complete: false`
resta corretto per le **105 perdite già presenti**, senza parti mancanti.

Confronto finale SHA-256/dimensioni/ultima scrittura dei **258 file protetti**:
**zero variazioni**, compresi tutti gli originali TT e i diagnostici dell'app.
Le 19 copie preservate rimangono nell'audit preliminare; eseguibili di quella
verifica congelati come `verified-integrity-*.exe`. Audit corrente in
`.cache/recorder-controls-20261208/`, inclusi risultati, replay, prove native,
impronte e installazione. Automatic va ancora verificato su nuova guida reale.

## Integrità TT e compatibilità recorder — 7 dicembre 2026

Verificata prima delle modifiche la cattura `sessione-20261207-225209-255`:
**9 giri ammessi, 5 rifiutati, 9 segmenti, 2.184.395.099 B**, 462.692 Frame e
512.727 raw. Manifest e tutti i footer finalizzati, checksum e lunghezze validi,
nessuna parte mancante o coda file troncata. Il replay iniziale e quello della
build ricompilata riproducono l'intera analisi live senza differenze.

L'acquisizione rimane **incompleta per 105 perdite della coda**, già presenti
nella diagnostica prima di Exit; nessun errore recorder/analisi dichiarato.
Il footer finale aggiunge esattamente 100 B rispetto al contatore live;
manifest, run report e replay concordano su `complete: false`. Non correggere
questo flag: finalizzazione riuscita e acquisizione completa sono proprietà
distinte. Log `shutdown` presente per il processo 5832.

Preservati gli originali e verificata una copia separata dei 12 file della
sessione e dei sette file diagnostici/configurazioni/riferimenti dell'app.
Confronto SHA-256 finale dei 258 file protetti: nessuna variazione. Sorgenti
applicativi e binari installati invariati; aggiunti soltanto test, fixture e
documentazione. [Report completo](RECORDER_INTEGRITY_TT_20261207.md).

### Compatibilità delle catture precedenti

Nove file schema 1 rianalizzati, compresi quattro vuoti e tre incompleti.
Le quattro analisi storiche revisionate mantengono identici `analysis` e
`recovery`: 2/1/3/1 giri ammessi e gli stessi tempi. La quinta cattura con dati,
non revisionata indipendentemente, resta incompleta con 93.420 Frame e zero
ammessi. Nessun originale migrato o riscritto.

Quattro regressioni nuove: fixture reale del formato sintetico pre-v4,
footer v1 troncato, v2 singolo senza manifest con età/assenze conservate e
rotazione con chiusura/105 perdite. File iniziale e manifest danno lo stesso
stream. Nessuna modifica al formato o al controllo applicativo del recorder.

### Formattazione

`cargo +stable-x86_64-pc-windows-gnu fmt -- --check`: passato.

### Cargo check

`cargo +stable-x86_64-pc-windows-gnu check --locked --all-targets`: passato.

### Clippy

`cargo +stable-x86_64-pc-windows-gnu clippy --locked --all-targets --all-features -- -D warnings`:
passato.

### Test

Suite seriale `--locked --features test-sources -- --test-threads=1`:
**295 passati, zero falliti/ignorati**, inclusi 29 foundation. Gioco lasciato
aperto e sorgenti dei test isolate; nessun processo utente interrotto.

### Build Release

Build GNU/LLVM locale `--locked --release --bins --examples`: passata.
Target separato `.cache/recorder-integrity-tt-20261207-225209/target`;
nessun eseguibile installato sostituito.

### Benchmark recorder

`cargo +stable-x86_64-pc-windows-gnu bench --locked --bench recording`: passato.
Tre esecuzioni sintetiche per caso. Scrittura/replay medi: 801 Frame in una
parte **15,237/5,050 ms**; 801 Frame in 15 parti da 64 KiB **73,344/11,935 ms**;
16.020 Frame in 18 parti da 1 MiB **284,363/85,104 ms**. Include sync finale e
letture di integrità; gioco aperto/carico non isolato. Non è validazione di
endurance reale o impatto sugli FPS.

Audit, copie preservate, hash e log in
`.cache/recorder-integrity-tt-20261207-225209/`. Le 105 perdite rimangono un
limite della cattura; la loro causa non è stata diagnosticata in questo lavoro.

## Foundation hardening e Driving Coach readiness — 7 dicembre 2026

Consegnato `rie-deterministic-4`, Frame/header schema 2 con lettura v1/v2.
Report completo: [RIE_FOUNDATION_HARDENING_REPORT.md](RIE_FOUNDATION_HARDENING_REPORT.md).
Le modifiche documentali già presenti e il precedente report sono preservati;
nessuna cattura originale riscritta. Base effettiva Git `8be6768`, branch
`feature/swofty-telemetry`; nessuna nuova dipendenza, cloud, ML o controllo del gioco.

Correzioni: input UDP già conservati nello Snapshot misto usati dal RIE senza
equiparare i frame Live/EA; buffer/deduplicazione limitati, diagnostica per
campioni sorgente e motivi; gruppi fisici opzionali e clock per pacchetto;
History completa con conferme/invalidazioni latched e ricalcolo dipendenze;
riferimenti per condizioni osservate; geometria periodica solo con supporto;
recorder segmentato/manifest/budget/spazio/errori, replay continuo/seek,
raw reprocessing e bundle locale. LAP_TIMES/WORLD pubblici Swofty sono letti
con maschere, senza inventare identità pista o orientamento.
Gruppi Swofty vuoti e condizioni senza maschere HUD/WATCHED restano assenti,
con regressione sulle singole maschere mancanti.

### Formattazione

`cargo +stable-x86_64-pc-windows-gnu fmt -- --check`: passato.

### Cargo check

`cargo +stable-x86_64-pc-windows-gnu check --locked --all-targets`: passato.

### Clippy

`cargo +stable-x86_64-pc-windows-gnu clippy --locked --all-targets --all-features -- -D warnings`:
passato.

### Test automatici

Suite seriale con `--features test-sources`: **291 passati, zero falliti/ignorati**;
conservati i 266 precedenti e aggiunti 25 foundation. Coperti ritardo/deduplica/
domini, History tardiva/ambigua/tempo, etichette successive al giro, condizioni
prima/durante il giro, formati estesi, rotazione/seek, parti mancanti/corrotte,
manifest assente, interruzione/budget/record eccessivi, raw replay, bundle e
geometria. I test Win32/HUD, protocollo, TT e sorgenti restano passati.

Una regressione sulle condizioni durante la preparazione falliva prima del fix
e passa dopo: nel raw TT2 TC/ABS cambiavano ancora a distanza negativa dalla
linea, senza dover invalidare il giro utile. Cambi durante il giro restano esclusi.
Il test CSV è stato esteso a 41 colonne con nuovi assert sulle assenze.

### Build Release

GNU/LLVM locali, Rust 1.99.1, flag di Build.ps1. Build `--locked --release --bins
--examples` passata, target `.cache/rie-hardening/target`. Installati Halo, CLI e
gateway in **`target/release`**, hash identici alla build verificata; precedenti
in `.cache/rie-hardening/previous-*.exe`. Dettagli/SHA256 in `install.json` e nel
report. Nessuna istanza utente fermata; dist/downloads non rigenerati.

### Benchmark sintetici

Passati i cinque benchmark esistenti più `recording`. Baseline immutata e
current compilati separatamente; esecuzioni seriali senza gioco, desktop non
completamente isolato. Non sono misure di FPS.

| Fixture | Baseline v3 | V4 |
|---|---:|---:|
| Ingest medio ns/Frame | 116,7 | 719,2 |
| p95 medie batch ns/Frame | 206,6 | 1.040,7 |
| Normalizzazione media ns | 115,8 | 338,4 |
| Serializzazione media ns | 1.075,3 | 1.219,3 |
| Pipeline completa media ms / 801 Frame | 7,688 | 12,672 |
| Picco heap Rust ingest B | 91.507 | 127.059 |

Diagnostica/contratto hanno un costo maggiore misurato; nessun miglioramento
CPU generale dichiarato. Report: 53 alloc/realloc, picco 84.279 B; residuo zero
nello scope sintetico. Recorder V2: 801 Frame/15 segmenti da 64 KiB, scrittura
75,972 ms medi; 16.020 Frame/18 segmenti da 1 MiB, 324,499 ms medi e replay
93,936 ms medi, tre esecuzioni. Non è endurance reale della durata simulata.
Parser Telemetry 62,89 ns/pacchetto; gateway a due consumer senza errori.

### Replay delle quattro catture reali

Dodici analisi passate: normalizzati originali, recupero input da raw esatto e
parser/stato/adapter rieseguiti sui raw. Tutti conservano **2/1/3/1 giri ammessi**
e i tempi storici: 77.134/76.861; 97.013; 75.409/76.164/75.882; 67.708 ms.
397.675 osservazioni e 445.176 raw; due file completi e due incompleti.

Recupero offline, senza modifica degli originali: input diretti Race
**1.734→102.649**, FP1 **1.399→62.543**. Associazioni per stamp lap unici:
Race 20.233/20.234, FP1 12.039/12.040; TT 100%. Queste non sono misure di
accuratezza né nuove catture live. In gara 1.863 punti di confronto input contro
zero; geometria reale ancora sperimentale, gap di chiusura 14 m non forzato.
Raw replay: zero errori nei pacchetti riconosciuti, 11 conferme History incluse
quelle di giri esclusi; nessuna nuova revoca tardiva osservata.

Replay temporizzato FP1 a 100× passato, incompleto preservato. Due valutazioni
TT reali: zero giri revisionati, precision/recall/F1/FPR/FNR/MAE `null`.
Il quinto file del 7 dicembre è tenuto distinto: 93.420 Frame, nessun footer,
zero ammessi, provenienza/procedura non revisionate.

### Prove native, bundle e tooling

Due prove sintetiche da 8 s, audio muto, ricreazione device a 3 s. Demo Shift:
482 Frame, 9 segmenti. UDP gara con quattro HUD: 2.884 Frame/2.883 raw,
80 segmenti. Entrambe complete, zero perdite di coda/errori Present e analisi
live/replay identiche. Origine sintetica esplicita, esclusa dal dataset reale.

`Test-RieValidation.ps1`, batch, `Export-RieSession.ps1` su nuova cattura
segmentata e bundle sono passati. Script PowerShell sottoposti a parsing;
profilo JSON valido, `git diff --check` passato. Assert C dell'ABI compilati con
warning negati; fixture rigenerate identiche. Hash dei sorgenti invariati
durante la suite finale. Log/impronte in **`.cache/rie-hardening/`**.

### Verifica in gioco e prossima milestone

**Nessuna nuova sessione in pista svolta dall'agente.** H01/H02 del
[DATASET_GUIDE](DATASET_GUIDE.md) verificano acquisizione mista, History e rotazione
aggiornate; A/B reale con frametime/FPS indipendenti ancora necessario. Procedura:
`Avvia-registrazione.cmd` → guida → Exit → `Esporta-sessione.cmd`.

Prerequisiti/onset/filtri/compatibilità/traffico e dataset minimo del primo
osservatore di frenata definiti in [DRIVING_COACH_V1.md](DRIVING_COACH_V1.md).
Prossimo incremento: annotazioni indipendenti, poi prototipo offline/shadow.
Coaching live, interpretazione causale e metriche reali non sono abilitati o inventati.

## Gateway UDP locale — 7 dicembre 2026

Aggiunto `f1-telemetry-gateway`, processo autonomo che distribuisce datagrammi
opachi a più programmi sullo stesso PC. `gateway.json` usa ingresso
`127.0.0.1:20777`, Halo su `20778` e una seconda integrazione su `20779`.
Avvio con `Avvia-gateway.cmd`; configurazione e limiti in [GATEWAY.md](GATEWAY.md).
Il gateway conserva tutti i byte, anche ID sconosciuti ed estensioni Swofty.
Socket separati e invii non bloccanti isolano gli errori delle uscite.
Non interpreta o registra telemetria, non cambia la fusione, il RIE o il renderer.
Nessuna nuova dipendenza.

### Formattazione

`cargo +stable-x86_64-pc-windows-gnu fmt -- --check`: passato.

### Cargo check

`cargo +stable-x86_64-pc-windows-gnu check --locked --all-targets`: passato.

### Clippy

`cargo +stable-x86_64-pc-windows-gnu clippy --locked --all-targets --all-features -- -D warnings`:
passato, inclusa la configurazione riservata ai test.

### Test

`cargo +stable-x86_64-pc-windows-gnu test --locked --features test-sources -- --test-threads=1`:
**266 passati, zero falliti/ignorati**. Sette nuovi test coprono validazione,
errore forzato su una sola uscita, copie byte per byte a due consumer, payload
vuoto/opaco/EA/ID 200 e massimo IPv4 di 65.507 byte, consumer assente e riaperto,
porta occupata, rilascio dei socket e avvio del binario con configurazione esterna.
Usate porte effimere loopback; nessun avvio del gateway sulla porta del gioco.

Il primo passaggio senza isolamento è fallito nel test TT UDP: il receiver
leggeva il feed Swofty reale attivo prima ancora di ricevere i pacchetti di test.
La feature `test-sources` estende l'isolamento dei mapping anche ai test di
integrazione e al feed ufficiale. La suite completa passa con F1_25 aperto.
`scripts/Build.ps1 -Test` abilita la feature soltanto per i test; la build Release
continua a usare i nomi pubblici reali. Nessun processo del gioco interrotto.

### Build Release

Build GNU/LLVM dei tre binari passata con `--locked --release --bins`,
Rust 1.99.1 e i flag di Build.ps1. Target isolato `.cache/gateway/target`.
Installato soltanto il nuovo `target/release/f1-telemetry-gateway.exe`,
620.544 byte, SHA256 identico alla build isolata:
`206165E3F8070C831BB21EC786D5318D1BA7D55B0A8D7AEACFC03BF6DE338022`.
L'avvio con `--help` passa. Hash dei preesistenti EXE Halo e RIE invariati;
verifica e percorsi in `.cache/gateway/install.json`.
Configurazione JSON e sintassi PowerShell Build/Package verificate.
Lo script Package include ora gateway, configurazione e launcher;
i precedenti archivi dist non sono stati rigenerati.

### Benchmark sintetico

`cargo +stable-x86_64-pc-windows-gnu bench --locked --bench gateway`: passato.
Due consumer, 5.000 datagrammi per dimensione; byte verificati a entrambe
le uscite a ogni iterazione. La misura include invio, relay, ricezione e confronto,
non soltanto il lavoro del proxy.

| Payload (byte) | Media (µs) | p95 (µs) | p99 (µs) | Errori uscite |
|---:|---:|---:|---:|---:|
| 64 | 22,531 | 31,900 | 109,600 | 0 |
| 1.448 | 23,790 | 39,600 | 111,700 | 0 |
| 4.096 | 23,093 | 36,500 | 96,100 | 0 |

Totale 15.000 ingressi e 30.000 copie verificate. Senza dati, dieci letture
bloccanti hanno atteso 1.091,9 ms senza incrementare i contatori.
F1_25 era aperto; carico del PC e desktop non isolati. Non sono misure di FPS,
latenza ottica o validazione di una sessione reale attraverso il gateway.

### Limiti e verifica reale

Configurazione statica, solo loopback sul medesimo PC; ogni programma deve
supportare il formato UDP originale e ascoltare sulla propria porta.
UDP deve restare attivo nel gioco. I contatori di invio indicano accettazione
dal sistema operativo, non conferma di consegna o stato della connessione.
Resta da provare una sessione reale con Halo e l'altra integrazione scelta.
Non sono state cambiate impostazioni del gioco o delle applicazioni dell'utente.

Log: `.cache/gateway/{fmt,check,clippy,tests,tests-unisolated,release,bench-gateway}.log`.

## Correzione giri in prove libere con Swofty — 6 dicembre 2026

La cattura reale `sessione-20261206-230605-591.f1rie` conferma prove libere
(`session_type=1`), formato EA 2026 e pubblicazioni prevalentemente Mixed.
L'ultimo Lap Data raw locale contiene 4323,068359375 m contro una lunghezza
Session di 4323 m, giro 4, cronometro 67.376 ms e invalidità falsa. Il confronto
esatto con la lunghezza intera generava `invalid normalized lap` e arrestava
il recorder con footer incompleto, da cui `recording false` nella schermata.

Correzioni in `rie-deterministic-3`:

- Ammesso lo scarto inferiore a 1 m dovuto alla risoluzione intera della
  lunghezza Session; distanza float originale conservata. Uno scarto maggiore
  o uguale a 1 m, NaN, limiti assoluti ed età impossibili restano errori.
- Mixed e UDP condividono il dominio del cronometro EA solo con formato noto
  uguale e identica epoca/UID/generazione/timeline/vettura. Al traguardo la
  momentanea incompatibilità Live non spezza più il giro. Sorgenti dei frame
  registrati e vincoli di allineamento input restano originali; Swofty-only,
  formato assente e cambi noti restano contesti distinti.

### Formattazione

`cargo +stable-x86_64-pc-windows-gnu fmt -- --check`: passato.

### Cargo check

`cargo +stable-x86_64-pc-windows-gnu check --locked --all-targets`: passato.

### Clippy

`cargo +stable-x86_64-pc-windows-gnu clippy --locked --all-targets -- -D warnings`:
passato.

### Test

Suite seriale completa: **259 passati, zero falliti/ignorati**, 29 RIE.
Due nuove regressioni fallivano prima della correzione: frammentazione in
otto contesti invece di uno e recorder interrotto per 4323,068359375 m.
Ora passano, insieme al nuovo test con dieci cambi reali che devono continuare
a separare i contesti. Il test Mixed/UDP verifica anche che gli input Live non
diventino artificialmente allineati. Mapping di test isolato dalla sorgente
reale; overlay preesistente lasciato aperto.

### Build Release

Build GNU/LLVM dei due binari passata con `--locked --release --bins` e
`--target-dir .cache/fp-lap-fix/target`. Installati entrambi in `target/release`,
hash identici alla build isolata; precedenti conservati in
`.cache/fp-lap-fix/previous-*.exe`. SHA256 e percorsi in `install.json`.
L'istanza già aperta usa il codice precedente: il pannello nascosto non è stato
esposto dal controllo UI. Chiudere con Exit e riaprire `Avvia-registrazione.cmd`
per applicare la correzione senza perdere il report dell'istanza precedente.
Nessun processo terminato forzatamente; pacchetti dist/downloads non rigenerati.

### Replay reale

| Cattura prove libere | Osservazioni | Ammessi prima / dopo | Tempi ammessi dopo |
|---|---:|---:|---|
| `sessione-20261206-223928-550` | 144.184 | 0 / 3 | 75.409, 76.164, 75.882 ms |
| `sessione-20261206-230605-591` | 87.962 | 0 / 1 | 67.708 ms |

Report corretti in `exports/sessione-20261206-*-analisi-corretta-v3.json` per
queste due catture. Entrambe restano incomplete: la prima aveva raggiunto il
limite di spazio, la seconda il precedente errore di frame. Nessun dato
successivo alla fine del file viene ricostruito. Il replay usa i frame
normalizzati salvati; la regressione recorder copre separatamente il primo
campione raw che aveva interrotto la cattura. Non sono nuove sessioni live.
I due precedenti file TT conservano i risultati: 77.134/76.861 ms e 97.013 ms.
Replay CLI reale a 100× passato: 87.962 frame, un giro ammesso, file incompleto.

### Benchmark sintetico

Benchmark intelligence passato: ingest medio **104,0 ns/frame**, p95 delle
medie su batch 181,4 ns/frame; normalizzazione 129,9 ns, serializzazione
1.267,4 ns, report 130 µs. Pipeline sintetica completa su 801 frame, cinque
esecuzioni: media 9,943 ms, massimo 10,974 ms; replay medio 11,303 ms.
Desktop e overlay non isolati; nessuna misura di FPS del gioco.

Log: `.cache/fp-lap-fix/{fmt,check,clippy,tests,release,bench}.log`,
`regression-before.log`, `regression-after.log`, `before-*.json`.
Resta da verificare una nuova cattura live dopo il riavvio dell'overlay;
nessuna validazione estesa ad altri circuiti o al solo feed Swofty.

## Correzione deploy ERS Swofty — 6 dicembre 2026

Corretto il passaggio da pieno a zero poco dopo il traguardo: il normalizzatore
leggeva `SwoftyLiveCar.ers_max_deploy` (offset 112, **watt**) come limite
energetico del giro in joule. In modalità mista quel valore sovrascriveva il
limite corretto dei file di handling. Ora la fusione conserva quest'ultimo;
i contatori Live ERS_LAP continuano ad aggiornarsi e ad azzerarsi al traguardo.
Fonte delle unità: [API Live Swofty](https://launcher.swofty.net/reference/std/live.html).

Il bridge Live v1 non esporta il limite di deploy del giro: senza contesto UDP
e limite verificato la barra resta indisponibile. Nessun limite dedotto dalla
potenza o dalla capacità batteria; nessuna modifica al bridge o nuova dipendenza.

### Formattazione

`cargo +stable-x86_64-pc-windows-gnu fmt -- --check`: passato.

### Cargo check

`cargo +stable-x86_64-pc-windows-gnu check --locked --all-targets`: passato.

### Clippy

`cargo +stable-x86_64-pc-windows-gnu clippy --locked --all-targets -- -D warnings`:
passato.

### Test

`cargo +stable-x86_64-pc-windows-gnu test --locked -- --test-threads=1`:
**256 passati, zero falliti/ignorati**. I due nuovi test fallivano prima della
correzione: potenza Live distinta dal limite energetico e fusione attraverso
il traguardo con 126.300 W/4 MJ e 350.000 W/13 MJ, inclusi reset e consumo
successivo di 500.000 J. Verificati anche timestamp e frame del canale Live.
Suite sorgenti mirata: 11 test passati.

### Build Release

Build GNU/LLVM passata con `--locked --release --bins` e
`--target-dir .cache/ers-deploy-fix/target`, Rust 1.99.1 e flag di Build.ps1.
I due EXE verificati sono installati in `target/release`, con hash identici
alla build isolata. I precedenti sono conservati nello stesso percorso come
`*.before-ers-deploy-fix-*.bak`; dettagli e SHA256 in
`.cache/ers-deploy-fix/install.json`.

Gioco e overlay preesistenti lasciati in esecuzione. La sostituzione è avvenuta
rinominando il vecchio EXE, senza terminare processi. L'overlay aperto usa ancora
il vecchio codice: chiuderlo con Exit e riavviarlo dal launcher abituale per
applicare la correzione. Il gioco può restare aperto.

### Benchmark sintetico sorgenti

`cargo +stable-x86_64-pc-windows-gnu bench --locked --bench sources
--target-dir .cache/ers-deploy-fix/target`: passato, 20.000 operazioni per caso.
Media/p95: normalizzazione Live **231,7/300 ns**, UDP-only **129,4/200 ns**,
Swofty-only **262,5/300 ns**, misto **427,7/500 ns**. Desktop e gioco non isolati;
nessuna misura di FPS, socket, mapping reale o rendering.

Log: `.cache/ers-deploy-fix/{fmt,check,clippy,tests,release,bench-sources}.log`,
`regression-before.log` e `regression-after.log`. `git diff --check`: passato.
La cattura esistente mostra frame in modalità Mixed durante la guida; questo
conferma il percorso interessato, non valida la correzione in pista. Resta da
confrontare la barra aggiornata con il gioco dopo il riavvio dell'overlay.

## Audit post implementazione — 6 dicembre 2026

Report completo: [RIE_AUDIT.md](RIE_AUDIT.md). Procedure e strumenti:
[RIE_VALIDATION.md](RIE_VALIDATION.md); piano personale con 16 prove:
[DATASET_GUIDE.md](DATASET_GUIDE.md).

Stato effettivo: nucleo deterministico utilizzabile con prime evidenze TT, non
piattaforma VRE completa. Coach causale, motore predittivo/strategico, adaptive
learning, orchestratore VRE e radio manager sono assenti. Radar/chime/banner e
indicatori ricevuti non equivalgono a queste macro-funzionalità. Nessuna
accuratezza reale di tali moduli è stata dichiarata.

### Correzioni e strumenti consegnati

- Interruzioni senza contesto conservate nel successivo frame normalizzato e
  riprodotte dal medesimo motore; vecchi file senza marker restano leggibili,
  ma non ricostruiscono retroattivamente assenze non registrate.
- Perdite della coda associate dal produttore al primo snapshot successivo alla
  perdita, senza attribuirle al dequeue di un campione precedente.
- Errori di frame non più ignorati con possibile cattura completa: diagnostica
  di analisi e footer incompleto, senza fingere equivalenza con un replay parziale.
- Apertura/header/flush del recorder sul worker RIE; handshake soltanto all'avvio
  per restituire errori di creazione. Test mapping isolati dalla sorgente reale.
- Crossing vietato con clock canale arretrato. Evidenze del primo motivo per
  giro, ancore temporali, versione algoritmo `rie-deterministic-2`, conteggi di
  canali allineati e timing effettivi del worker nella diagnostica nativa.
- `prepare`, `timeline`, `evaluate`, `compare`, `calibration-template`; profili
  offline con revisione/scope/motivazione e protezione degli split per gruppo/UID.
  Etichette umane inizialmente vuote; percentuali senza denominatore restano
  `null`. Osservazioni di guida manuali conservate senza inventare un detector.
- Batch `scripts/Validate-Rie.ps1`, self-check ripetibile
  `scripts/Test-RieValidation.ps1`, profilo sperimentale versionato e manifest
  vuoto in `validation`. Nessun auto tuning o applicazione automatica al live.
- Buffer geometrici riutilizzati: risultato della pista sintetica identico,
  verificato anche contro `artifacts/rie-demo-live.json` preesistente.
  Il supporto globale conta soltanto i giri che contribuiscono a punti
  ricostruiti, escludendo giri senza coordinate utilizzate.
- Nessuna dipendenza aggiunta; Cargo.lock invariato, niente AI/cloud. CSV
  telemetrici in `exports` esclusi dal controllo versione insieme alle catture.

### Formattazione

`cargo +stable-x86_64-pc-windows-gnu fmt -- --check`: passato.
Log: `.cache/rie-audit/fmt.log`.

### Cargo check

`cargo +stable-x86_64-pc-windows-gnu check --locked --all-targets`: passato.
Log: `.cache/rie-audit/check.log`.

### Clippy

`cargo +stable-x86_64-pc-windows-gnu clippy --locked --all-targets -- -D warnings`:
passato, senza soppressioni aggiunte. Un primo passaggio segnalava soltanto
`field_reassign_with_default` in un nuovo test; inizializzatore corretto.
Log finale: `.cache/rie-audit/clippy.log`; prima segnalazione conservata in
`clippy-initial-failure.log`.

### Test

`cargo +stable-x86_64-pc-windows-gnu test --locked -- --test-threads=1`:
**254 passati, zero falliti/ignorati**; 26 test RIE, 11 del nuovo validatore.
Inclusi round trip live/replay con contesto assente, errore recorder, ordine
delle perdite, clock invertito al traguardo, formule note, curvatura firmata,
delta non lineari, metriche con risposta nota, denominatori nulli, annotazioni,
assenze, split e regressioni esistenti Win32/protocollo/sorgenti.
Log: `.cache/rie-audit/tests.log`.

Self-check CLI/batch sintetico passato: 801 righe timeline, quattro tempi noti,
etichette vuote senza accuracy, ripetizione senza cambiamenti, rifiuto della
sovrascrittura e del leakage sia per gruppo/impronta sia per UID con file e
gruppi differenti. Tutti gli script PowerShell sottoposti a parsing; nessuna
asserzione di produzione indebolita. Log: `.cache/rie-audit/cli-self-check-final.log`.

### Build Release

Build GNU/LLVM dei due binari passata con `--locked --release --bins` e
`--target-dir .cache/rie-audit/target`. Rust **1.99.1**, Windows,
AMD Ryzen 5 7600, 12 processori logici; flag di link come in Build.ps1.
Log: `.cache/rie-audit/release.log`.

L'app dell'utente era in esecuzione da `target/release`; un primo tentativo di
benchmark/build in quella directory ha ricevuto `Accesso negato` sull'EXE.
Nessun processo dell'utente fermato: build/benchmark inizialmente isolati.
Alla verifica finale l'istanza preesistente risultava chiusa: i due EXE verificati
sono stati copiati anche in **`target/release`**, con hash identici alla build
isolata e copie precedenti conservate in `.cache/rie-audit/previous-*.exe`.
Il launcher ordinario usa quindi il codice aggiornato. Eseguite poi solo istanze
di prova con configurazioni separate e uscita temporizzata; app lasciata chiusa.
Packaging/dist/downloads non rigenerati.

SHA256 della build isolata verificata:

- `race-intelligence.exe`: `EEF435D3736C1E4BE270EBBC198B4D5042753BEEE72FEB1D41D5E2640A965D38`.
- `f1-halo-telemetry.exe`: `E684FF97900CE8C87FA416F3AFCE6F088ECECF9B298FBB6B92F25A15598E307B`.

### Replay e strumenti su dati reali

Entrambe le catture complete, zero perdite dichiarate, zero frame invalidi:

| Cattura | Osservazioni / raw | Ammessi / scartati | Tempi ammessi |
|---|---|---|---|
| `sessione-20261206-183001-859` | 82.635 / 109.614 | 2 / 3 | 77.134 e 76.861 ms |
| `sessione-20261206-194452-698` | 82.894 / 109.938 | 1 / 1 | 97.013 ms |

Gli stessi tempi del baseline precedente alle modifiche sono conservati. Replay
CLI reale a 100× passato: 82.635 frame, due giri ammessi. Timeline complete
esportate: 82.635 e 82.894 righe. Template con cinque e due candidati, **zero
giri etichettati come revisionati**. Valutazione e batch ripetuto con confronto
passati; metriche reali precision/recall/F1/MAE correttamente indisponibili.
Rianalisi finale con la build indicata sopra: report byte per byte identici ai
report precedenti alla correzione del conteggio di supporto geometrico.

Copertura osservata, senza trasformarla in accuracy o in campioni indipendenti:
51.257 input e 66.928 posizioni allineati su 82.599 osservazioni giro nella prima
cattura; 37.892 e 49.476 su 61.060 nella seconda. Include ripubblicazioni dello
Snapshot, non è un rapporto fra misure fisiche uniche.

Report/etichette/timeline locali: `.cache/rie-audit/real-*-final.json`,
`labels-real-*.json`, `timeline-real-*.csv`, `eval-real-*.json`.
Batch: `batch-baseline`, `batch-repeat` e rispettivi `summary.csv`/confronti.

### Benchmark CPU e allocazioni

Benchmark sintetici passati per intelligence, allocations, sources e parser.
Nessun carico di gioco; carico desktop non isolato. I risultati non
dimostrano una riduzione degli FPS né una latenza completa live.

| Caso | Prima | Dopo / verifica |
|---|---:|---:|
| Allocazioni/reallocazioni report con pista, fixture 801 frame | 1.053 | **50** (−95,3%) |
| Bytes totali richiesti dal report | 203.404 | 139.120 |
| Picco heap Rust vivo aggiuntivo del report | 81.004 B | 77.484 B |
| Ingest 801 frame, conteggio allocazioni | — | 32 chiamate; picco 91.507 B; nessun byte residuo nello scope |

L'allocator è strumentato solo nell'eseguibile benchmark; non misura heap
Windows/COM/GPU, working set o processi del gioco. Log:
`allocations-before-isolated.log`, `allocations-final.log` in `.cache/rie-audit`.
Il passaggio intermedio `allocations-after.log` contava 49 chiamate, prima di
aggiungere il conteggio esatto dei giri che supportano i punti ricostruiti.

Baseline CPU prima degli interventi: 77,8 ns/frame medi, p95 delle medie batch
87,5 ns. Dopo gli interventi, primo passaggio 175,3 ns/frame; tre ripetizioni
dirette 133,4–139,3 ns/frame, p95 delle medie batch 229,3–320,8 ns. Il lavoro
diagnostico è aumentato e i tempi sono rumorosi: **nessun miglioramento CPU
dimostrato**. Non confondere questi percentili con latenze dei singoli frame.
Report con pista 119–168 µs nelle tre ripetizioni; normalizzazione 155,8–196,6 ns
medi; serializzazione 1.141,5–1.427,2 ns medi. Log `baseline-bench.log`,
`bench-intelligence.log`, `bench-direct-1.log` … `bench-direct-3.log`.

Ultima build, `bench-intelligence-final.log`: ingest medio **93,4 ns/frame**,
p95 delle medie batch 120,8 ns; report 117 µs; normalizzazione 156,3 ns medi,
serializzazione 1.066,3 ns medi. Si conserva la variabilità sopra riportata;
il confronto col baseline non dimostra un miglioramento CPU.

Matrice sintetica finale, cinque esecuzioni per caso, `bench-intelligence-final.log`.
Pipeline comprende open/close/sync finale; replay con cache OS calda:

| Stage su 801 frame | Pipeline media / max ms | Replay medio / max ms | File B |
|---|---:|---:|---:|
| Pass-through | <0,001 / <0,001 | n/a | 0 |
| Analisi e report | 0,176 / 0,221 | n/a | 0 |
| Recorder raw | 5,133 / 7,426 | 7,497 / 8,247 | 1.191.287 |
| Recorder normalizzato | 5,023 / 5,553 | 9,272 / 9,903 | 662.469 |
| Analisi + raw + normalizzato + report | 8,045 / 8,784 | 9,809 / 11,202 | 1.853.558 |

Nel primo passaggio la pipeline completa impiegava 15,521 ms medi: variabilità
conservata nei log, non selezionata come prova di velocità del disco dal vivo.
Raw della matrice sintetici; “pass-through” è uno stage offline, non app nativa
con tutti i moduli disattivati.

Sorgenti sintetiche: UDP-only 182,1 ns medi, Swofty-only 265,1 ns, misto 390,0 ns;
parser Telemetry 49,76 ns/pacchetto su 2 milioni di operazioni. Sono operazioni
CPU senza socket/mapping reale/render/audio. Log `bench-sources.log`, `bench-parser.log`.

### CPU/RAM di un replay reale e misure mancanti

Una analisi offline Release della prima cattura, inclusi lancio e report:
713,985 ms wall; 21 campioni del processo; working set massimo **campionato**
7.544.832 B (7,20 MiB), private bytes 2.383.872 B (2,27 MiB); ultimo campione CPU
prima dell'uscita 468,75 ms. Sono una singola prova e limiti inferiori del picco
campionato, non il totale CPU finale o la RAM della live app. Log/nota:
`.cache/rie-audit/process-profile.json`.
Misura eseguita prima dell'ultima correzione del supporto geometrico; questa
cattura non ricostruisce una pista perché ha soltanto due giri ammessi.

### Overlay nativi: matrice sintetica finale

Dopo la chiusura dell'istanza preesistente, eseguite sette prove Demo TT e sette
prove UDP **sintetiche** in modalità gara, cinque secondi ciascuna, una ripetizione.
Scala 0,65, Halo Modern, limite 60 Hz, audio a zero; configurazioni separate
senza modificare quelle dell'utente. Nel TT Tyres resta intenzionalmente nascosto:
lo zero rendering del caso dedicato conferma la regola, non misura quel renderer.
La successiva matrice gara verifica anche Tyres visibile e tutti e quattro gli HUD.

| UDP sintetico gara | CPU processo % | Working set MiB | Picco private campionato MiB | Draw p95 ms | GPU p95 ms | RX→submit p95 ms | Cicli render |
|---|---:|---:|---:|---:|---:|---:|---:|
| Layout invisibili, RIE attivo | 0,68 | 58,71 | 74,42 | n/a | n/a | n/a | 0 |
| Halo | 1,93 | 71,82 | 82,10 | 3,23 | 5,91 | 9,92 | 283 |
| Tyres | 1,54 | 67,70 | 85,26 | 1,48 | 0,23 | 12,87 | 285 |
| Radar | 1,07 | 65,36 | 75,89 | 1,00 | 0,91 | 6,34 | 282 |
| Corners | 0,68 | 59,96 | 72,63 | 0,54 | 3,00 | 10,85 | 279 |
| Tutti | 5,55 | 73,96 | 91,62 | 13,05 | 9,56 | 18,22 | 283 |
| Tutti + recorder | 4,97 | 74,44 | 92,38 | 11,95 | 12,82 | 26,53 | 279 |

Zero errori di presentazione, zero perdite di coda e zero datagrammi malformati
in tutti i casi. CPU normalizzata sui 12 processori logici; GPU è un intervallo
timestamp, non una percentuale di utilizzo; RX→submit non è latenza ottica.
Prove brevi con startup/cache/contesa: il costo inferiore del caso recorder non
dimostra un beneficio dell'I/O. Con tutti gli HUD il draw p95 di circa 13 ms
si avvicina al periodo di 16,67 ms: prioritario un profilo più lungo a risoluzione
e layout effettivi prima di dichiarare un budget stabile o ottimizzare alla cieca.

Recorder Demo: 302 osservazioni, zero raw, completo. Recorder UDP sintetico
gara: 2.346 osservazioni, 2.345 raw, 4.415.953 B, completo, zero perdite/errori.
Per entrambi **analisi live/replay identiche**. Nessuna di queste catture è una
sessione reale né fa parte del dataset reale di valutazione.

Log, configurazioni, report e CSV: `.cache/rie-audit/native` e
`.cache/rie-audit/native-race-synthetic`. Il relay di prova cambia soltanto il
tipo sessione del generatore UDP esistente; non invia comandi al gioco. Queste
prove non misurano effetti sugli FPS di F1, audio riprodotto o utilità dei messaggi.
Restano da eseguire le ripetizioni lunghe con gioco/audio del piano personale.

Mancano sessioni annotate di gara/qualifica/FP/bagnato/mod e sorgenti Swofty-only
e miste rappresentative. Piano dettagliato pronto in DATASET_GUIDE.md.
Restano aperti validità tardiva History RIE, contesto fisico incompleto,
calibrazione empirica e macro-moduli assenti. Nessuna soglia promossa a validata.

## Correzione del conteggio giri — 6 dicembre 2026

Segnalazione reale: Time Trial con zero giri ammessi, sette scartati e
`recording false`. L'istanza era avviata senza opzioni di registrazione.

Riprodotto e corretto un errore temporale nell'adapter: il tempo di acquisizione
e l'età di un canale venivano troncati separatamente ai microsecondi. Con più
pacchetti dello stesso frame, il timestamp ricostruito poteva arretrare di 1 µs,
invalidando il giro come `sample_gap`. La quantizzazione ora usa offset assoluti
condivisi. Le soglie per lacune, invalidità, box e pause restano applicate.

Il test con pubblicazioni distanziate di frazioni di microsecondo riproduce
zero giri ammessi prima della correzione e quattro dopo.

La successiva cattura reale ha identificato altri falsi scarti:

- La distanza quantizzata può restare uguale mentre avanza il cronometro:
  non è un giro invalido. Si conserva il primo tempo osservato alla distanza,
  senza creare punti duplicati o spostare il delta verso l'ultimo campione.
- La scadenza temporanea dei metadati durante una pausa non crea una nuova
  sessione né cancella i giri conclusi. Il descrittore conserva l'identità già
  osservata; i frame mantengono le assenze. Metadati auto/gomme mancanti durante
  la guida continuano a escludere il giro; cambi noti separano i contesti.
- Cronometro e distanza possono aggiornarsi su tick adiacenti al traguardo.
  Il motore attende il passaggio spaziale, riconosce la partenza lanciata con
  cronometro zero ed elimina i campioni oltre il tempo finale ufficiale prima
  di verificare la copertura. Nessuna estrapolazione.
- Tutti i 329 pacchetti Session History locali esaminati riportavano `199`
  in alcuni numeri dei best lap. Questi campi inutilizzati non indicizzano gli
  array locali e non devono far scartare i record. Restano validati dimensioni,
  vettura, conteggi massimi 100/8 e bit riservati.

La diagnostica mostra adesso `Last rejected lap` e `Last rejected UDP`, inclusi
tipo di pacchetto e messaggio nel JSON. Aggiunto `Avvia-registrazione.cmd`, che
attiva registrazione e report con nomi univoci senza richiedere PowerShell
manuale. Provato il blocco dell'istanza già aperta e l'avvio effettivo con gli
argomenti corretti. I dati vanno in `exports` e il report si salva con Exit.

Replay della cattura reale completa
`exports/sessione-20261206-183001-859.f1rie`: 82.635 osservazioni, due giri ammessi
da **77.134 ms** e **76.861 ms**, riferimento 76.861 ms. Tre giri parziali o
interrotti restano esclusi; nessun frame non valido. Report corretto:
`exports/sessione-20261206-183001-859-analisi-corretta.json`. Non occorre ripetere
i due giri per recuperarli. Il replay usa i frame registrati; non rilegge i raw
con il nuovo parser. Il caso `199` è coperto separatamente nei test 2025/2026.

Verifiche finali: fmt, check all-targets, Clippy con warning negati e build Release
dei due eseguibili passati. Suite seriale completa: **238 test passati**, dei
quali 21 RIE e 55 protocollo. Durante il gioco il test che scrive il mapping
Swofty era escluso (237 passati); la suite completa è stata eseguita dopo la
chiusura del gioco e dell'overlay. Il test GDI ricorrente usava una bitmap fissa
più piccola dei controlli: il solo helper di test ora usa le loro dimensioni
effettive, conservando tutte le asserzioni e il rendering di produzione.

Benchmark sintetico finale, non isolato dal carico del gioco: ingest medio
86,6 ns/frame, p95 delle medie su batch 102,5 ns/frame; normalizzazione 174,1 ns,
serializzazione 1.055,5 ns; report 175 µs. Non misura gli FPS del gioco.
Log: `.cache/rie-real-fix-tests-complete.log`,
`.cache/rie-real-fix-tests-final.log`, `.cache/rie-real-fix-build-final.log` e
`.cache/rie-real-fix-bench.log`. Le prove precedenti restano nei log
`.cache/rie-lap-fix-*`. Validazione reale limitata a questa sessione TT;
altri circuiti, condizioni e feed Swofty restano da verificare.

Riaperto l'EXE Release aggiornato tramite il launcher con registrazione e report
attivi: `exports/sessione-20261206-185737-570.f1rie` creato e processo confermato.
Il gioco era chiuso: questo ultimo avvio verifica il recorder, non nuovi giri.
I contatori live ripartono dalla nuova sessione; i giri recuperati restano nel
report corretto precedente. Sintassi Package.ps1 e `git diff --check` passati;
pacchetti dist/downloads non rigenerati.

## Stato del primo incremento

Aggiornamento: **6 dicembre 2026**. Primo ciclo delle fondamenta deterministiche completato; piattaforma estesa ancora in sviluppo.

## Funzionante

- Contratto normalizzato indipendente da UDP, con identità, contesto, frame e anzianità dei canali; campi assenti espliciti.
- Worker RIE separato, coda da 64 elementi, `try_send`, perdite diagnosticate e giri interrotti dopo una perdita.
- Recorder manuale via CLI/opzioni app: raw UDP e osservazioni, formato v1, checksum, limite 256 MiB, nessuna sovrascrittura, footer e recupero parziale.
- Replay dello stesso motore, analisi offline, clock registrato, velocità 0,1–100, API per step e seek.
- Giri validi/completi, riferimenti nello stesso contesto, interpolazione spaziale, delta per microsettore, tracce input e separazione delle traiettorie.
- Media, mediana, MAD e deviazione standard campionaria; ricostruzione multi-giro con curvatura e curve provvisorie, ancora sperimentale.
- Stato nella diagnostica nativa e nel JSON, report esportabili e CLI di prova.
- Caricamento dei file ERS spostato dal receiver a un job dedicato: il test UDP ora conserva tutti i 108 datagrammi sintetici.

## Verifiche del primo incremento

Toolchain Rust 1.99.1 GNU, Windows, Ryzen 5 7600, 12 processori logici.

- `cargo fmt -- --check`, `cargo check --locked --all-targets` e Clippy con `-D warnings`: passati.
- `cargo test --locked -- --test-threads=1`: **231 test passati**, dei quali 16 nuovi RIE.
- Un precedente passaggio parallelo è fallito nel test grafico Win32 `switching_settings_pages_preserves_unsaved_values`, con `Control 144 ... ffffffff`. Il test isolato e l'intera suite seriale sono passati; causa grafica non stabilita.
- Build Release di entrambi gli eseguibili: passata. Sintassi di `scripts/Package.ps1`: valida; pacchetti dist/downloads non rigenerati.
- Demo matematica: 801 frame, quattro giri validi, riferimento 19.500 ms; analisi live e replay identiche nei test.
- UDP loopback: 108/108 datagrammi conservati, nessuna perdita della coda, report live/replay identici.
- Avvio nativo Release di 3 s in Demo con recorder: uscita 0, 168 frame renderizzati, zero errori di presentazione, 182 osservazioni registrate e riprodotte, cattura completa e zero perdite.
- CLI: demo, analyze, replay a 100× e acquisizione vuota controllata provati. Una cattura completa come file può contenere zero osservazioni se nessuna telemetria arriva.

Benchmark CPU sintetico finale: ingest 63,1 ns/frame medio, p95 delle medie su batch 64,7 ns/frame; normalizzazione di uno snapshot demo 98,1 ns medi; serializzazione di un'osservazione 874,3 ns medi; report con geometria 113 µs nel caso misurato. Non sono misure di FPS del gioco o latenza completa.

Log: `.cache/rie-tests-serial.log`, `.cache/rie-tests-parallel-failure.log`, `.cache/rie-release.log`, `.cache/rie-bench.log`. Prova nativa: `.cache/rie-native-final/summary.json` e relativi file. Demo esportata in `artifacts/rie-demo*`.

## Stato delle milestone e limiti

Discovery completata per questo incremento. Milestone 1–3 hanno un nucleo utilizzabile e testato con dati sintetici, ma non sono complete nell'estensione del master prompt. Mancano rotazione/compressione, SQLite, annotazioni integrate, database e correzione manuale delle curve, riferimenti fra sessioni, giro teorico e interfaccia grafica di replay/analisi. Milestone 8 ha i primi report e statistiche, senza dashboard dedicata.

Swofty-only resta acquisibile, ma il bridge corrente non fornisce al RIE cronometro e invalidità: non produce riferimenti. In modalità mista i frame Live non vengono equiparati a quelli EA. Il recorder conserva i raw UDP, non copie binarie del mapping Swofty. Le mappe sono traiettorie percorse, non mezzerie ufficiali.

La finestra di memoria conserva gli ultimi 32 giri per contesto e otto contesti; i conteggi omessi sono nel report. Configurazioni, condizioni complete e assistenze non sono ancora verificate: le differenze non costituiscono diagnosi di errore.

La validità dei nuovi riferimenti usa Lap Data osservato: manca la riconciliazione
delle invalidazioni tardive con Session History. Il tracker TT precedente rimane
invariato. La velocità passa dallo Snapshot in km/h interi; la maggiore precisione
float eventualmente disponibile in Swofty non è ancora preservata dal RIE.

Materiale ancora mancante: ulteriori sessioni reali annotate, catture UDP 2025/2026 con flashback e box, giri validi su circuito moddato e verifica della build Swofty effettivamente usata dal giocatore. La prima cattura TT reale è descritta sopra. Nessun modello ML addestrato, servizio AI o TTS attivato.

## Ripresa del lavoro

1. Leggere [uso e formato](RIE.md), [report del ciclo](RIE_CYCLE_REPORT.md), [matrice](DATA_CAPABILITIES.md) e [fonti](SOURCES.md).
2. Ampliare i due giri TT reali con almeno quattro giri puliti e casi di esclusione seguendo [DATASET_GUIDE.md](DATASET_GUIDE.md). È necessario guidare nel gioco.
3. Confrontare tempi e qualità della traiettoria con le sessioni reali. Calibrare soglie e misurare falsi positivi prima di aggiungere coaching.
4. Estendere il contratto ai canali fisici necessari e alla compatibilità di condizioni/setup. Poi implementare analisi della frenata e dell'acceleratore con evidenze.
5. Voce, strategie, profilo adattivo e LLM restano successivi. Non attivarli sopra dati non validati.

Le modifiche originali dell'integrazione Swofty sono preservate insieme al RIE
sul branch `feature/swofty-telemetry`. Catture reali, build e file di cache
restano esclusi dal repository.

## Report conclusivo RIE/VRE e verifica indipendente — 7 dicembre 2026

Salvato [RACE_INTELLIGENCE_STATUS_REPORT.md](RACE_INTELLIGENCE_STATUS_REPORT.md).
Analisi del codice senza modifiche applicative; le modifiche concorrenti del
gateway e di `test-sources` sono state preservate e incluse nella verifica finale.
Riferimento: `c12f107e733d100ded4a5ac4674ec9531cabe7ef` più working tree locale.
Confronto SHA256 dei sorgenti/script/manifest prima e dopo l'ultima suite:
zero variazioni. Nessuna installazione di binari o nuova sessione in pista
effettuata da questa analisi.

### Formattazione

`cargo +stable-x86_64-pc-windows-gnu fmt -- --check`: passato.

### Cargo check

`cargo +stable-x86_64-pc-windows-gnu check --locked --all-targets`: passato.

### Clippy

`cargo +stable-x86_64-pc-windows-gnu clippy --locked --all-targets --all-features -- -D warnings`:
passato.

### Test

Suite seriale con `--features test-sources`: **266 passati, zero falliti/ignorati**,
inclusi 29 test intelligence e 11 validation. Log finale `final-tests.log`.
Il primo passaggio aveva 261 passati durante le modifiche concorrenti, quindi
non identifica una baseline atomica; 259 è il conteggio storico pre-gateway.
Un successivo passaggio senza isolamento ha dato 250 passati e un fallimento
nel test TT UDP che leggeva il feed Swofty reale con F1_25 attivo, interrompendo
la suite prima dei gruppi successivi. La verifica finale con la nuova feature
passa anche con il gioco aperto; nessun processo del gioco è stato fermato.

### Build Release

Build GNU/LLVM dei tre binari passata, senza feature di test, con target
separato `.cache/status-report-20261207/current-target`. Passata anche la build
del commit iniziale esportato immutato. I tentativi intermedi bloccati dal
benchmark gateway ancora assente e dal riuso della cache fra due copie dei
sorgenti sono conservati nei log; non rappresentano l'esito finale della build.
SHA256 dei tre EXE in `final-binaries.json`; nessun EXE distribuito sostituito
da questa analisi.

### Benchmark

Passati intelligence, allocations, sources, parser e gateway. Working tree:
ingest medio 112,8 ns/frame, p95 delle medie batch 200,7 ns/frame; report 124 µs;
normalizzazione 155,4 ns e serializzazione 1.388,0 ns medie. Pipeline completa
801 frame, cinque esecuzioni: media 10,098 ms, massimo 18,605 ms; replay medio
11,519 ms. Allocazioni report: 50, contro 1.053 nella baseline storica; picco
heap Rust richiesto 77.484 B. Parser 140,13 ns/pacchetto; gateway locale a due
consumer: medie 15,499/16,656/16,367 µs per payload 64/1.448/4.096 B, zero errori.
Carico desktop/gioco/compilazioni non isolato: nessuna conclusione causale su
CPU, FPS o latenza ottica. Dettagli, percentili e confronto con la base immutata
nel report conclusivo.

### Replay reale e strumenti

Quattro file rianalizzati con `rie-deterministic-3`: 397.675 osservazioni,
445.176 raw, sette giri ammessi. Due TT completi e due file incompleti conservano
i tempi già recuperati. Il file `223928` ha `session_type=15` (Race, verificato
nella specifica EA locale p. 29), non FP1; `230605` ha `session_type=1`.
La gara produce tre giri ammessi, pista sperimentale da 931 punti/14 segmenti,
ma zero delta input disponibili nei due confronti: non è validazione geometrica
indipendente o del coach. Due valutazioni TT ripetute: zero giri revisionati,
metriche reali correttamente `null`. Replay reale a 100× passato, mantenendo
il file incompleto. Self-check CLI/batch sintetico passato; parsing di tutti
gli script PowerShell passato.

Log, riepiloghi e impronte: `.cache/status-report-20261207/`. I risultati finali
sono `final-results.json` e `isolated-current-results.json`; i passaggi intermedi
restano distinti. RIE deterministico con prime evidenze reali limitate; VRE,
coach, strategia, radio semantica e Adaptive Learning ancora mancanti.
