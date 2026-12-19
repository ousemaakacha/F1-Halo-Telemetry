# RIE v7.3 — UI/UX Usability Stabilization

Data: 14 dicembre 2026, Europe/Rome. Branch `feature/swofty-telemetry`,
HEAD `c7f03e8706057c237d9c8cc840f02caf961fe836`, modifiche locali non committate.

Correzioni UI implementate e verificate con controlli Win32 reali: scroll,
selezione per Capture ID, layout e comandi su fixture sintetiche isolate.
**434 test PASS, 0 falliti, 0 ignorati, 0 esclusi.** Nessuna nuova validazione
in gioco: il test manuale del pilota resta distinto dalle verifiche automatiche.
Validation Gate globale **CLOSED**. Fase 2 **CLOSED**.

## 1. Audit del codice e root cause confermate

Framework: Rust, controlli nativi Win32 e decorazione GDI; HUD Direct2D separato.
Non esiste un frontend web o un albero UI ricostruito per ciascun pacchetto.
`Panel::build` crea i controlli una volta, con HWND e ID numerici stabili.
`App::run` aggiorna lo stato del pannello una volta al secondo tramite
`App::update_status` (`src/app/mod.rs:478`, `:1306`). Il parser non ricrea finestre.
Il rebuild del Theme al cambio DPI conserva gli HWND.

| Problema | Causa riscontrata e percorso |
| --- | --- |
| Scroll dei testi Recorder/Storage | `Panel::recorder_status` e `Panel::storage_status` chiamavano `Panel::set`, che inviava sempre `SetWindowTextW`. Il controllo EDIT multilinea azzerava la prima riga visibile e la selezione del testo, anche a ogni refresh di stato. |
| Scroll del catalogo | `Panel::storage_status` eseguiva `LB_RESETCONTENT` a ogni revisione/ordinamento senza ripristinare `LB_GETTOPINDEX`, caret e anchor. La selezione veniva già cercata per ID; mancava la conservazione della posizione nella lista. |
| Catalogo poco leggibile | LISTBOX alta 66 DIP, caption su una sola riga, `WS_HSCROLL` ed estensione orizzontale fissa di 1400 pixel. L'ID era in fondo alla caption. |
| Sidebar/footer difficili da raggiungere | Scrollbar sul pannello principale e offset applicato a tutti i figli, inclusi navigazione e footer. Il layout wide riduceva le altezze mentre i font rimanevano dimensionati dal DPI. |
| Layout stretto Recorder/Storage | `ResponsiveLayout::map` usava la stessa trasformazione orizzontale per tutti i controlli di queste pagine, senza impilarli. General controls e footer appartenevano allo stesso contenuto virtuale. |

Riproduzione precedente alla correzione: test nativo
`periodic_recorder_refresh_preserves_the_native_text_view`, prima riga visibile
**2 → 0** dopo un solo aggiornamento `RecorderStatus.frames`. Dopo la correzione:
**2 → 2**. [Log originale](../.cache/rie-v7-3-ui-usability-20261214/baseline-scroll.log).

Diagnostics conservava già la prima riga tramite una correzione locale; ora usa
il percorso comune che conserva anche la selezione. Non sono state trovate
ricreazioni periodiche dei container o ID mancanti. Non è stato dimostrato un
ulteriore reset periodico autonomo del contenitore principale: non si attribuisce
al timer una chiamata a `navigate` che il timer non esegue. La vecchia navigazione
azzerava esplicitamente lo scroll; ora anche la posizione per pagina è conservata.
Nessun difetto di associazione ID nel backend Protect è stato dimostrato.

## 2. File modificati e confini

- [`src/app/panel.rs`](../src/app/panel.rs): creazione della viewport, aggiornamento conservativo dei testi, lista Storage, ripristino selezione/scroll, navigazione e DPI.
- [`src/app/panel/theme.rs`](../src/app/panel/theme.rs): viewport e chrome indipendenti, righe native owner-drawn, highlight e stato disabilitato visibili, focus e stampa GDI per verifiche fuori schermo.
- [`src/app/panel/layout.rs`](../src/app/panel/layout.rs): reflow Recorder/Storage, footer fisso e geometria condivisa con il painter.
- [`src/app/panel/usability_tests.rs`](../src/app/panel/usability_tests.rs): sei nuovi test nativi, dati esclusivamente sintetici e temporanei.
- Questo report e soltanto la sezione corrente di [`PROJECT_STATUS.md`](PROJECT_STATUS.md).

