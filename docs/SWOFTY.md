# Telemetria multi-sorgente

## Dominio analitico v6 — 9 dicembre 2026

Il fallback degli HUD resta automatico. Il RIE conserva una sessione EA già
osservata fino a fine/confine EA o reset; un polling Live senza nuova osservazione
EA non registra copie analitiche scadute. Il misto compatibile resta arricchito
da Live, con Lap e attività EA originali. Nessuna equivalenza di UID/clock/slot
viene introdotta. Una nuova sessione esclusivamente Live dopo EA silente richiede
fine EA osservata o riavvio/reset dell'acquisizione; non basta attendere un TTL.

Nelle interfacce pubbliche ricontrollate il 9 dicembre, `time_left_s` e
`duration_s` non sono un clock di sessione EA. Il bridge usato non espone key
stabile del circuito, History completa o target FLBK. Pausa GameSignal senza
prova di continuità resta non verificata. L'attività Lap Swofty è ora marcata
Swofty, con frame/età propri. Nessun campo mancante viene sintetizzato.

Automatic conserva la key analitica, ma una pausa offline non segnalata da EA
non è conoscibile anticipatamente: dopo 30 s può chiudere per disconnessione.
Per la prima prova di pausa lunga usare Manual. Validazione reale della nuova
Release ancora richiesta: [report](RIE_STABILIZATION_REPORT.md),
[protocollo](DATASET_GUIDE.md).

## RIE foundation v4 — 7 dicembre 2026

Il bridge v1 trasporta già `SwoftyLiveCarDetail`: ora il reader normalizza
LAP_TIMES/PROGRESS e validità, soltanto con maschere presenti, vehicle ID
concordante e stato pit disponibile. WORLD fornisce coordinate/velocità nel
proprio dominio; non inventa un orientamento per il radar. SPEED conserva il
float in m/s nel Frame; STEER è opzionale. L'ABI resta invariata e gli offset
di steering, WORLD, running/last lap e validità hanno nuovi assert C compilati
contro l'SDK pubblico locale. Le fixture ABI rigenerate in cache sono identiche
a quelle conservate nel repository.

Questa disponibilità non certifica Swofty-only: build senza LAP_TIMES, identità
pista stabile o altri prerequisiti restano escluse dai riferimenti. Il nome
pista non sostituisce una key e il vehicle ID non diventa un indice EA.
Le note iniziali sotto che indicano lap clock non normalizzato descrivono
l'incremento precedente. La nuova [matrice](DATA_CAPABILITIES.md) distingue
interfaccia pubblica, gruppo letto e campo effettivamente disponibile.

