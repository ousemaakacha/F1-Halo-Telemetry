# Primo ciclo — Race Performance Intelligence

Questo è il report storico del primo incremento. Per l'audit successivo,
254 test, infrastruttura di validazione, ulteriori evidenze e limitazioni,
vedere [RIE_AUDIT.md](RIE_AUDIT.md) e [PROJECT_STATUS.md](PROJECT_STATUS.md).

6 dicembre 2026. Consegnato un nucleo deterministico utilizzabile e riproducibile.
La piattaforma completa del master prompt resta in sviluppo.

## 1. Funzioni sviluppate

Registrazione esplicita di raw UDP e osservazioni normalizzate; replay offline;
giri ammessi/scartati; riferimenti nello stesso contesto; confronto per distanza,
microsettori e differenze degli input; statistiche robuste; traiettoria multi-giro
e curve geometriche provvisorie; diagnostica nativa, CLI e report JSON.

## 2. Milestone

| Milestone | Stato effettivo |
|---|---|
| 0 | Discovery e specifiche del primo incremento concluse |
| 1 | Nucleo recorder/replay/lifecycle funzionante; gestione storage estesa ancora aperta |
| 2 | Traiettoria e segmenti sintetici verificati; geometria sperimentale, database/correzioni da fare |
| 3 | Confronto spaziale nello stesso contesto funzionante; riferimenti esterni, teoria e storico da fare |
| 4–7 | Coach, battaglie, radio e strategie non implementati nel RIE |
| 8 | Primi report e statistiche; dashboard e debrief avanzato da fare |
| 9–10 | Profilo adattivo, ML, voce, setup e AI non implementati |
| 11 | Test e benchmark sintetici eseguiti; validazione reale aperta |

## 3. Architettura

Un modulo Rust nel crate esistente. `adapter` isola Snapshot dal modello RIE;
`analysis` gestisce lifecycle e confronti; `track` calcola geometria; `recording`
gestisce file e replay; `Worker` usa una coda limitata con invio non bloccante.
Nessun runtime web, nuovo framework o workspace. Il receiver e i quattro overlay
mantengono le interfacce precedenti. Un job separato carica i file ERS.

## 4. File creati

- `AGENTS.md`.
- `src/intelligence/{mod,model,adapter,analysis,track,recording,synthetic}.rs`.
- `src/bin/race-intelligence.rs`, `benches/intelligence.rs`, `tests/intelligence.rs`.
- `docs/PRD.md`, `SRS.md`, `RIE_DESIGN.md`, `DATA_REQUIREMENTS.md`, `DATA_CAPABILITIES.md`, `ROADMAP.md`, `TESTING.md`, `PROJECT_STATUS.md`, `RIE.md`, `DATASET_GUIDE.md`, `DECISIONS.md`, `TROUBLESHOOTING.md`, `CHANGELOG.md`, `SOURCES.md` e questo report.
- Artefatti locali sintetici: `artifacts/rie-demo.f1rie`, `rie-demo-live.json`, `rie-demo-replay.json`; log e prova nativa in `.cache/rie-*`.

## 5. File modificati

Modifiche funzionali RIE a `.gitignore`, `Cargo.toml`, `README.md`,
`src/lib.rs`, `src/telemetry/state.rs`, `src/udp/mod.rs`, `src/app/mod.rs`,
`scripts/Build.ps1`, `scripts/Package.ps1`, `docs/ARCHITECTURE.md` e `docs/VERIFICATION.md`.
La working tree conteneva già modifiche Swofty, HUD, parser/documentazione ed
esempi: sono state preservate e non sono attribuite a questo ciclo.
`cargo fmt` ha applicato le convenzioni esistenti. Nessun commit o push.

## 6. Decisioni

Matematica prima di AI; interpolazione rispetto ai metri senza estrapolazione;
mediana/MAD senza score artificiale; gruppi sorgente/frame conservati; esclusione
dei giri interrotti; limiti di memoria e disco dichiarati. File nuovi aperti in
esclusiva. `float_roundtrip` evita differenze numeriche fra live e replay.
Dettagli in [DECISIONS.md](DECISIONS.md).

## 7. Dipendenze

Nessun pacchetto aggiunto. Abilitata la feature `float_roundtrip` di `serde_json`
già presente, senza modificare il lockfile. Restano serde, serde_json, ruzstd e
le dipendenze Windows esistenti. Nessun modello, servizio cloud o API a pagamento.

## 8. Test

Fmt, check su tutti i target, Clippy con warning negati e build Release dei due
eseguibili riusciti. **231 test passati** con
`cargo test --locked -- --test-threads=1`, di cui **16 nuovi**. Comprendono delta
noti, interpolazione con campionamenti diversi, assenze, invalidità, box, pausa,
cautela, contatore TT invariato, cambi contesto, limiti, integrità e replay.