Riferimenti dopo la formattazione: `Panel::set` riga 779,
`storage_selection` 1057, `storage_status` 1081, `navigate` 708,
`change_dpi` 1506, `scroll` 1589; `Theme::resize` 167,
`ensure_visible` 309, `draw_capture` 504; `ResponsiveLayout::storage` 548,
`recorder` 598. Le copie originali sono conservate nelle evidenze locali.

**131 input compilati censiti: tre file UI esistenti modificati, un nuovo file di
test UI, 127 input invariati.** Backend, IPC, Recorder/Storage, engine, parser,
UDP, SessionKey, replay, gateway, Frame 2, dipendenze e registro compilato
Protected invariati. Nessun aggiornamento delle certificazioni storiche.

## 3. Scroll conservato durante i refresh

`Panel::set` evita scritture identiche. Per i quattro EDIT di sola lettura
Recorder, inventario, dettaglio e Diagnostics conserva `EM_GETSEL` e
`EM_GETFIRSTVISIBLELINE`, aggiorna il testo e ripristina selezione e prima riga.
Se il contenuto diventa più corto, il controllo applica i propri limiti naturali.
Non si sposta il focus e non si usa `EM_SCROLLCARET` durante il refresh.

La finestra principale ospita una viewport figlia stabile con scrollbar
verticale propria. Sidebar, selettore pagina e footer rimangono nel contenitore
fisso; la viewport ritaglia i propri figli. Le posizioni delle pagine si
conservano in DIP anche attraverso navigazione e cambio DPI. Il focus richiesto
tramite mouse/Tab rende raggiungibile il controllo nella sola viewport;
un controllo più alto della viewport viene allineato alla propria parte iniziale.
Nessun timer, refresh telemetrico o flusso dati è stato disabilitato.

## 4. Storage selection e righe leggibili

Conservata la LISTBOX nativa con selezione multipla, `LBS_EXTENDEDSEL`, stringhe
accessibili al controllo e comportamento mouse/tastiera di Windows. Le righe
owner-drawn hanno altezza 84 DIP: Capture ID in prima riga, stato e MiB nella
seconda, data UTC e frame nella terza. Le date mantengono il formato UTC
esplicito già usato dall'applicazione. Highlight persistente, bordo ciano e
rettangolo di focus distinguono la selezione anche quando si usa un pulsante.
Lista alta 288 DIP e nessuno scroll orizzontale obbligatorio.

Refresh e ordinamento salvano gli ID selezionati, l'ID della prima riga visibile,
caret e anchor; ricostruiscono la lista e li ripristinano per ID. Il numero di
riga non costituisce identità. Timestamp uguali hanno un ordinamento secondario
stabile per ID. Se l'ID scompare, la selezione si svuota; non viene selezionata
la riga che ne occupa il posto. Un cambio archivio svuota la selezione.
Se un inserimento nativo fallisce, elenco e mapping vengono svuotati insieme.
Dopo Protect il catalogo aggiornato conserva selezione e prima riga visibile.

## 5. Layout responsive

Sidebar stabile sulle finestre sufficientemente larghe e alte. Su finestre
strette o basse viene usato un selettore pagina nativo nello spazio fisso
superiore. L'area centrale scorre indipendentemente e il footer resta accessibile.
Recorder e Storage impilano i controlli quando la larghezza non consente le
colonne; General controls rimane nel rail laterale wide o sotto la pagina.
Non si comprimono verticalmente i controlli per farli entrare nella finestra.
Larghezza minima richiesta 360 DIP, altezza minima 480 DIP, entro l'area monitor.

Coordinate e dimensioni usano gli stessi estremi arrotondati al DPI, evitando
sovrapposizioni di un pixel. Ogni batch `DeferWindowPos` contiene soltanto figli
dello stesso parent. Colori, logo, Segoe UI e identità visiva conservati.
I pulsanti disabilitati mantengono la semantica nativa e hanno testo attenuato.

## 6. Sicurezza Protect, Open report e Delete

