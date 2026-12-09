# Stabilizzazione RIE v6 — 9 dicembre 2026

La Fase 1 è stata eseguita nel codice e verificata localmente. **Il gate resta
CHIUSO:** mancano nuove sessioni di gioco sulla Release v6, verifica online,
endurance reale e misure FPS/frametime. Driving Coach, Adaptive Learning, radio
e AI non sono stati implementati. Non dichiarare completata la validazione
complessiva della Fase 1.

## Baseline e artefatti

Repository `F1 ZEBBILEMETRY`, branch `feature/swofty-telemetry`, HEAD
`f4d21cec71e2266ff28b12ff19fba1c49740ef34`, crate 0.2.0, Rust nativo Win32.
All'avvio erano già presenti la modifica documentale a PROJECT_STATUS e il
meta prompt non versionato: entrambi preservati. Nessun commit, push,
installazione, sostituzione di EXE o modifica alle catture originali.

Algoritmo nuovo **`rie-deterministic-6`**; schema Frame/recording v2 invariato,
estensioni opzionali additive. Rust 1.99.1 GNU, LLVM locali in
`.cache/build-tools`; Release senza feature `test-sources`.

Artefatti di questa esecuzione:
`.cache/rie-stabilization-20261209-7390d665/`.
`initial-status.txt`, `initial-doc-diff.patch`, `initial-meta-prompt.md` e
`source-before.json` conservano lo stato iniziale. `originals-before.json`
contiene dimensioni, mtime e SHA-256 dei 33 originali A–D/binari;
`additional-originals-before.json` protegge altri 63 file storici e binari
dell'audit precedente. Configurazioni A–D originali sono nell'audit
`.cache/meta-prompt-rie-20261209-90982864/`. Input, hash per segmento e comandi
completi sono nei JSON di questi due insiemi, senza riscrivere gli originali.

Il [meta prompt](META_PROMPT_RIE_UNIFICATO_2026-12-09.md) è stato autorizzato
esplicitamente dall'utente per questa esecuzione; handoff e chat storiche
rimangono evidenze, non autorizzazioni autonome a installare o pubblicare.

## Inventario BUG/IMP e verifica separata

| Area | Implementazione effettiva | Verifica locale | Verifica reale nuova |
|---|---|---|---|
| BUG-001 Flashback | IMPLEMENTED nel dominio EA: target preservato anche con HUD Live; rollback v5 riusato. PARTIAL Swofty-only: target non disponibile | PASS parser/fusione/adapter, 35 regressioni lifecycle e catture storiche | NOT TESTED v6 in gioco |
| BUG-002 pausa/ripresa | IMPLEMENTED separazione HUD/timing EA e deduplica delle pubblicazioni. PARTIAL Live-only senza clock | PASS pausa sintetica 60 s nel percorso parser→fusion→Frame→Engine→recorder→replay; pubblicazione reale ai due consumer testata | NOT TESTED v6 in gioco |
| BUG-003 contatori | IMPLEMENTED scope/epoca, baseline/finale/delta campionati e reset espliciti | PASS reset, baseline assente, catture consecutive; terminale A spiegato | Nuovi confini reali da verificare |
| IMP-001 evidenza | IMPLEMENTED primo rifiuto con regola/canali/identità/età; fusion rejection nominati; retention e readiness | PASS suite e replay; conservati tutti i JSON path delle differenze | Catture v6 richieste per spiegare il nuovo routing reale |
| IMP-002 ordine/duplicati/tardivi | IMPLEMENTED esistente riusato: sequenze, wrap, UID ritirati, eventi condivisi, buffer 64 stamp, History e FLBK tardivi. Nessun nuovo riordinatore | PASS protocollo/foundation/lifecycle/UDP; 16 replay normalizzati e 10 raw | Jitter/perdita reali non misurati sulla v6 |
| IMP-003 multiplayer | IMPLEMENTED per il contratto verificabile: flag rete e permessi per 24 auto, freshness, sorgente, unknown e analisi locale preservata. PARTIAL per validazione online/famiglie remote future | PASS offset indipendenti 2025/2026 e degradazione | NOT TESTED online; nessun bypass |
| Recorder/overlay | IMPLEMENTED preesistenti preservati; aggiunto fix per segnale lifecycle sotto contesa | PASS controlli/budget/rotazione/shutdown/Win32 e cinque smoke nativi | Automatic/endurance e FPS reali NOT TESTED |
| Coach/Adaptive/AI | OPEN, Fase 2 non avviata | Non applicabile | BLOCKED dal gate |

