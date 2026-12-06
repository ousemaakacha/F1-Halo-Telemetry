# F1 Halo Telemetry Bridge

Addon per sessioni offline di F1 25 avviate da Swofty. Abilita la funzionalità
sperimentale `telemetry`, apre il feed ufficiale e pubblica copie delle API Live
pubbliche in `Local\F1HaloSwoftyLive`. Nessun hook, scan, injection o accesso
diretto alla memoria del gioco viene implementato dall'addon.

Verificato contro Swofty Launcher v1.10.113, addon `swofty.core` 0.2.15,
Telemetry ABI 2, Live ABI 7. Le versioni del launcher e dell'addon core sono
distinte. Il supporto effettivo dipende dai gruppi verificati sulla build del gioco.

## Compilazione

Usare un compilatore C11 Windows x64, per esempio LLVM-MinGW, e il public SDK
del commit `baacfce18bb1dcf7da01c1d89a3e9ec98acfe184`:

```powershell
.\scripts\Build-SwoftyAddon.ps1 -SwoftyRoot .\.cache\swofty-reference -Compiler clang
```

Il comando va eseguito dalla radice di F1 Halo Telemetry. Il pacchetto prodotto è
`.cache/swofty-addon/f1-halo-telemetry.swoftyaddon`. Gli assert C bloccano ABI
inattese. `-Fixtures` rigenera le fixture sintetiche dei test Rust dall'header C.
Non contiene eseguibili, asset o archivi del gioco.

## Installazione e rimozione

Con il gioco chiuso, trascinare il pacchetto sulla pagina Addons di Swofty e
abilitare **F1 Halo Telemetry Bridge** nel profilo offline. Avviare il gioco
dal profilo, poi F1 Halo Telemetry compilato da questo branch. UDP è facoltativo;
rimane necessario per temperatura gomme, Fuel, Radar e Active Aero 2026.

Per aggiornare, chiudere il gioco e importare il nuovo pacchetto dello stesso ID.
Per disinstallare, disabilitare/rimuovere l'addon dalla pagina Addons e riavviare
il gioco. Il caricamento nativo dura per il processo; non scaricare manualmente
la DLL mentre i callback sono registrati. I mapping vengono rilasciati all'uscita.
L'app conserva il normale funzionamento UDP anche dopo la rimozione.

## Licenze

Il bridge è codice originale del progetto, distribuito con la licenza MIT della
radice. I tipi e le dichiarazioni SDK sono usati dall'SDK MIT di Jacob Nardella
(Swofty); il pacchetto include `SWOFTY-SDK-LICENSE`. Il core Swofty ha licenza
PolyForm Noncommercial separata: questo pacchetto non lo ridistribuisce.

Guida completa, capacità e limiti: [docs/SWOFTY.md](../../docs/SWOFTY.md).