`Panel::storage_selection` restituisce esclusivamente gli ID delle righe native
realmente selezionate. Il dispatcher esistente in `src/app/mod.rs:1138` è
invariato: `protect(selected)`, `open_report(id)`, anteprima e token per Delete.
Nessuna risoluzione dal nome file, timestamp o riga precedentemente selezionata.

Rimangono invariati blocchi Protected/locked, cattura attiva/finalizzazione,
controlli di integrità, dipendenze, identità, lock e rivalidazione del cleanup.
`confirm_storage_delete` conserva elenco ID/file, avviso irreversibile e
**No come risposta predefinita**. Nessuna conferma o verifica è stata rimossa.
Il test integrato protegge soltanto l'ID selezionato fra tre catture sintetiche,
verifica gli altri ID non protetti e i file originali identici; l'anteprima
Delete del protetto è rifiutata. Nessun comando mutante sui dataset reali.

## 7. Test e risultati effettivi

Toolchain `stable-x86_64-pc-windows-gnu`, `rustc 1.99.1 (58cf8f9c3 2026-10-13)`;
LLVM esistente in `.cache/build-tools`, linker `rust-lld` come `scripts/Build.ps1`.
Tutti i target, i file temporanei e gli artefatti nuovi sono isolati nella cache
UI. Nessuna build ha sovrascritto la diagnostica V6-C o la release validata.

| Verifica | Risultato |
| --- | --- |
| `cargo fmt -- --check` | PASS |
| `cargo check --locked --all-targets` | PASS |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | PASS |
| Test mirati `--lib app::panel -- --test-threads=1 --nocapture` | 11 PASS; sei nuovi test nativi |
| `cargo test --locked --features test-sources -- --test-threads=1` | 434 PASS, 0 falliti/ignorati/esclusi, 22 suite |
| `cargo bench --locked --bench storage` | PASS; soltanto 20 catture sintetiche temporanee |
| `cargo build --locked --release` | PASS; `test_sources=false` |

La suite completa è terminata alle 14:28:20 CET; benchmark alle 14:30:40 CET,
poi comando Release alle 14:30:40 CET. Cargo bench aveva già compilato gli
artefatti Release richiesti: il successivo build ha verificato il target aggiornato.

Verifiche native effettivamente eseguite:

- 800 aggiornamenti di testo variabile e 100 callback di stato: prima riga, selezione del testo, offset della viewport, HWND, sidebar e footer invariati.
- 38 ricostruzioni inventario, ordinamento diverso, risultato Protect, rimozione della cattura e cambio archivio: selezione corretta per ID o svuotata.
- Catture con timestamp uguale e nomi simili: selezione con messaggi nativi mouse e freccia; Tab attraversa la viewport e mantiene il campo visibile.
- Protect con il payload del selezionato sul worker Storage reale, tre gruppi sintetici; Delete protetto disabilitato nella UI e anteprima rifiutata dal backend.
- Tutte le dieci pagine in 12 combinazioni native di dimensione/DPI: niente controlli fuori larghezza/contenuto o sovrapposizioni; footer nel client. DPI 96/120/144/192, larghezze 360–1920 DIP e altezze 480–1800 DIP, inclusi formati portrait.
- Ulteriore controllo leggibilità ID, altezza righe e pixel del bordo selezionato in cinque formati: 1180×780/96, 900×720/96, 540×960/96, 360×640/144, 1180×780/192.

Questi sono test con HWND, EDIT, LISTBOX e input Win32 reali; le chiamate di
refresh e i dati sono sintetici. I cambi DPI sono applicati al percorso del
pannello, senza pretendere una prova fisica di trasferimento tra monitor.
Le immagini sono render GDI fuori schermo dei controlli, non screenshot del
gioco o misure di guida. [Wide](../.cache/rie-v7-3-ui-usability-20261214/previews/storage-1180x780-96dpi.png),
[stretto](../.cache/rie-v7-3-ui-usability-20261214/previews/storage-540x960-96dpi.png).

Benchmark: scansione di 20 gruppi, 10 iterazioni, media **18,516 ms**,
minimo 17,757 ms, massimo 19,494 ms; picco heap contato 408.850 B, residuo 0 B.
Non misura FPS del gioco, latenza ottica o rendimento della UI in una gara reale.
[Comandi ed esiti](../.cache/rie-v7-3-ui-usability-20261214/candidate-build.json),
[log suite](../.cache/rie-v7-3-ui-usability-20261214/tests.log),
[log UI](../.cache/rie-v7-3-ui-usability-20261214/targeted.log).