## Cause provate e limiti

### B: il dominio analitico seguiva la visibilità HUD

Prima `SourceManager::fuse` poteva sostituire l'intero snapshot EA con Live
quando `udp.driving(now)` era falso. `udp::publish` inoltrava quello stesso
snapshot al RIE. Il normalized B contiene 261.381 frame UDP e 25.416 Swofty,
19 sequenze di sorgente/contesti e 30 eventi selezionati nella timeline.
Ai passaggi osservati il flag pausa coincide con il fallback/rientro della
sorgente, insieme a perdita/ripristino di clock EA e History.

`B-source-events.json` conserva le osservazioni; `B-boundaries-vs-raw.json`
le associa temporalmente ai raw, senza equiparare gli indici dei frame:
18 confini interni hanno raw prima/dopo con **lo stesso UID EA**; il primo
inizio non ha prefisso raw precedente osservabile. Il normalized passa fra
UID EA `14433947957998463416` e UID produttore Live `68543178923890`, con
generazione indipendente Live. La frammentazione è quindi spiegata da un
confine di pubblicazione provato. Questo non attribuisce automaticamente
ogni singolo rifiuto B allo stesso problema: box, attività, invalidità e gap
restano valutati sulle loro evidenze.

Adesso gli HUD conservano il fallback automatico. Il RIE trattiene il dominio
EA già osservato fino a fine/confine EA o reset. Nel misto compatibile usa gli
arricchimenti ammessi e preserva Lap/attività EA, copie UDP, UID e clock.
Poll Live senza nuove osservazioni EA aggiorna lifecycle/acquisizione senza
produrre frame analitici EA scaduti. Invalidazioni del parser sono inoltrate.
`udp::publish` ha consumer distinti e una regressione diretta per questa scelta.

Scelta conservativa esplicita: mero silenzio EA non autorizza un passaggio
analitico a UID Live. Una nuova sessione soltanto Swofty dopo EA silente
richiede fine EA osservata o reset/riavvio acquisizione. Il fallback HUD
continua. Nessuna unione di clock/UID indipendenti è stata aggiunta.

### C/D: prerequisiti assenti e provenienza

Live espone lap timer/invalidità soltanto con maschere appropriate. Il percorso
pubblico/bridge usato non espone un clock compatibile di sessione, key stabile
del tracciato, History completa o target FLBK. Countdown e lap timer non sono
stati rinominati come clock EA; nome e lunghezza non sono stati promossi a ID.
Fonti, versioni e SHA SDK in [SOURCES](SOURCES.md).

Pausa GameSignal senza prova temporale resta `pause_resume_unverified`.
Zero FLBK RIE non prova zero Flashback eseguiti. D/giro 3 resta 70.968 ms,
Provisional, Coherent, escluso soltanto per `unknown_track_identity` e senza
riferimento confermato. Un mapping futuro non dimostra da solo conferma o
idoneità al coaching.

Corretto anche un errore concreto di provenienza: l'attività Lap Live era
marcata UDP. Ora è Swofty; nel misto il percorso analitico conserva invece
l'attività originale EA. Pausa da Session/Status usa la sorgente corretta e,
nel misto, lo Status UDP originale. Le catture normalizzate storiche non
vengono riscritte o rietichettate retroattivamente.

### A: 340.100 ricevuti osservati, 340.101 raw salvati

`A-terminal-order.json` conserva il terminale originale: ultimo Frame a
1.103.849.361 µs, ultimo raw a 1.103.866.002 µs, seguito dal footer.
Gli ultimi due raw sono BUTN, stesso UID `8597000188167635369`, frame 48351,
overall frame 48781 e clock 804,126953125 s. Il secondo passa dal ramo
duplicati senza una nuova pubblicazione analitica utile.