Nel misto l'HUD conserva la propria priorità Live; il RIE usa gli input UDP
originali per il cronometro EA. Nessun nuovo accesso alla memoria del gioco,
hook, injection, bypass o FORCE. Le capacità continuano a dipendere dalle
[interfacce pubbliche](https://launcher.swofty.net/reference/std/live.html)
e dalle maschere verificate della build. Verifica in pista ancora necessaria.

## Analisi e piano

Verifica delle fonti: 6 dicembre 2026. Branch: `feature/swofty-telemetry`.
Il progetto è un'app Win32 Rust nativa, senza frontend web. Quattro finestre
Direct2D leggono `Snapshot`: Halo (Modern, Shift, f1 tv), Tyres, Radar, Corners.
Il worker UDP mantiene sequenze, timeline, avvisi e riferimenti TT; pubblica
una copia tramite `RwLock` e sveglia il renderer, che usa `try_read`.
I pacchetti 2025 hanno 22 slot, quelli 2026 24. Le scadenze esistenti sono
500 ms per dati rapidi, 2 s per danni/sessione, 10 s per partecipanti.
Demo, impostazioni, dispositivi grafici e calcolo UDP restano riutilizzabili.

Piano: verificare ABI e capacità; aggiungere lettore mapping in sola lettura;
normalizzare Live con maschere di disponibilità; fondere solo contesti compatibili;
integrare worker, diagnostica e valori mancanti degli HUD; compilare addon;
eseguire fixture ABI, regressioni, test mapping Windows e benchmark sintetici.

## Fonti e versioni

- [Release Swofty v1.10.113](https://github.com/Swofty-Developments/SwoftyLauncher/releases/tag/v1.10.113), pubblicata il 6 dicembre 2026.
- Sorgente esaminato: commit `baacfce18bb1dcf7da01c1d89a3e9ec98acfe184`.
- [SDK C pubblico](https://github.com/Swofty-Developments/SwoftyLauncher/blob/baacfce18bb1dcf7da01c1d89a3e9ec98acfe184/packages/sdk/include/swofty_api.h).
- [Scrittore ufficiale del feed e seqlock](https://github.com/Swofty-Developments/SwoftyLauncher/blob/baacfce18bb1dcf7da01c1d89a3e9ec98acfe184/native/src/core/telemetry/telemetry_feed.hpp).
- [Telemetry API](https://launcher.swofty.net/reference/std/telemetry.html), [Live API](https://launcher.swofty.net/reference/std/live.html), [SDK addon](https://launcher.swofty.net/reference/addons/).
- [Specifica ufficiale EA 2025/2026 e relativi allegati](https://forums.ea.com/blog/f1-games-game-info-hub-en/ea-sports%E2%84%A2-f1%C2%AE25-2026-season-pack-udp-specification/12187347).

Il feed ufficiale è `Local\SwoftyTelemetry`, versione 2, 6920 byte,
allineamento 8. Sessione a 24 (80 byte), 24 auto a 104 (192 byte ciascuna),
24 partecipanti a 4712 (92 byte). `seq` a 8 è dispari durante la scrittura.
L'ABI Live attuale usa Car 208, Session 440, CarDetail 160 e Turn 48 byte.
Le dimensioni e gli offset vengono controllati anche contro l'header C originale.

La documentazione contiene commenti precedenti all'implementazione Live:
`udp_format=2026` e `packets_seen` possono essere impostati dalla memoria.
Non dimostrano che UDP sia attivo né che ogni campo del gruppo sia valido.
Il feed ufficiale non conserva maschere `have`, UID EA o timestamp per campo.
L'addon abilita il feed ufficiale e pubblica separatamente le copie delle
strutture Live pubbliche, incluse le maschere, senza nuovi hook o letture del processo.
Il protocollo ausiliario appartiene a questo progetto, non all'ABI Swofty.

## Matrice delle capacità

Legenda: **V** campo verificato nel protocollo; **C** condizionato al bit `have`
e al gruppo verificato sulla build corrente; **D** derivato; **—** assente.
Le colonne Live indicano il potenziale dell'API, non una promessa sulla build locale.
SM ufficiale e Telemetry API espongono la stessa struttura e hanno gli stessi limiti.
Le frequenze EA sono quelle configurate (F), Session 2 Hz (S), Participants 0,2 Hz (P),
Damage 10 Hz (D), History a rotazione (H). Live aggiorna sul flow tick, senza Hz garantiti.

| Dato / unità | UDP25 | UDP26 | SM/API senza UDP | SM/API con UDP | Live senza UDP | Uso / fallback |
|---|---|---|---|---|---|---|
| Velocità / m/s, HUD km/h | V F | V F | C | C | C SPEED | Halo, conversione ×3,6; UDP |
| RPM e limite / rpm | V F | V F | C | C | C RPM | Halo; UDP |
| Marcia / -1..8 | V F | V F | C | C | C GEAR | Halo; UDP |
| Acceleratore, freno / 0..1 | V F | V F | C | C | C PEDALS | Halo; UDP |
| Sterzo / -1..1 | V F | V F | C | C | C STEER | Diagnostica, nessun HUD attuale |
| Frizione / 0..1 | V F | V F | C | C | C CLUTCH | Diagnostica, nessun HUD attuale |
| LED cambio | V F | V F | — | — | D da RPM/limite | Halo; derivazione dichiarata |
| DRS aperto | V F | V F | C | C | C DRS, gruppo sperimentale | Nessun indicatore DRS dedicato attuale |
| DRS consentito/distanza / m | V F | V F | — | C | — | Live da UDP; non usato |
| Energia ERS / J | V F | V F | C | C | C ERS_STORE | Halo; UDP |
| Capacità ERS / J | File gioco | File gioco | — | — | C ERS_STORE | Halo: capacità reale Live, poi file solo UDP |
| Modalità ERS | V F | V F | — | — | C ERS_MODE | Halo; UDP |
| Recupero, deploy e limite recupero giro / J | V F, limite assente | V F | — | — | C ERS_LAP | f1 tv; UDP; nessuna percentuale senza limite |
| Limite deploy giro / J | File gioco | File gioco | — | — | — | f1 tv: file di handling con contesto UDP verificato |
| Potenza ERS / W | — | — | — | — | C ERS_POWER | Non usata dagli HUD |
| Fuel kg e margine giri | V F | V F | — | V25; 26 non verificato | — | Halo Fuel richiede UDP diretto |
| Temperatura superficie / °C | V F | V F | — | V25; 26 non verificato | — | Tyres; UDP diretto |
| Temperatura interna / °C | V F | V F | — | — | — | Tyres; UDP diretto |
| Pressione / psi | V F | V F | — | — | — | Nessun HUD attuale |
| Usura gomme / % | V D | V D | — | V25; 26 non verificato | C CarDetail TYRE_WEAR | Tyres; UDP |
| Mescole actual/visual | V F | V F | C | C | C TYRE | f1 tv; gruppo non verificato su tutte le build |
| Età gomme / giri | V F | V F | — | V25 | C CarDetail TYRE_AGE | Non visualizzata |
| Temperatura freni / °C | V F | V F | — | V25; 26 non verificato | — | Non visualizzata |
| Danni vettura | V D | V D | — | — | C danni/deflazione gomme soltanto | Nessun HUD danni carrozzeria attuale |
| Coordinate / m | V F | V F | C | C | C WORLD | Senza orientamento, Radar resta indisponibile |
| Velocità mondo / m/s | V F | V F | C | C | C WORLD | Non sostituisce orientamento |
| Orientamento reale | V F | V F | — | — | — | Radar richiede UDP Motion |
| Posizioni avversari / m | V F | V F | C, 24 auto | C, 24 auto | C, 32 veicoli | Nessun heading inventato da velocità |
| Distanze / m | D Motion | D Motion | D | D | D WORLD | Radar solo con assi reali UDP |
| Cronometro giro / ms | V F | V F | — | V25 | C CarDetail LAP_TIMES | f1 tv TT; UDP |
| Settori / ms | V F/H | V F/H | — | V25 | C CarDetail LAP_TIMES | f1 tv TT; UDP |
| Delta live TT / ms | D traccia | D traccia | — | — | Non esportato | Motore TT UDP conservato; senza traccia `--` |
| Classifica e distacchi / ms | V F | V F | C | C | C CLASS/GAP_AHEAD | Shift/f1 tv; no distacchi stimati |
| Penalità e warning | V F/eventi | V F/eventi | C | C | C CLASS/PENALTIES | f1 tv; UDP |
| Pit status e stop | V F | V F | C | C | C PIT/PIT_LANE | Visibilità; no equivalenza garage/box |
| Pit limiter | V F | V F | — | — | — | Live da UDP25; non visualizzato |
| Tipo sessione | V S | V S | C | C | C TYPE | Tutti gli HUD |
| Pausa/menu/replay/HUD | V S | V S | — | — | C HUD | Visibilità automatica |
| Spettatore/giocatore | V S/header | V S/header | Parziale | Parziale | C PLAYER/WATCHED | Mai sostituire giocatore con osservato |
| Meteo e temperature | V S | V S | — | V25 | — | Non usati dagli HUD |
| Bandiere e Safety Car | V S/F/eventi | V S/F/eventi | C parziale | C | C session flags | Avvisi UDP conservati; no duplicazione eventi |
| Nome pilota UTF-8 | V P | V P | — | V25 | C driver_name, Live ≥2 | Shift/f1 tv; nomi sconosciuti `--` |
| Team/driver ID personalizzati | V P, u8 | V P, u16 | — | C | C CarDetail IDENTITY da UDP | Non equiparare vehicle e participant |
| Track ID stabile/key | V id200 | V id200 se inviato | — | ID locale, non key | C track_name, senza ID EA | Corners: tabella Live, niente alias EA |
| Lunghezza e distanza giro / m | V S/F | V S/F | C | C | C TRACK_LENGTH/PROGRESS | Corners/lap; UDP |
| Numero/nome curva | D tabella locale | D tabella locale | — | — | C turn, ufficiale/learned distinti | Corners: solo tabella ufficiale, senza nome inventato |
| Numero partecipanti | V P, 22 | V P, 24 | C, 24 | C, 24 | C CARS, massimo ABI 32 | Selezione limitata dagli array HUD da 24 |
| Active Aero/Overtake 2026 | — | V F, id16 | — | — | Bit dichiarati, sorgenti non implementate | Richiede UDP diretto 2026 |

Steam ed EA App hanno gruppi verificati differenti. La documentazione Live indica
Steam 26566308 per tempi/usura e descrive gruppi ancora disabilitati su EA.
Non attivare `SWOFTY_LIVE_FORCE`: questa integrazione rispetta le maschere pubbliche.
Non considera lo zero un dato valido senza la relativa capacità.

## Architettura e politiche

```mermaid
flowchart LR
  UDP[EA UDP 2025/2026] --> Parser[Parser e TelemetryState esistenti]
  Core[Swofty API pubbliche] --> Addon[Addon: feed ufficiale + copie Live]
  Addon --> Reader[Lettori mapping read-only e seqlock]
  Parser --> Fusion[Normalizzazione e fusione]
  Reader --> Fusion
  Fusion --> Snapshot[Snapshot condiviso]
  Snapshot --> HUD[Halo / Tyres / Radar / Corners / diagnostica]
```

La modalità automatica è predefinita. Il worker possiede entrambe le sorgenti;
nessun secondo writer dello snapshot. Il reader tenta l'apertura a intervalli
limitati; le letture coerenti usano tentativi limitati. Feed fermo: scadenza
500 ms, rilascio del mapping e nuova apertura, anche dopo riavvio del produttore.
Demo esclude le sorgenti reali. Errori UDP non devono impedire Swofty.

La fusione privilegia dati Live validi del giocatore; conserva da UDP temperature,
fuel, Motion/orientamento, Active Aero, cronologia TT e avvisi. Sono ammessi solo
contesti recenti concordanti per sessione, giocatore, nome, lunghezza, giro e
distanza; non si assume che gli indici vehicle e UDP coincidano. Senza prova
di corrispondenza le sorgenti restano separate. Nessun UID EA viene inventato.
I dati Live non rinnovano la scadenza dei campi disponibili soltanto via UDP.

La fusione è consentita soltanto per datagrammi ricevuti da loopback. La ricezione
UDP da un altro dispositivo continua a funzionare autonomamente. Nome locale
univoco, tipo sessione, giro uguale, lunghezza entro 1 m e distanza entro 25 m
sono controlli conservativi di associazione, non un UID comune certificato dall'API.
Un cambio di produttore/epoch/generazione Live vieta di riutilizzare il precedente
contesto UDP; occorre una nuova generazione/UID UDP. Le generazioni normalizzate
Live hanno un contatore locale distinto, così il riavvio dello stesso circuito
azzera anche lo stato dei pannelli, non solo i valori ricevuti.

Gli indici Live sono vehicle ID, spesso con `participant=0xffffffff`. In modalità
Swofty il giocatore occupa lo slot HUD 0; i vicini in classifica hanno precedenza
negli altri 23 slot. L'API può fornire 32 veicoli, incluso il giocatore allo slot 31.
La diagnostica distingue il numero effettivo dai 24 slot dei modelli HUD esistenti.
In modalità mista restano gli slot UDP; soltanto i campi locali verificati vengono
sovrascritti. I dati degli avversari non vengono rimappati per supposizione.

Il gruppo input base richiede SPEED/RPM/GEAR/PEDALS tutti validi; un gruppo
parziale usa UDP oppure resta assente. Gli altri gruppi restano utilizzabili:
per esempio ERS e classifica possono funzionare anche senza gli input base.
Se i bit di visibilità Live mancano, la modalità mista conserva la visibilità
UDP; senza UDP attende un contesto verificato, senza interpretare l'assenza come pausa.
Temperature mancanti diventano `None`; energia/fuel mancanti usano NaN soltanto
come sentinella interna del modello precedente e vengono filtrati prima del
rendering. Mescola 255 indica assente, modalità ERS 255 indica sconosciuta.
Nessun HUD stampa NaN, una temperatura zero inventata o una modalità presunta.
`ers_max_deploy` del gruppo Live ERS_POWER è una potenza in watt: non fornisce
il limite energetico del giro. In modalità mista si conserva il limite in joule
letto dai file di handling; con il solo bridge Live la barra deploy resta
indisponibile. I contatori ERS_LAP ricevuti continuano a essere aggiornati,
compreso il loro reset al traguardo, senza dedurre il limite da potenza o batteria.
Il numero curva Live viene accettato soltanto da una tabella ufficiale, non learned.

Il mapping ausiliario v1 è little endian Windows x64, 17888 byte: version/size
a 0/4, seqlock a 8, contatore snapshot Live a 16, identità produttore a 24,
epoch lifecycle a 32, `SwoftyLiveSession` a 40, 32 record da 544 byte a 480.
Ogni record contiene Car (208), CarDetail (160), Turn (48), nome UTF-8 (128).
Le versioni delle strutture vengono validate; un feed incompatibile viene escluso.
Le letture hanno quattro tentativi al massimo, senza ciclo infinito; mappe e
handle hanno ownership RAII e si aprono esclusivamente con `FILE_MAP_READ`.

Quando Live è attivo, il socket diventa non bloccante e il worker riusa il timer
ad alta risoluzione già presente. Il polling è limitato a 8 ms; la normalizzazione
avviene una sola volta per frame Live. In attesa UDP conserva il timeout da 50 ms;
apertura delle mappe e retry del bind sono limitati a un tentativo al secondo.
Il polling originale da 16 ms combinato col timeout socket Windows perdeva tick:
il benchmark lo ha misurato e ha motivato questa modifica.

Gli avvisi Live di Safety Car, gialla, rossa e aumenti delle penalità riusano il
tracker esistente. Mantengono il primo timestamp e non ripartono ad ogni frame.
Pausa, fine contesto e nuova sessione azzerano i baseline. In modalità mista
gli avvisi restano quelli UDP; non vengono duplicati gli eventi fra le sorgenti.

## Configurazione e addon

Per il normale utilizzo UDP non serve installare Swofty. Per la modalità Swofty:

1. Compilare l'app di questo branch con `scripts/Build.ps1 -Test -Examples`.
2. Compilare il bridge come descritto sotto, oppure usare il pacchetto locale prodotto.
3. Con il gioco chiuso, trascinare `.cache/swofty-addon/f1-halo-telemetry.swoftyaddon`
   sulla pagina **Addons** del launcher e abilitarlo nel profilo offline.
4. Avviare il gioco da quel profilo. L'addon richiede solo `telemetry`; gli eventi
   sono una funzionalità stabile del core. Non abilita overlay interni, shader o scritture.
5. Avviare `target/release/f1-halo-telemetry.exe`. Demo deve essere disattivata.
6. Osservare la sorgente automatica nel pannello. UDP può rimanere attivo per
   completare i campi; può essere disattivato per provare le sole capacità Live.

Riferimento di compatibilità: launcher **1.10.113**, addon **swofty.core 0.2.15**,
API base almeno 5, Telemetry ABI 2, Live strutture versioni 1–7 con le dimensioni
verificate. La versione dell'addon core non coincide con quella del launcher.
L'ABI futura viene rifiutata fino a verifica, anziché reinterpretata.

Per ricreare il riferimento SDK senza scaricare tutti gli asset del repository:

```powershell
git clone --depth 1 --filter=blob:none --sparse https://github.com/Swofty-Developments/SwoftyLauncher.git .cache/swofty-reference
git -C .cache/swofty-reference fetch --depth 1 origin baacfce18bb1dcf7da01c1d89a3e9ec98acfe184
git -C .cache/swofty-reference checkout FETCH_HEAD
git -C .cache/swofty-reference sparse-checkout set packages/sdk
.\scripts\Build-SwoftyAddon.ps1 -SwoftyRoot .\.cache\swofty-reference -Compiler clang
```

Serve un compilatore C11 Windows x64 con Windows headers, per esempio LLVM-MinGW.
In questo workspace è stato usato il compilatore estratto dall'archivio LLVM-MinGW
già in cache, verificato con lo SHA256 previsto da `scripts/Build.ps1`:

```powershell
.\scripts\Build-SwoftyAddon.ps1 -Compiler .\.cache\swofty-toolchain\llvm-mingw-20261104-ucrt-x86_64\bin\clang.exe -Fixtures
```

`-Fixtures` rigenera i due file binari sintetici dei test dall'header C originale.
Gli assert C controllano dimensioni e offset indipendentemente dal parser Rust.
Il pacchetto è uno ZIP con `swofty.json` alla radice, DLL x64, README e licenze.
Non contiene il core Swofty né dati del gioco.

Per aggiornare, chiudere il gioco e importare il nuovo pacchetto dello stesso ID.
Per rimuovere il bridge, disabilitare/rimuovere l'addon dalla pagina Addons e
riavviare il gioco. Non è previsto l'unload manuale della DLL durante una sessione.
La rimozione non altera le impostazioni del motore UDP.

## Overlay e degradazione

| Overlay | UDP 2025/2026 | Swofty senza UDP | Modalità mista |
|---|---|---|---|
| Halo Modern / Shift / f1 tv | Comportamento precedente | Input, velocità, marcia, RPM, ERS nei gruppi disponibili; resto `--` | Input/status locali Live, campi mancanti UDP |
| Tyres | Temperature e usura precedenti | Usura se CarDetail la verifica; temperature `--` | Temperature UDP con età originale; usura Live valida |
| Radar | Coordinate e orientamento Motion | `WAITING FOR MOTION`, nessuna direzione dedotta dalla velocità | Motion e slot UDP conservati |
| Corners | Tabelle locali e limiti mod precedenti | Numero curva ufficiale Live, nessun nome inventato | Tabella Live, poi tabella UDP compatibile |
| Classifica e penalità Halo | Nome, gomma, distacco e trend precedenti | Nome e stato verificati; gap reali, trend neutro | Classifica/identità avversari UDP; nessuno scambio di indici supposto |
| Time Trial f1 tv | Tracce, delta e persistenza precedenti | Tempo/settori se LAP_TIMES è disponibile; delta `--` | Motore TT UDP conservato |
| Active Aero / Overtake 2026 | Pacchetto 16 | Non disponibile | UDP 2026 |

Restano invariati aspetto, layout, profili, hotkey, colori, opacità, modalità
TT/Race e filtri controller. L'indicatore sorgente riusa lo stato del pannello
esistente. Nessun frontend web, pagina o dipendenza UI è stato aggiunto.

Non esiste un trasporto di tracce TT completo nell'API: questo cambiamento non
costruisce una persistenza alternativa da campioni di validità incerta. In assenza
di UDP il delta rispetto alla traccia resta indisponibile, anche se il tempo best è noto.
I counter giro e la lunghezza normalizzati conservano i limiti dei modelli EA
esistenti (u8 e u16); valori fuori intervallo vengono omessi, non troncati in input
di guida. L'identità interna del circuito Live resta una stringa, non un ID EA.

## Diagnostica e troubleshooting

Il pannello mostra stato bridge, versione valida, frequenza rilevata e scarti.
Il report `--diagnostics percorso.json` aggiunge `telemetry_sources`, `udp_local`
e `swofty_live`, con vehicle ID, nome interno circuito, curva e visibilità HUD.
`live_have` e `session_have` mantengono le maschere pubbliche dell'ultimo frame.
`official_version`/`bridge_version` sono le ultime versioni accettate.
I contatori distinguono frame ufficiali, frame Live, letture busy, scarti, cambi
sorgente e fusioni rifiutate. I log esistenti registrano i cambi di sorgente
e visibilità, al massimo al ritmo di aggiornamento dello stato, senza log per frame.

| Stato / sintomo | Controllo |
|---|---|
| WAITING / bridge Missing | Abilitare l'addon nel profilo usato per avviare il gioco; controllare `swofty/loader.log` |
| Feed ufficiale Ready, bridge Missing | Un altro addon ha aperto solo il feed ufficiale; installare il bridge di questo progetto |
| Incompatible | ABI/versione/dimensioni diverse; non forzare l'interpretazione, confrontare SDK e build del bridge |
| Invalid / Busy | Frame non valido o scrittura in corso; tentativi limitati e retry automatico |
| Stale | Il contatore Live non avanza da 500 ms; il mapping viene rilasciato e riaperto |
| MappingError / codice 5 | Verificare che launcher e app usino lo stesso utente e sessione Windows; non serve una porta aggiuntiva |
| Entrambe presenti ma AUTO UDP | Fusione rifiutata: origine non locale, nomi non univoci, sessione/giro/distanza diversi o vecchio contesto UDP |
| HUD nascosto con dati presenti | Controllare pausa, replay, menu, spettatore, controllo AI e HUD visibility pubblica |
| Fuel/temperature mancanti | Abilitare UDP diretto nell'app; la sola memoria non li fornisce |
| Corners vuoto su mod | Il core non dispone di una tabella ufficiale; nessuna tabella EA viene applicata a un ID mod sconosciuto |
| Gruppo spento su EA App o build nuova | Controllare i gruppi verificati nel log Swofty; usare UDP, senza `SWOFTY_LIVE_FORCE` |

## Test automatici eseguiti

Windows x64, toolchain `stable-x86_64-pc-windows-gnu`, build/linker previsti dal
progetto. **215 test passati**, di cui 11 aggiunti per lettura mapping e fonti.
Il controllo del branch è stato eseguito con:

```powershell
cargo fmt -- --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release --examples --bins
cargo bench --locked --bench sources
```

Tutti i controlli sopra sono stati eseguiti e superati. Il comando usa PATH e
RUSTFLAGS configurati come in `scripts/Build.ps1`; senza tali impostazioni il
linker GNU/strumenti risorse possono non essere individuati.

La suite preserva i test UDP 2025/2026, mappe, radar, TT, controller e penalità.
I nuovi casi verificano fixture C, conversione m/s→km/h, bit assenti, non finiti,
versioni/dimensioni sbagliate, tutti i prefissi troncati, 2000 mutazioni sintetiche,
slot Live 31, indici diversi da UDP, nomi duplicati, origine UDP remota, fusione
parziale, temperature che scadono, feed fermo, pausa/menu/spettatore, sessioni,
riavvio del produttore e avvisi non ripetuti.

Il test Windows effettivo crea un mapping, avvia `Receiver`, occupa la porta UDP
per provocare un errore indipendente, verifica la ricezione Swofty, ferma i frame,
ricrea il produttore e verifica il ritorno dei dati e l'esclusione in Demo.
Usa un timeout di 3 s per il rilevamento/ripristino; non è una misura statistica
dei tempi di riconnessione. Chiudere una sessione reale Swofty prima di questi test:
il test rifiuta di sovrascrivere un mapping già esistente.

Il vecchio modulo Classic resta presente per i suoi test geometrici; il warning
di codice inutilizzato è circoscritto al modulo, senza disabilitare Clippy sul resto.
La DLL addon è stata compilata con `-Wall -Wextra -Werror`; esporta
`SwoftyAddonApi` e `SwoftyAddonInit`. Installazione e callback dentro il launcher
reale richiedono ancora la verifica manuale descritta sotto.

## Riproduzione dei benchmark

```powershell
.\scripts\Measure-Sources.ps1 -Seconds 30 -SkipBuild
.\target\release\examples\swofty_demo.exe 10
# Per la modalità mista, nella seconda riga indicare l'endpoint UDP dell'app:
.\target\release\examples\swofty_demo.exe 10 127.0.0.1:20777
```

Il simulatore è esplicito, non si attiva nell'app e rifiuta un mapping Swofty già
esistente. Gli script usano configurazioni isolate in `.cache`, senza cambiare
le preferenze dell'utente. La misura controlla sorgente finale, frame presentati
e assenza di errori di presentazione. Il processo di gioco non viene avviato.

## Risultati dei benchmark — 6 dicembre 2026

Misura locale **sintetica**, app Windows Release con renderer reale, invio a 60 Hz,
quattro processi app separati da **6 s** ciascuno, monitoraggio ogni 250 ms.
CPU normalizzata per processori logici; picchi e media comprendono inizializzazione
grafica e avvio. Il working set è espresso in MiB. Non è un confronto controllato
degli FPS del gioco né una misura della CPU a regime durante una gara.

| Modalità | CPU media % | CPU picco % | RAM picco MiB | Render Hz | Frame | Frame scartati dal parser Swofty |
|---|---:|---:|---:|---:|---:|---:|
| Attesa | 0,24 | 5,94 | 57,11 | — | 0 | 0 |
| UDP only | 1,91 | 11,92 | 72,54 | 60,03 | 348 | 0 |
| Swofty only | 2,34 | 8,53 | 73,13 | 60,03 | 348 | 0 |
| Swofty + UDP | 2,19 | 8,91 | 72,14 | 60,03 | 348 | 0 |

| Modalità | Ricezione/lettura→submit media ms | p95 ms | p99 ms | Intervallo frame p95 ms | p99 ms |
|---|---:|---:|---:|---:|---:|
| Attesa | — | — | — | — | — |
| UDP only | 3,626 | 4,371 | 5,255 | 17,146 | 17,263 |
| Swofty only | 10,743 | 18,659 | 19,585 | 17,069 | 17,194 |
| Swofty + UDP | 11,908 | 19,495 | 20,635 | 17,168 | 17,817 |

I timestamp iniziano dalla ricezione UDP o lettura Shared Memory sul worker,
non dalla produzione del dato nel gioco. Non comprendono quindi il ritardo
prima della lettura del mapping, né la latenza ottica. Le differenze di fase fra
produttore e display incidono su queste misure brevi. Non si può dedurre una
riduzione degli FPS, del consumo complessivo del gioco o della latenza fisica.
Nessun errore di presentazione è stato osservato nei quattro casi.

Microbenchmark separato, **20000 operazioni** per caso dopo warm-up; nanosecondi
misurati con `Instant`, con quantizzazione visibile di circa 100 ns:

| Operazione | Media ns | p95 ns | p99 ns |
|---|---:|---:|---:|
| Parser feed ufficiale | 30,2 | 100 | 100 |
| Parser envelope Live | 289,9 | 400 | 500 |
| Normalizzazione Live | 226,7 | 300 | 400 |
| Fusione in attesa | 102,0 | 100 | 200 |
| Fusione UDP only | 108,0 | 200 | 200 |
| Fusione Swofty only | 193,6 | 200 | 300 |
| Fusione mista | 326,7 | 400 | 500 |

Questo secondo benchmark esclude socket, lettura volatile del mapping, scheduling,
GPU e rendering. Non è una misura end-to-end. Nessuna perdita di pacchetti UDP
reali o latenza statistica di riconnessione è stata misurata; i test controllano
il ripristino con timeout, non forniscono percentili. La stabilità RAM in sessioni
lunghe e le prestazioni dentro F1 25 restano da verificare.

Log riproducibili nel workspace: `.cache/swofty-engine-tests.log`,
`.cache/swofty-engine-build.log`, `.cache/swofty-engine-bench.log`,
`.cache/swofty-engine-measure/summary.json` e report JSON delle quattro modalità.

## Report delle modifiche

File creati:

- `src/telemetry/sources/mod.rs`, `mapping.rs`, `swofty.rs`: coordinamento,
  fusione, letture Win32 e parser sicuro dell'ABI.
- `addons/swofty-telemetry/bridge.c`, `bridge.h`, `abi_fixture.c`, `swofty.json`,
  `README.md`: addon originale, contratto IPC e controllo C dell'ABI pubblica.
- `tests/telemetry_sources.rs`, `tests/fixtures/swofty-v2.bin`,
  `tests/fixtures/swofty-live-v1.bin`: test e fixture sintetiche indipendenti.
- `examples/swofty_demo.rs`, `benches/sources.rs`, `scripts/Build-SwoftyAddon.ps1`,
  `scripts/Measure-Sources.ps1`, questo documento.

File modificati:

- `Cargo.toml`: feature Windows Memory e benchmark; nessun nuovo crate.
- `src/telemetry/mod.rs`, `state.rs`: modello condiviso, disponibilità e visibilità.
- `src/udp/mod.rs`: worker automatico, pacing e origine UDP.
- `src/hud/halo.rs`, `halo/shift.rs`, `tyres.rs`: valori mancanti senza cambiare grafica.
- `src/app/mod.rs`, `src/diagnostics/mod.rs`: indicatore sorgente, report e percentili.
- `README.md`, `docs/ARCHITECTURE.md`, `PROTOCOL.md`, `VERIFICATION.md`: guida aggiornata.

Il percorso precedente era UDP→TelemetryState→Snapshot→HUD. Ora ricezione e
normalizzazione delle due fonti confluiscono nello stesso Snapshot. Parser,
stato UDP, renderer, persistenza e test precedenti vengono riutilizzati.
Non sono stati introdotti trait/provider generici, Tokio, thread aggiuntivi o
buffer lock-free: il worker e il `RwLock` già presenti risolvono questa integrazione.
L'addon serve perché il feed ufficiale perde maschere e contesto necessari.
Il bridge pubblica esclusivamente copie delle API, senza codice del core Swofty.

Licenze: progetto e bridge MIT; header SDK MIT con avviso incluso nel pacchetto.
Il core Swofty è PolyForm Noncommercial separato e non viene ridistribuito.

## Verifica manuale ancora necessaria

1. Installare il pacchetto nel profilo offline di Swofty e verificare nel log
   l'attivazione del feed ufficiale e del bridge.
2. Su F1 25 Steam ed EA App, provare UDP off e controllare i bit disponibili;
   verificare velocità, RPM, pedali, ERS e capacità confrontandoli con il gioco.
3. Provare UDP 2025 e 2026 con il Season Pack, inclusi Fuel, temperature,
   Radar, Active Aero, mode ERS, penalità e TT con traccia valida.
4. Provare pausa, garage, pit lane, replay, spettatore, fine sessione e riavvio
   del gioco/launcher, controllando che tutti gli HUD si nascondano e recuperino.
5. Provare circuito moddato e griglia personalizzata: nomi, slot giocatore,
   classifica, identità del circuito e curva ufficiale quando esiste.
6. Disabilitare una fonte alla volta e verificare fallback, campi `--` e
   scadenza; effettuare una sessione lunga per RAM, CPU e latenza sostenute.

Non è stata eseguita una sessione reale di F1 25 o del launcher. Il supporto ABI,
la ricezione Windows, la fusione e il rendering sintetico sono verificati; le
letture dei gruppi Swofty sul gioco installato restano dipendenti dal core e dalla
build. Miglioramenti futuri: ABI con UID/provenienza/timestamp per campo ufficiali,
più slot HUD, tracce TT Live complete e heading pubblico per Radar senza UDP.