## 8. Build candidata e SHA-256

Build ID: `rie-c7f03e870605-0.2.0-e27cd52c15d8a4a6-release`. App 0.2.0, algoritmo `rie-deterministic-7.3`, Frame 2,
Release GNU, dirty=true, `test_sources=false`.

Eseguibile esatto:

```text
C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-v7-3-ui-usability-20261214\target\release\f1-halo-telemetry.exe
```

SHA-256 app: `e36cc09e85f54ff1839531a755a1cca51da7e9892e1f146f00686118ae91ef61`.

CLI SHA-256: `b15eae7f5f48fa38b069f6c446d880664c2535614a020a064c8cced2a0f2e8bf`.
Gateway compilato nella candidata: `e0063d13ce8ff3b94d3856b4269e6033ca1f2ae6e31b4b82d3544184f079fddd`; non avviato o sostituito al
relay in uso. Il solo gateway lanciato dai test è quello temporaneo su porte
private del test automatico già esistente.

La candidata non è installata e il suo processo principale non è stato avviato.
L'unica esecuzione della CLI candidata è stata `build-info` offline.
[Metadati e hash](../.cache/rie-v7-3-ui-usability-20261214/candidate-build.json),
[mappa input](../.cache/rie-v7-3-ui-usability-20261214/source-content-map.json).

## 9. Conservazione e limiti residui

Conservati gli originali censiti, i dataset e i registri Protected, le due build
precedenti, le certificazioni e i gate. Il confronto include SHA-256, dimensioni,
mtime e identità dei file. Cronologia e prefisso di PROJECT_STATUS restano
byte-identici; cambia soltanto la sezione corrente. HEAD e branch invariati.
[Verifica di conservazione](../.cache/rie-v7-3-ui-usability-20261214/preservation-final.json).

Nessun avvio di F1 25, nuova registrazione reale, Reset acquisition, comando sul
gateway in uso, migrazione, copia o cancellazione di dataset reali. Nessun
Protect ripetuto sul Capture ID V6-C. I test Recorder/Storage usano soltanto
fixture temporanee proprie. Nessun commit/push o sviluppo Fase 2.

Resta il controllo manuale rapido della build candidata sulle abitudini del
pilota, incluso l'eventuale passaggio fisico fra monitor. Non sono stati
misurati FPS/latency con gioco attivo. Questa attività non rivaluta nuovi export
V6-C: la prova D rimane aperta secondo la documentazione precedente e i gate
restano CLOSED; le nuove verifiche UI non sono prove reali del lifecycle.

## 10. Test manuale rapido, massimo cinque verifiche

Usare [Avvia-candidata-UI.ps1](../.cache/rie-v7-3-ui-usability-20261214/Avvia-candidata-UI.ps1)
solo dopo la conclusione dell'eventuale prova diagnostica in corso. Lo script
rifiuta un'istanza già presente, verifica l'hash e non termina programmi.
Avvio provato in dry-run con `Start-Process` sostituito: nessuna app avviata.

Il launcher usa una **copia separata** delle preferenze: Recorder Disabled per
il solo test UI, archivio assoluto uguale a quello diagnostico esistente. IP,
porta e le altre preferenze provengono dalla copia; settings attivi e default
nel codice restano invariati. Lo storage non passa alla cartella della nuova
build. Non lanciare direttamente l'EXE da una directory di lavoro arbitraria:
il percorso storico `exports` è relativo alla directory di lavoro.
[Configurazione isolata](../.cache/rie-v7-3-ui-usability-20261214/manual-preview-configuration.json).