Nel receiver il raw viene accodato prima dell'incremento `network.received`;
la diagnostica cumulativa viene campionata dagli snapshot pubblicati.
L'ultimo datagramma resta quindi nel recorder, senza aggiornare la fotografia
cumulativa finale. La differenza di uno non è prova di perdita di rete e non
va corretta forzando l'uguaglianza. Non spiega da sola tutte le 241 differenze
raw/normalized A già note, che restano un confronto distinto.

### Recorder: contesa sul segnale lifecycle

La prima suite sulla revisione finale ha riprodotto un timeout di Automatic:
`RecorderFeed::observe` poteva scartare l'unico segnale con `try_lock`.
Sostituito quel solo accesso con lock breve di copia sul **worker RIE**, mai
sui thread UI/UDP; nessun I/O sotto lock. Test di contesa verifica che SEND
non venga perso. La suite finale completa successiva è passata.
Il campionamento diagnostico rimane esplicitamente best effort.

Una pausa offline EA silente non è conoscibile anticipatamente tramite un
segnale Live non abbinato. Automatic può raggiungere il timeout 30 s; per la
prima pausa lunga usare Manual. Il lifecycle non promette una prova che manca.

## Changelog e compatibilità

- `telemetry::sources`, `udp`, adapter e worker: separazione delle pubblicazioni,
  deduplica EA, provenienza e motivi di fusion rejection, contatori distinti HUD/RIE.
- `intelligence::acquisition`: scope per epoca e finestra cattura con snapshot
  baseline/finale congelati; delta nullo con reset/wrap/epoca diversa o baseline
  assente. I confini campionati non equivalgono all'esatta ammissione raw.
- Engine v6: primo `RejectionEvent` con requisito ed evidenza; readiness per
  sessione; istogramma motivi dei soli giri trattenuti. `discontinuities` conta
  `Engine::interrupt`, non tutti i motivi `sample_gap`/`progress_reversed`.
- Politica provisional invariata; aggiunti `confirmed_reference_eligible` e
  `confirmed_reference_sequence`, che richiedono anche Confirmed. Non sono un
  gate sufficiente per coach/apprendimento.
- Parser 2025/2026: rete Session e privacy Participants per slot, unknown
  preservato. Public non prova ricezione; Restricted non cancella i propri
  canali fisici. Nessuna nuova analisi fisica remota o bypass.
- Timeline CSV passa da 41 a 50 colonne, prefisso invariato. Usare gli header.
- Build.ps1 ricava il target reale da Cargo metadata e verifica l'EXE; risolto
  il percorso stampato errato con `CARGO_TARGET_DIR`.

Schema binario v1/v2 e vecchi Frame restano leggibili. Le nuove proprietà del
report sono additive, ma consumatori con schema chiuso devono aggiornarlo.
Le registrazioni nuove possono occupare più spazio e ruotare prima; budget e
limiti restano espliciti. Nessun cambio a soglie gap 250 ms, distanza 50 m,
allineamento 50 ms o retention otto contesti; nessuna nuova dipendenza.

## Verifiche finali sulla revisione congelata

Comando: `.\scripts\Build.ps1 -Test -Examples -Bench`, con
`CARGO_TARGET_DIR=.cache/rie-stabilization-20261209-7390d665/target`.
**9 dicembre 2026, 13:43:42–13:46:21 Europe/Rome**.
`final-build-second.log`, `final-build-result.json` e
`final-source-before-checks.json` identificano la revisione.

| Verifica | Esito |
|---|---|
| rustfmt check | PASS |
| cargo check --locked --all-targets | PASS |
| cargo test --locked --features test-sources -- --test-threads=1 | **365 PASS, 0 falliti, 0 ignorati** |
| Clippy all-target/all-feature, -D warnings | PASS |
| Release ordinaria + esempi | PASS |
| Sei benchmark | PASS |
| Preservazione revisione e originali | PASS: 100 file congelati e 96 originali/binari invariati; meta prompt iniziale invariato |