Il test reale del socket, con traffico sintetico, conserva 108/108 datagrammi e
produce lo stesso report del replay, senza perdite della coda. La prova nativa
Release in Demo per 3 s termina con exit 0: 168 frame renderizzati, zero errori
di presentazione, 182 osservazioni registrate e riprodotte, cattura completa.
Provati anche CLI demo/analyze/replay a 100× e registrazione senza dati in ingresso.

Un passaggio parallelo ha fallito il test GDI preesistente
`switching_settings_pages_preserves_unsaved_values`, con pixel `ffffffff`.
Il test isolato e la suite seriale passano; la causa esatta resta da indagare.
Nessuna asserzione o funzione grafica è stata indebolita per farlo passare.
`Build.ps1 -Test` esegue quindi tutti i casi in seriale, senza saltarne alcuno.
Lo script di packaging supera il controllo sintattico; gli archivi non sono stati rigenerati.

## 9. Benchmark

Windows, Rust 1.99.1 GNU, Ryzen 5 7600, 12 processori logici, Release.

| Caso sintetico | Media | p95 | p99 |
|---|---:|---:|---:|
| Ingest, 50 batch × 801 frame | 63,1 ns/frame | 64,7 ns/frame | 66,7 ns/frame |
| Normalizzazione snapshot demo | 98,1 ns/operazione | 100 ns | 200 ns |
| Serializzazione osservazione | 874,3 ns/operazione | 1000 ns | 1200 ns |

Per ingest i percentili sono delle **medie dei batch**, non latenze dei singoli
frame. Generazione del report con geometria: 113 µs nel singolo caso misurato.
Non includono socket, canale, disco, rendering o gioco. Nessuna inferenza sugli
FPS o sulla latenza ottica. La prova UDP prima della correzione non raggiungeva
i 108 datagrammi attesi entro il timeout; dopo la correzione li conserva tutti.
Non è stato eseguito un confronto controllato degli FPS prima/dopo.

## 10. Limiti

Recorder manuale, non compresso, 256 MiB; niente rotazione, retention, SQLite o
annotazioni integrate. Replay grafico e navigazione per giro/curva ancora assenti.
Ultimi 32 giri per contesto e otto contesti in memoria; omissioni esplicite.
Il raw Swofty non viene registrato; manca un cronometro affidabile Swofty-only
nel bridge attuale. Compatibilità completa di setup, fuel e condizioni non
verificata. Nessuna diagnosi fisica o attribuzione causale del tempo perso.
I nuovi riferimenti usano la validità osservata in Lap Data; manca la
riconciliazione tardiva con Session History. Il tracker TT precedente resta
invariato. La velocità dello Snapshot è quantizzata a km/h interi, anche per
Swofty; convertirla in f64/m/s non ricrea la precisione originale.

## 11. Sperimentale

Ricostruzione della traiettoria percorsa, curvatura XZ, curve e apex geometrici.
Tre giri ammessi con coordinate costituiscono il requisito iniziale; non una
validazione di accuratezza. Soglie e confini devono essere calibrati con dati reali.

## 12. Materiali mancanti

Catture reali 2025/2026 e moddate, video/annotazioni sincronizzate, dettagli di
vettura, setup, assistenze, periferica, condizioni e build Swofty. Mancano misure
di impatto durante il gioco e dataset etichettati per coach/battaglie/strategia.

## 13. Dataset

Quattro giri puliti per contesto, poi casi di invalidità, box, pausa e flashback.
Per gli eventi fisici servono sensori adeguati o evidenza indipendente. Separare
eventuali futuri insiemi ML per sessione/circuito. [Protocollo completo](DATASET_GUIDE.md).

## 14. Prove manuali richieste

Guidare in F1 25, attraversare il traguardo dopo l'ultimo giro da analizzare,
controllare i tempi ufficiali, gli scarti e la traiettoria. Ripetere per 2025,
2026 e circuito moddato con identità stabile. Testare i frame time del gioco
con e senza analisi/registrazione. Nessuna di queste prove è stata simulata
per dichiararla superata.

## 15. Uso

Usare gli eseguibili aggiornati in `target/release`; `dist` e `downloads` non
sono stati sostituiti. Per le catture reali creare `exports` e usare nomi nuovi:

```powershell
New-Item -ItemType Directory -Force .\exports | Out-Null
.\target\release\f1-halo-telemetry.exe --record-telemetry .\exports\sessione-01.f1rie --intelligence-report .\exports\sessione-01.json
.\target\release\race-intelligence.exe analyze .\exports\sessione-01.f1rie .\exports\analisi-01.json
```

Chiudere l'app con Exit per scrivere footer e report. Comandi, formato e
interpretazione dei risultati in [RIE.md](RIE.md).

## 16. Prossime attività

Validare le catture reali prima di estendere il coach. Completare canali fisici e
compatibilità, quindi analisi di frenata/accelerazione con evidenze, persistendo
statistiche e segmenti verificati. Solo dopo dati affidabili: battaglie, radio,
voce, strategie e AI opzionale. Stato operativo in [PROJECT_STATUS.md](PROJECT_STATUS.md).