1. In Recorder e Diagnostics scorrere in basso e attendere almeno dieci refresh: prima riga e testo selezionato devono restare fermi.
2. In Storage scegliere un Capture ID, scorrere, usare Refresh e cambiare Newest/Largest/State: stesso ID selezionato; la riga visibile resta ancorata al suo ID.
3. Selezionare con clic, frecce e Tab: highlight evidente, ID intero, stato/MiB/frame/data leggibili senza scroll orizzontale.
4. Ridimensionare fra grande, media e stretta e, se disponibile, cambiare monitor/DPI: sidebar o selettore pagina stabile, footer sempre accessibile e pulsanti raggiungibili tramite la viewport.
5. Sul dataset già Protected verificare che Delete sia disabilitato; non premere Protect/Delete sui dati reali. L'esecuzione di Protect e il rifiuto Delete sono già provati sulle fixture sintetiche isolate.


## Build publication & Latest launcher

Fase E — 14 dicembre 2026, Europe/Rome. Implementazione permanente del workflow,
senza ricompilare o modificare la candidata UI gia verificata. I primi dieci
capitoli sopra rimangono il resoconto della fase UI precedente.

### Accesso corrente e build selezionata

Nella root del progetto e presente un solo collegamento ufficiale:
[**Avvia F1 ZEBBILEMETRY - Latest.lnk**](../Avvia%20F1%20ZEBBILEMETRY%20-%20Latest.lnk).
Il target e direttamente l'EXE originale, senza copiarlo o spostarlo.

| Campo | Valore selezionato |
| --- | --- |
| Build ID | `rie-c7f03e870605-0.2.0-e27cd52c15d8a4a6-release` |
| Versione applicazione | `0.2.0` |
| Commit base Git | `c7f03e8706057c237d9c8cc840f02caf961fe836`; dirty=true |
| EXE | `C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-v7-3-ui-usability-20261214\target\release\f1-halo-telemetry.exe` |
| SHA-256 | `e36cc09e85f54ff1839531a755a1cca51da7e9892e1f146f00686118ae91ef61` |
| Data compilazione/esito Release | `2026-12-14T13:30:40.8551574+00:00`; 14/12/2026 14:30:40 CET |
| Mtime EXE originale | `2026-12-14T13:30:34.6946612Z` |
| Scopo | `UI usability stabilization - test pilota` |
| Working directory | `C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\.cache\rie-v7-3-v6c-diagnostics-20261213\target\release` |
| Configurazione di avvio | `C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\builds\local\launch-profiles\ui-usability-20261214.settings.json` |
| Argomenti | `--config "C:\Users\akach\Documents\ChatGPT\F1 ZEBBILEMETRY\builds\local\launch-profiles\ui-usability-20261214.settings.json"` |
| Publication ID | `27a672e803c243d6919b78d00feef73e` |

L'EXE non contiene una risorsa FileVersion Windows: la versione viene identificata
tramite il `build-info` della CLI abbinata e gli hash della ricevuta QA. Non viene
eseguito l'EXE grafico per identificarlo. La data QA e distinta dalla mtime del
binario, che puo essere stato compilato anche durante la preparazione benchmark.

Il profilo e una copia permanente del profilo di test UI gia preparato:
Recorder **Disabled**, stesso archivio diagnostico assoluto. Settings attivi,
porte, gateway e Recorder in uso non sono stati modificati. Durante pubblicazione
e verifiche non e stato aperto il collegamento o avviata l'applicazione.
Il lancio interattivo spetta al pilota; la verifica automatica rilegge le
proprieta Shell Link e risolve i percorsi effettivi senza aprire Halo.
Per passare a una build diversa, chiudere normalmente l'istanza precedente:
l'app mantiene il blocco single-instance esistente. Nessun programma viene
terminato o riavviato dal sistema di pubblicazione.

### Implementazione permanente

- [`Aggiorna-build-latest.cmd`](../Aggiorna-build-latest.cmd): entry point nella root, percorso EXE esplicito, quoting degli argomenti e codice di uscita propagato. Nessuna ricerca della build per mtime o scansione delle cache.
- [`scripts/Publish-Build.ps1`](../scripts/Publish-Build.ps1): selezione, stato, elenco e rollback; non avvia l'app.
- [`scripts/BuildPublication.psm1`](../scripts/BuildPublication.psm1): hash SHA-256, identita CLI offline, verifica delle ricevute, COM Shell Link e transazioni.
- [`scripts/Build.ps1`](../scripts/Build.ps1): nuove directory target isolate; ricevuta `f1-halo-telemetry.validation.json` solo legata all'esito reale del workflow. `-Test -Bench` registra la build valida; `-PublishLatest` abilita tutti i controlli e richiede esplicitamente la promozione dopo il loro completamento.
- [`scripts/Package.ps1`](../scripts/Package.ps1), [`Measure.ps1`](../scripts/Measure.ps1), [`Measure-Sources.ps1`](../scripts/Measure-Sources.ps1): consumano il risultato JSON della propria build isolata; con `-SkipBuild` richiedono l'EXE esplicito, evitando di usare silenziosamente un vecchio `target/release`. Questi tre script non sono stati avviati in questa fase.
- [`builds/README.md`](../builds/README.md) e [`README.md`](../README.md): workflow e comandi correnti. `.gitignore` esclude soltanto il collegamento e il registro locale della macchina; gli script permanenti restano versionabili.