I tentativi intermedi sono conservati: fixture HAVE corretta da bit 31 a 35;
test metadata adeguato alla coda limitata; numero colonne CSV aggiornato;
aspettativa sorgente Mixed corretta. Il timeout Automatic ha prodotto il fix
e il test di contesa sopra, senza aumentare il timeout per nasconderlo.

Prestazioni **sintetiche**, senza criterio FPS reale soddisfatto:

| Misura | Risultato |
|---|---|
| Engine, 50 batch × 801 Frame | media 621,2 ns/Frame; p95 batch 782,3; p99 923,1 |
| Normalizzazione snapshot | media 344,4 ns; p95/p99 400 |
| Report con pista | 87 µs |
| Heap Rust richiesto Engine 801 Frame | picco 169.715 B, residui 0; esclusi heap OS/COM/GPU |
| Mixed HUD + analisi, CPU | media 631,2 ns; p95/p99 700 |
| Recorder, rotazione forzata / sessione simulata | 17 / 20 segmenti; tutti verificati |
| Stop request / drain-save-verify | 0,2–0,7 µs / 12,261–13,765 ms nei tre run |
| Parser Telemetry | 53,48 ns/pacchetto, 2 milioni di parse |
| Gateway locale, due consumer | medie 14,700–14,964 µs; 15.000 input, zero errori uscita |

Confronto storico disponibile non controllato: audit v5 Engine 616,6 ns/Frame,
heap 168.995 B. Le differenze di microbenchmark non misurano il gioco; nessuna
promessa di assenza di regressione FPS. Crescita delle rotazioni dipende anche
dal payload additivo. I limiti sintetici non sostituiscono endurance reale.

## Smoke nativi e parità della stessa revisione

`native-smoke.ps1` usa i nuovi EXE, configurazioni/porte isolate, quattro HUD
abilitati e simulatori dichiarati. Nessun feed di gioco sovrascritto; nessuna
istanza utente terminata. Cinque casi di circa 6 s, tutti exit 0 e zero errori
di presentazione; Demo ricrea il device. Nessuna ispezione ottica o prova audio
in gioco dichiarata.

| Caso | Frame RIE / raw | Parità intero analysis per-file → replay v6 |
|---|---|---|
| UDP sintetico | 2.892 / 2.892 | PASS esatto |
| Swofty sintetico | 369 / 0 | PASS esatto |
| Mixed sintetico | 3.181 / 3.177 | PASS esatto |
| Demo | 362 / 0 | PASS esatto |
| Waiting | Nessuna telemetria, zero rendering | PASS attesa; parità non applicabile |

Le quattro catture sono complete, senza perdite né errori. Il misto conserva
il breve contesto Live iniziale prima del primo EA; non lo unisce a posteriori.
Gli Start CLI precedono il primo campione contatori: baseline non osservata e
delta indisponibile sono corretti; i test Start/Stop consecutivi verificano
invece baseline note. Evidenze: `native-smoke/same-revision-parity.json` e
`verified-summary.json`, run, manifest e diagnostiche. Tutto sintetico.

## Replay storici e raw: confronti distinti

`compare_regressions.py` riesegue 16 normalized (A–D + 12 storiche) e dieci raw
(A/B + otto storiche), con CLI v5 preservata e v6 finale. Configurazioni A–D
originali, nessuna tolleranza numerica, lettura JSON con chiavi duplicate e
numeri non finiti respinti. `regression-commands.jsonl` registra comandi/exit/
durate; `regression-results.json` riepiloga. Tutti i cambiamenti sono conservati
nei file `*-differences.json`, con percorsi e valori; `*-residual.json` contiene
quanto resta dopo la sola proiezione documentata del report v6 sul contratto v5.

La proiezione ammette esclusivamente versione algoritmo, evidenza/requisito,
readiness, riferimenti confermati, istogramma motivi e tre nuove note sui limiti.
Le aggiunte non significano identità integrale tra v5 e v6. I risultati storici
non validano la nuova scelta di sorgenti: i Frame storici sono già normalizzati.

