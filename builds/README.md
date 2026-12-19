# Build publication e collegamento Latest

L'unico launcher ufficiale e `Avvia F1 ZEBBILEMETRY - Latest.lnk` nella root.
Il target e l'EXE originale, con working directory e configurazione esplicite.
La pubblicazione non avvia Halo, F1, gateway o Recorder e non modifica storage.
La sola CLI abbinata viene eseguita offline con `build-info` per verificarne
l'identita; l'applicazione grafica non viene avviata per leggerne la versione.

## Nuova build e promozione esplicita

```powershell
.\scripts\Build.ps1 -PublishLatest -Purpose "UI regression"
```

`-PublishLatest` abilita tutti i controlli (`-Test -Bench`), usa un target nuovo
isolato e promuove soltanto dopo esito positivo. La working directory e la
configurazione ereditano l'ultima selezione, senza cambiare archivio per effetto
del percorso della nuova build. Per il primo avvio, o per cambiare contesto,
specificare `-WorkingDirectory` e, se necessario, `-ConfigPath`. Il cambio a
configurazione predefinita richiede `-UseDefaultConfig` nel publisher.

Anche `Build.ps1 -Test -Bench` registra la build valida senza cambiare Latest.
Il target isolato evita di sovrascrivere l'EXE selezionato. Un `CARGO_TARGET_DIR`
gia impostato viene conservato come directory base, con una sottodirectory
univoca per la candidata. I comandi Cargo manuali non pubblicano nulla.

## Selezionare una candidata gia verificata

```bat
Aggiorna-build-latest.cmd "C:\percorso con spazi\release\f1-halo-telemetry.exe"
```

Serve la ricevuta `f1-halo-telemetry.validation.json` accanto all'EXE, prodotta dal
workflow. Non si scelgono directory per data o l'EXE piu recente trovato sul disco.
Sono richiesti format, check, Clippy, test, Release e benchmark tutti superati;
app e CLI devono corrispondere agli hash registrati e a `build-info`.
Per importare la candidata UI del 14 dicembre 2026 si puo indicare esplicitamente
la sua precedente ricevuta `candidate-build.json` con `-ValidationReceipt`.
Se manca uno scopo nella ricevuta, specificare `-Purpose`.

## Registro e rollback

```bat
Aggiorna-build-latest.cmd -Status
Aggiorna-build-latest.cmd -List
Aggiorna-build-latest.cmd -Rollback
Aggiorna-build-latest.cmd -RestorePublicationId ID_DALL_ELENCO
```

`builds/local/registry.json` conserva versione, Build ID, commit e dirty flag,
percorsi, SHA-256, data UTC di compilazione/esito Release, scopo, contesto di
avvio, prova QA e cronologia delle selezioni. I dati sono locali alla macchina
e ignorati da Git; non eliminare questa directory se serve la cronologia.
Le registrazioni senza promozione non cambiano la candidata precedente.
Rollback rivalida i binari e ripristina anche working directory e argomenti.
La prima selezione non ha una precedente: il comando lo segnala senza mutazioni.

Un lock serializza le pubblicazioni. Il collegamento e il registro vengono
preparati e verificati prima di sostituirli atomicamente sullo stesso volume.
Un errore ripristina entrambi dai backup della transazione. Una transazione
interrotta viene recuperata dal comando successivo, prima di altre operazioni.
I backup sono file `.bin`, non ulteriori launcher Latest. I binari restano nei
percorsi originali: non copiarli o ricompilarli sopra una build pubblicata.

## Test del workflow senza avviare l'app

```powershell
.\scripts\Test-BuildPublication.ps1 -CandidateReceipt ".cache\rie-v7-3-ui-usability-20261214\candidate-build.json"
.\scripts\Test-BuildWorkflow.ps1 -CandidateReceipt ".cache\rie-v7-3-ui-usability-20261214\candidate-build.json"
```

I test usano copie degli EXE e collegamenti in una sandbox sotto `.cache`,
senza aprire il launcher, avviare il gioco o accedere ai dataset. Comprendono
pubblicazione, spazi nei percorsi, errori QA, sostituzione fallita e rollback.
Il test workflow usa un compilatore stub soltanto nella sandbox: verifica ordine,
esiti e gating dei comandi reali di Build.ps1, senza ricompilare Rust o attribuire
validazione reale a dati sintetici. Il publisher usa invece veri COM Shell Link,
hash, filesystem Windows e CLI build-info offline.

## Diagnostica V6-C con il gioco in foreground

`Avvia-V6C-diagnostic.cmd` avvia la stessa candidata Latest con l'opzione
esplicita `--v6c-auto-export <nuovo-log.jsonl>`. Il launcher Latest normale
mantiene la diagnostica disattivata. Il comando diagnostico verifica hash,
collegamento, profilo, working directory e capability dichiarata dalla CLI.
Rifiuta una build precedente senza tale capability e un'app già aperta,
senza terminare processi o modificare le preferenze del pilota.

```bat
Avvia-V6C-diagnostic.cmd -CheckOnly
```

`-CheckOnly` legge il piano di avvio senza avviare l'app o creare log.
L'avvio esplicito, eseguito dal pilota dopo aver chiuso normalmente l'app
precedente, crea un nuovo reason log in `builds/local/v6c-diagnostics/`.
L'osservatore sul worker recorder attende Automatic, Saved verified e blocco
esplicito. Conserva F0 fresco e F1 Stale, poi scrive un solo normale
`.report.json` dopo un reale ritorno Ready e una valutazione lifecycle fresca
correlata a un nuovo accepted EA. F0/F1 sono incorporati nell'estensione
`v6c_diagnostic_export`; F2 è il `runtime_diagnostics` corrente.

Non invia comandi Recorder, non altera il journal e non assegna una
certificazione. Non avvia o controlla il gateway. La pubblicazione e il
rollback restano quelli descritti sopra: un rollback a una build priva della
capability rende intenzionalmente indisponibile questo avvio diagnostico.
Procedura e limiti: [evidenze e auto-export V6-C](../docs/RIE_V7_3_V6C_FINAL_EVIDENCE_AND_AUTO_EXPORT.md).