`builds/local/registry.json` conserva le registrazioni e la cronologia delle
selezioni, incluse evidenze QA, commit/dirty flag, hash, scopo e contesto di avvio.
Le ricevute sono salvate anche dentro il registro: rollback non dipende dalla
permanenza della copia originale della ricevuta in `.cache`. I binari e il loro
contesto di avvio devono invece rimanere disponibili nei percorsi registrati.
[Registro locale consultabile](../builds/local/registry.json).

Ogni nuova build ha un target distinto, anche se `CARGO_TARGET_DIR` era gia
impostata: viene usata come base per una sottodirectory univoca. Una
`-TargetDirectory` esplicita gia esistente viene rifiutata. Nessun comando build
ha quindi bisogno di sovrascrivere l'EXE pubblicato. Gli input vengono improntati
prima e dopo QA; un loro cambiamento impedisce la pubblicazione.

### Promozione sicura e selezione esplicita

La ricevuta deve attestare format, check, Clippy, test, Release e benchmark
superati. App e CLI devono corrispondere agli hash registrati; `build-info` deve
confermare Build ID, commit, versione, target GNU, Release e test_sources=false.
Ricevute incomplete/fallite, file mancanti o hash/identita diversi sono rifiutati.
La ricevuta UI precedente e supportata per importare questa candidata esatta.
Non e stato attribuito un nuovo Build ID al vecchio EXE dopo le modifiche script.

Il lock serializza le pubblicazioni. Registro e collegamento vengono preparati
in staging, verificati e sostituiti atomicamente sullo stesso volume. Un journal
con backup mantiene coerenti le due sostituzioni: un errore ripristina i file
precedenti; dopo un'interruzione il comando successivo recupera la transazione
prima di proseguire. I backup hanno estensione `.bin`, non sono ulteriori
launcher Latest. Reselezionare esattamente la candidata corrente e idempotente.
La pubblicazione non modifica le impostazioni del profilo; lo registra come
contesto di avvio e mantiene la working directory precedente se non si richiede
un cambio esplicito. La configurazione predefinita si richiede esplicitamente
con `-UseDefaultConfig`.

```powershell
# Build successiva: QA completa, nuova directory e promozione esplicita.
.\scripts\Build.ps1 -PublishLatest -Purpose "UI regression"
# Build valida registrata ma non promossa.
.\scripts\Build.ps1 -Test -Bench -Purpose "V6-C diagnostics"
# Selezione successiva della candidata tramite il suo percorso esplicito.
.\Aggiorna-build-latest.cmd "C:\percorso con spazi\release\f1-halo-telemetry.exe"
```

La prima pubblicazione richiede `-WorkingDirectory`; le successive ereditano il
contesto scelto finche non viene sostituito esplicitamente. Nessun aggiornamento
avvia l'applicazione o apre i gate.

### Verifiche effettivamente eseguite

**90 verifiche distinte PASS:** 50 publisher + 40 workflow. Le 50 del publisher
sono passate sia su Windows PowerShell 5.1 sia su PowerShell 7.6. I test workflow
verificano Build.ps1 tramite un compilatore stub soltanto in sandbox: non sono
nuovi test Rust, nuove build dell'app o validazione reale della telemetria.
La candidata UI conserva le sue prove originali. Eseguito anche il workflow
reale completo descritto sotto, con una nuova compilazione isolata.