**Tutti i 26 confronti PASS**, zero differenze residue. Le differenze integrali
normalized A/B/C/D sono rispettivamente 29/113/28/34; raw A/B 29/58: sono
aggiunte dichiarate e versione, non uguaglianza integrale v5/v6. I 96 originali
protetti e i 100 file congelati sono invariati a fine verifica:
`final-integrity.json`, con SHA-256/dimensioni/mtime degli originali verificati.
I risultati precedenti dell'audit documentale restano conservati.

Durante i poll senza dati EA, il routing HUD non genera una riga di Frame:
il CSV non è uno storico esaustivo di ogni polling HUD. Acquisizione/fusion
counter e canali nei Frame descrivono i rispettivi punti di osservazione,
senza inventare una timeline più completa di quella registrata.

| A–D normalized v6 | Ammessi / rifiutati | Pause / verificate | FLBK / rollback | Contatore discontinuità |
|---|---|---|---|---|
| A | 7 / 1 | 9 / 9 | 1 / 1 | 0 |
| B | 2 / 24 | 19 / 0 | 0 / 0 | 1.625 |
| C | 0 / 1 | 3 / 0 | 0 / 0 | 1.690 |
| D | 0 / 3 | 4 / 0 | 0 / 0 | 3.017 |

A resta positivo; il giro Flashback resta escluso. B/C/D non vengono
artificialmente riparati dal replay. Identificazione C/D da confronto dei run
interi, non dal solo nome export; vedere il meta prompt per i prefissi esatti.

Raw A/B esercitano parser/stato/adapter, senza mapping Live o cadenza originale.
Raw B conserva 221.434 datagrammi, 199.766 frame, 4 ammessi/5 rifiutati, 8/8
pause verificate, due contesti. Il suo contatore discontinuità zero non cancella
`sample_gap`/`progress_reversed` dei giri rifiutati. Raw A non è identico al
normalized originale: rimane il confronto storico con 241 differenze documentate.
Raw C/D non applicabile: zero datagrammi. Integrità storica incompleta e marker
di perdita, inclusi i 105 input persi nel TT storico, non vengono cancellati.

## Release consegnata e prossima prova

Directory reale: `.cache/rie-stabilization-20261209-7390d665/target/release/`.
Binari 0.2.0, algoritmo RIE v6, configurazione ordinaria, nessun `test-sources`:

| EXE | SHA-256 |
|---|---|
| f1-halo-telemetry.exe | `9875f3449c4e3f23f15aa19f92eb37d1a3f506b4baecbea363afea4d408965ed` |
| race-intelligence.exe | `d8aa46b4458a62f5b2702a7c58b3b83a32d4be8290c02703eb520eafc728c69a` |
| f1-telemetry-gateway.exe | `433e2d515d6754e1c9fd31e2ab3fdd8f0dfb0c184e2578d125f38dd174ec1afb` |

Avvio del nuovo EXE, senza installare sopra quello storico:
`Avvia-RIE-v6.cmd` nella directory degli artefatti. Chiudere prima la vecchia
istanza con Exit. Preferenze attualmente lette: loopback 20778, Manual,
directory `exports`; `gateway.json` inoltra 20777 → 20778/20779. Non cambiare
porte a caso né assumere che il launcher precedente selezioni questa Release.

Protocollo minimo aggiornato in [DATASET_GUIDE](DATASET_GUIDE.md): due catture
UDP TT e modded UDP+Live con pause, successiva conferma e Flashback consentiti;
poi Live isolato dal solo ingresso UDP diretto e documentazione del degrado.
Servono manifest, tutti i segmenti, run/diagnostica e note/video indipendenti.
Seguono interruzione controllata, lifecycle/endurance, rete e misure del gioco.
Non richiedere nuove prove per recuperare dati già disponibili nelle catture.

Il gate [RIE_STABILIZATION_GATE.json](RIE_STABILIZATION_GATE.json) distingue
verifiche locali e reali per modalità. Per riaprire lo sviluppo Fase 2 servono
prove reali della nuova revisione, parità completa sulla stessa revisione,
degrado controllato delle capacità mancanti e dati Confirmed con identità,
condizioni e annotazioni sufficienti al primo esperimento coach. Le limitazioni
Swofty restano nella matrice; nessuna modalità viene rimossa per rendere verde
il risultato.