| Requisito | Evidenza |
| --- | --- |
| Target corretto | Shell Link reale creato, riletto e confrontato con EXE/Build ID/SHA attesi; anche il collegamento effettivo nella root verificato. |
| Working directory | Percorso e argomenti/config confrontati esattamente; rollback ripristina anche questi campi. |
| Binario invariato | SHA/byte/mtime/identita degli originali e delle build UI/diagnostica/validata confrontati prima e dopo. |
| Build fallita | Errori in format/check/test/Clippy/Release/benchmark, input cambiati e ricevuta incompleta preservano Latest e registro byte per byte. |
| Errore durante pubblicazione | Lock reale sul file registro provoca il fallimento dopo il cambio del link; ripristino esatto del vecchio link. Recupero di una transazione interrotta verificato. |
| Percorsi con spazi | Veri `.lnk`, EXE, configurazioni, working directory e wrapper `.cmd` in sandbox con spazi; comando `.cmd` effettivo nella root eseguito con il percorso UI completo. |
| Nessun avvio automatico | Nessun `.lnk` aperto; CLI eseguita soltanto con `build-info`. Nei test workflow helper compiler e copie byte-identiche, senza processo Halo. |
| Nessuna selezione ambigua | Un solo Latest nella root; registrazione senza promozione e ripubblicazione identica non cambiano la selezione. |
| Dati e impostazioni | Dataset/Protected, manifest/sidecar, binari precedenti e settings attivi conservati. Nessun comando Recorder/gateway o operazione sui dataset. |

Eseguito inoltre **Build.ps1 reale end-to-end**, senza stub: format/check,
**434 test PASS / 0 falliti, ignorati o esclusi**, Clippy `-D warnings`, Release
GNU e **tutti e sette i benchmark PASS**. Ricevuta prodotta automaticamente e
registrazione automatica riuscita. Gli input sono rimasti identici durante QA.

La nuova build di verifica del workflow e
`rie-c7f03e870605-0.2.0-56ad305258099b62-release`,
SHA-256 app `97c606db39c83c0d4f93cfcf3a2ded56a9773c2b6cd9634d4f82638378a856c3`.
E registrata con scopo `Build publication workflow validation` e non e stata
promossa. Il launcher Latest e il suo SHA restano identici alla selezione UI
`rie-c7f03e870605-0.2.0-e27cd52c15d8a4a6-release`. La cronologia conserva una sola
selezione reale; il nuovo registro contiene anche la build verificata ma non
selezionata. Nessun programma Halo/F1 avviato; unit test e benchmark usano le
fixture e le porte private esistenti, con gateway in uso e dati originali invariati.
[QA reale e ricevuta](../.cache/rie-build-publication-20261214/actual-verification.json).

Eseguito anche un tentativo fallito sul vero comando root con ricevuta QA avente
test falliti: exit 1, collegamento e registro effettivi identici agli hash
precedenti. [Prova di conservazione Latest](../.cache/rie-build-publication-20261214/root-failure-preservation.json).
[Publisher PS5](../.cache/rie-build-publication-20261214/publication-tests.json),
[publisher PS7](../.cache/rie-build-publication-20261214/publication-tests-pwsh7.json),
[workflow](../.cache/rie-build-publication-20261214/workflow-tests.json),
[stato Latest](../.cache/rie-build-publication-20261214/latest-status.json),
[conservazione generale](../.cache/rie-build-publication-20261214/preservation-final.json).

### Consultazione e rollback

```bat
Aggiorna-build-latest.cmd -Status
Aggiorna-build-latest.cmd -List
Aggiorna-build-latest.cmd -Rollback
Aggiorna-build-latest.cmd -RestorePublicationId ID_DALL_ELENCO
```

Rollback rivalida app/CLI, hash e contesto prima di modificare il collegamento.
Questa e la prima selezione Latest reale: **non esiste ancora una candidata
precedente nel nuovo registro**. Il comando lo segnala senza modifiche.
Dalla seconda selezione il rollback precedente sara disponibile; quello verso
un ID specifico usa la cronologia consultabile. La funzionalita e gia stata
verificata con due percorsi distinti nella sandbox, senza promuovere o alterare
la build diagnostica originale per creare artificialmente una precedente.

Le certificazioni storiche, gli eseguibili originali e i registri Protected
rimangono invariati. Nessun commit/push. Validation Gate globale **CLOSED** e
Fase 2 **CLOSED**.
